// Compressão e Serialização Binária de Arquivos com Código de Huffman
// Aluno: Andrielson Lopes Estumano

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

const MAGIC: &[u8; 4] = b"HUF1";
const HEADER_LEN: usize = 16; // 4 (magic) + 8 (tamanho original) + 4 (CRC32)
const MAX_TREE_NODES: usize = 511; // Limite máximo de nós para alfabeto de 256 bytes (2*256 - 1)

/// Limite padrão de saída na descompressão (256 MiB) para proteção contra arquivos malformados.
pub const DEFAULT_MAX_OUTPUT_SIZE: usize = 256 * 1024 * 1024;

/// Erros possíveis durante a leitura, validação ou escrita de dados comprimidos em Huffman.
#[derive(Debug)]
pub enum HuffmanError {
    InvalidMagic,
    TruncatedData,
    CorruptedTree(&'static str),
    CorruptedPayload(&'static str),
    ChecksumMismatch { expected: u32, actual: u32 },
    OutputLimitExceeded { requested: u64, limit: usize },
    Io(io::Error),
}

impl fmt::Display for HuffmanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "Cabeçalho inválido: arquivo não está no formato HUF1"),
            Self::TruncatedData => write!(f, "Dados comprimidos incompletos ou truncados"),
            Self::CorruptedTree(msg) => write!(f, "Árvore de Huffman corrompida: {msg}"),
            Self::CorruptedPayload(msg) => write!(f, "Fluxo de dados corrompido: {msg}"),
            Self::ChecksumMismatch { expected, actual } => write!(
                f,
                "Falha de integridade (CRC32 esperado: 0x{expected:08x}, obtido: 0x{actual:08x})"
            ),
            Self::OutputLimitExceeded { requested, limit } => write!(
                f,
                "Tamanho descomprimido ({requested} bytes) excede o limite configurado ({limit} bytes)"
            ),
            Self::Io(err) => write!(f, "Erro de E/S: {err}"),
        }
    }
}

impl std::error::Error for HuffmanError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for HuffmanError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Métricas resultantes de uma operação de compressão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompressionStats {
    pub original_bytes: usize,
    pub compressed_bytes: usize,
}

impl CompressionStats {
    /// Razão entre o tamanho comprimido e o original.
    pub fn ratio(&self) -> f64 {
        if self.original_bytes == 0 {
            0.0
        } else {
            self.compressed_bytes as f64 / self.original_bytes as f64
        }
    }

    /// Percentual de espaço economizado (pode ser negativo em entradas muito pequenas ou aleatórias).
    pub fn space_savings_percent(&self) -> f64 {
        if self.original_bytes == 0 {
            0.0
        } else {
            (1.0 - self.ratio()) * 100.0
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Leaf {
        symbol: u8,
        freq: u64,
    },
    Internal {
        freq: u64,
        min_symbol: u8,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl Node {
    fn freq(&self) -> u64 {
        match self {
            Self::Leaf { freq, .. } | Self::Internal { freq, .. } => *freq,
        }
    }

    fn min_symbol(&self) -> u8 {
        match self {
            Self::Leaf { symbol, .. } => *symbol,
            Self::Internal { min_symbol, .. } => *min_symbol,
        }
    }

    // Ordenação determinística: menor frequência primeiro; em empate, menor símbolo
    fn is_less_than(&self, other: &Self) -> bool {
        (self.freq(), self.min_symbol()) < (other.freq(), other.min_symbol())
    }
}

/// Fila de prioridade mínima implementada do zero (sem std::collections).
struct MinHeap {
    data: Vec<Node>,
}

impl MinHeap {
    fn with_capacity(cap: usize) -> Self {
        Self {
            data: Vec::with_capacity(cap),
        }
    }

    fn push(&mut self, node: Node) {
        self.data.push(node);
        self.sift_up(self.data.len() - 1);
    }

    fn pop(&mut self) -> Option<Node> {
        if self.data.is_empty() {
            return None;
        }
        let last = self.data.len() - 1;
        self.data.swap(0, last);
        let min = self.data.pop();
        if !self.data.is_empty() {
            self.sift_down(0);
        }
        min
    }

    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.data[idx].is_less_than(&self.data[parent]) {
                self.data.swap(idx, parent);
                idx = parent;
            } else {
                break;
            }
        }
    }

    fn sift_down(&mut self, mut idx: usize) {
        let n = self.data.len();
        loop {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;
            let mut smallest = idx;

            if left < n && self.data[left].is_less_than(&self.data[smallest]) {
                smallest = left;
            }
            if right < n && self.data[right].is_less_than(&self.data[smallest]) {
                smallest = right;
            }

            if smallest != idx {
                self.data.swap(idx, smallest);
                idx = smallest;
            } else {
                break;
            }
        }
    }
}

/// Código de prefixo de um símbolo (u128 comporta com folga o limite teórico de 91 bits para u64).
#[derive(Debug, Clone, Copy, Default)]
struct BitCode {
    bits: u128,
    len: u8,
}

struct BitWriter {
    bytes: Vec<u8>,
    current: u8,
    bit_count: u8,
}

impl BitWriter {
    fn with_capacity(cap: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(cap),
            current: 0,
            bit_count: 0,
        }
    }

    fn write_bit(&mut self, bit: bool) {
        self.current = (self.current << 1) | u8::from(bit);
        self.bit_count += 1;
        if self.bit_count == 8 {
            self.bytes.push(self.current);
            self.current = 0;
            self.bit_count = 0;
        }
    }

    fn write_byte(&mut self, byte: u8) {
        if self.bit_count == 0 {
            self.bytes.push(byte);
        } else {
            for shift in (0..8).rev() {
                self.write_bit(((byte >> shift) & 1) == 1);
            }
        }
    }

    fn write_code(&mut self, code: BitCode) {
        for shift in (0..code.len).rev() {
            self.write_bit(((code.bits >> shift) & 1) == 1);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bit_count > 0 {
            self.current <<= 8 - self.bit_count;
            self.bytes.push(self.current);
        }
        self.bytes
    }
}

struct BitReader<'a> {
    bytes: &'a [u8],
    byte_pos: usize,
    bit_pos: u8,
}

impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            byte_pos: 0,
            bit_pos: 0,
        }
    }

    fn read_bit(&mut self) -> Result<bool, HuffmanError> {
        if self.byte_pos >= self.bytes.len() {
            return Err(HuffmanError::TruncatedData);
        }
        let byte = self.bytes[self.byte_pos];
        let bit = ((byte >> (7 - self.bit_pos)) & 1) == 1;
        self.bit_pos += 1;
        if self.bit_pos == 8 {
            self.bit_pos = 0;
            self.byte_pos += 1;
        }
        Ok(bit)
    }

    fn read_byte(&mut self) -> Result<u8, HuffmanError> {
        if self.bit_pos == 0 {
            if self.byte_pos >= self.bytes.len() {
                return Err(HuffmanError::TruncatedData);
            }
            let b = self.bytes[self.byte_pos];
            self.byte_pos += 1;
            Ok(b)
        } else {
            let mut value = 0_u8;
            for _ in 0..8 {
                value = (value << 1) | u8::from(self.read_bit()?);
            }
            Ok(value)
        }
    }

    fn remaining_bits(&self) -> u64 {
        if self.byte_pos >= self.bytes.len() {
            0
        } else {
            let rem_bytes = (self.bytes.len() - self.byte_pos) as u64;
            rem_bytes * 8 - u64::from(self.bit_pos)
        }
    }

    fn verify_trailing_padding(&mut self) -> Result<(), HuffmanError> {
        while self.bit_pos > 0 {
            if self.read_bit()? {
                return Err(HuffmanError::CorruptedPayload(
                    "Bits de preenchimento finais diferentes de zero",
                ));
            }
        }
        if self.byte_pos != self.bytes.len() {
            return Err(HuffmanError::CorruptedPayload(
                "Bytes excedentes após o término do fluxo comprimido",
            ));
        }
        Ok(())
    }
}

/// Calcula o CRC32 (IEEE 802.3) para validação de integridade dos dados descomprimidos.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn build_tree(freqs: &[u64; 256]) -> Option<Node> {
    let mut heap = MinHeap::with_capacity(256);
    for (byte, &freq) in freqs.iter().enumerate() {
        if freq > 0 {
            heap.push(Node::Leaf {
                symbol: byte as u8,
                freq,
            });
        }
    }

    while heap.data.len() > 1 {
        if let (Some(left), Some(right)) = (heap.pop(), heap.pop()) {
            let freq = left.freq() + right.freq();
            let min_symbol = left.min_symbol().min(right.min_symbol());
            heap.push(Node::Internal {
                freq,
                min_symbol,
                left: Box::new(left),
                right: Box::new(right),
            });
        }
    }

    heap.pop()
}

fn build_codes(node: &Node, prefix: u128, depth: u8, table: &mut [BitCode; 256]) {
    match node {
        Node::Leaf { symbol, .. } => {
            table[usize::from(*symbol)] = BitCode {
                bits: prefix,
                len: depth,
            };
        }
        Node::Internal { left, right, .. } => {
            build_codes(left, prefix << 1, depth + 1, table);
            build_codes(right, (prefix << 1) | 1, depth + 1, table);
        }
    }
}

// Serialização em pré-ordem: bit 0 = nó interno, bit 1 + 8 bits = folha
fn serialize_tree(node: &Node, writer: &mut BitWriter) {
    match node {
        Node::Leaf { symbol, .. } => {
            writer.write_bit(true);
            writer.write_byte(*symbol);
        }
        Node::Internal { left, right, .. } => {
            writer.write_bit(false);
            serialize_tree(left, writer);
            serialize_tree(right, writer);
        }
    }
}

fn deserialize_tree(
    reader: &mut BitReader<'_>,
    seen: &mut [bool; 256],
    node_count: &mut usize,
) -> Result<Node, HuffmanError> {
    *node_count += 1;
    if *node_count > MAX_TREE_NODES {
        return Err(HuffmanError::CorruptedTree(
            "Quantidade de nós excede o limite de uma árvore válida",
        ));
    }

    if reader.read_bit()? {
        let symbol = reader.read_byte()?;
        if seen[usize::from(symbol)] {
            return Err(HuffmanError::CorruptedTree(
                "Símbolo duplicado encontrado na árvore serializada",
            ));
        }
        seen[usize::from(symbol)] = true;
        Ok(Node::Leaf { symbol, freq: 0 })
    } else {
        let left = deserialize_tree(reader, seen, node_count)?;
        let right = deserialize_tree(reader, seen, node_count)?;
        Ok(Node::Internal {
            freq: 0,
            min_symbol: 0,
            left: Box::new(left),
            right: Box::new(right),
        })
    }
}

/// Comprime uma fatia de bytes gerando o formato binário autossuficiente `HUF1`
/// (cabeçalho + árvore em pré-ordem + fluxo de bits codificados).
pub fn compress_bytes(input: &[u8]) -> Vec<u8> {
    let checksum = crc32(input);
    let mut out = Vec::with_capacity(HEADER_LEN + input.len() / 2);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(input.len() as u64).to_le_bytes());
    out.extend_from_slice(&checksum.to_le_bytes());

    if input.is_empty() {
        return out;
    }

    let mut freqs = [0_u64; 256];
    for &byte in input {
        freqs[usize::from(byte)] += 1;
    }

    let Some(root) = build_tree(&freqs) else {
        return out;
    };
    let mut codes = [BitCode::default(); 256];
    build_codes(&root, 0, 0, &mut codes);

    let mut writer = BitWriter::with_capacity(input.len() / 2 + 32);
    serialize_tree(&root, &mut writer);
    for &byte in input {
        writer.write_code(codes[usize::from(byte)]);
    }

    out.extend_from_slice(&writer.finish());
    out
}

/// Descomprime dados no formato `HUF1` usando o limite padrão de saída (`DEFAULT_MAX_OUTPUT_SIZE`).
pub fn decompress_bytes(input: &[u8]) -> Result<Vec<u8>, HuffmanError> {
    decompress_bytes_with_limit(input, DEFAULT_MAX_OUTPUT_SIZE)
}

/// Descomprime dados no formato `HUF1`, rejeitando saídas maiores que `max_output_size`.
pub fn decompress_bytes_with_limit(
    input: &[u8],
    max_output_size: usize,
) -> Result<Vec<u8>, HuffmanError> {
    if input.len() < HEADER_LEN {
        return Err(HuffmanError::TruncatedData);
    }
    if &input[0..4] != MAGIC {
        return Err(HuffmanError::InvalidMagic);
    }

    let mut len_bytes = [0_u8; 8];
    len_bytes.copy_from_slice(&input[4..12]);
    let original_len = u64::from_le_bytes(len_bytes);

    let mut crc_bytes = [0_u8; 4];
    crc_bytes.copy_from_slice(&input[12..16]);
    let expected_crc = u32::from_le_bytes(crc_bytes);

    if original_len > max_output_size as u64 {
        return Err(HuffmanError::OutputLimitExceeded {
            requested: original_len,
            limit: max_output_size,
        });
    }

    if original_len == 0 {
        if input.len() != HEADER_LEN {
            return Err(HuffmanError::CorruptedPayload(
                "Bytes excedentes em arquivo comprimido vazio",
            ));
        }
        let actual_crc = crc32(&[]);
        if actual_crc != expected_crc {
            return Err(HuffmanError::ChecksumMismatch {
                expected: expected_crc,
                actual: actual_crc,
            });
        }
        return Ok(Vec::new());
    }

    let mut reader = BitReader::new(&input[HEADER_LEN..]);
    let mut seen = [false; 256];
    let mut node_count = 0;
    let root = deserialize_tree(&mut reader, &mut seen, &mut node_count)?;

    let target_len =
        usize::try_from(original_len).map_err(|_| HuffmanError::OutputLimitExceeded {
            requested: original_len,
            limit: max_output_size,
        })?;

    let output = match &root {
        Node::Leaf { symbol, .. } => {
            reader.verify_trailing_padding()?;
            vec![*symbol; target_len]
        }
        Node::Internal { .. } => {
            // Em árvores com >= 2 símbolos, cada símbolo requer pelo menos 1 bit no payload
            if original_len > reader.remaining_bits() {
                return Err(HuffmanError::TruncatedData);
            }
            let mut out = Vec::with_capacity(target_len);
            for _ in 0..target_len {
                let mut current = &root;
                while let Node::Internal { left, right, .. } = current {
                    current = if reader.read_bit()? { right } else { left };
                }
                if let Node::Leaf { symbol, .. } = current {
                    out.push(*symbol);
                }
            }
            reader.verify_trailing_padding()?;
            out
        }
    };

    let actual_crc = crc32(&output);
    if actual_crc != expected_crc {
        return Err(HuffmanError::ChecksumMismatch {
            expected: expected_crc,
            actual: actual_crc,
        });
    }

    Ok(output)
}

/// Comprime dados de um fluxo genérico (`Read`) gravando o formato `HUF1` em `Write`.
pub fn compress_stream<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
) -> Result<CompressionStats, HuffmanError> {
    let mut input = Vec::new();
    reader.read_to_end(&mut input)?;
    let compressed = compress_bytes(&input);
    writer.write_all(&compressed)?;
    writer.flush()?;

    Ok(CompressionStats {
        original_bytes: input.len(),
        compressed_bytes: compressed.len(),
    })
}

/// Descomprime um fluxo `HUF1` (`Read`) restaurando os bytes originais em `Write`.
pub fn decompress_stream<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
) -> Result<usize, HuffmanError> {
    let mut compressed = Vec::new();
    reader.read_to_end(&mut compressed)?;
    let restored = decompress_bytes(&compressed)?;
    writer.write_all(&restored)?;
    writer.flush()?;
    Ok(restored.len())
}

/// Comprime um arquivo em disco para o caminho de destino no formato binário `HUF1`.
/// Lê e comprime integralmente os dados antes de abrir o destino, preservando a origem
/// mesmo quando ambos os caminhos apontam para o mesmo arquivo.
pub fn compress_file(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
) -> Result<CompressionStats, HuffmanError> {
    let input = fs::read(input_path)?;
    let compressed = compress_bytes(&input);
    fs::write(output_path, &compressed)?;

    Ok(CompressionStats {
        original_bytes: input.len(),
        compressed_bytes: compressed.len(),
    })
}

/// Descomprime um arquivo `.huf` em disco restaurando o arquivo original no caminho de destino.
/// Lê e valida integralmente a entrada antes de criar ou sobrescrever o destino, evitando
/// truncamento em caso de arquivo corrompido ou quando origem e destino são o mesmo caminho.
pub fn decompress_file(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
) -> Result<usize, HuffmanError> {
    let compressed = fs::read(input_path)?;
    let restored = decompress_bytes(&compressed)?;
    fs::write(output_path, &restored)?;
    Ok(restored.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_crc32_standard_vector() {
        assert_eq!(crc32(b""), 0x0000_0000);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn test_empty_and_single_symbol_roundtrip() {
        let empty_compressed = compress_bytes(b"");
        assert_eq!(empty_compressed.len(), HEADER_LEN);
        assert_eq!(decompress_bytes(&empty_compressed).unwrap(), b"");

        let single = b"x";
        let single_compressed = compress_bytes(single);
        assert_eq!(decompress_bytes(&single_compressed).unwrap(), single);

        // 10.000 bytes iguais comprimem para apenas cabeçalho (16B) + árvore de 1 folha (2B) = 18B
        let repeated = vec![b'A'; 10_000];
        let repeated_compressed = compress_bytes(&repeated);
        assert_eq!(repeated_compressed.len(), HEADER_LEN + 2);
        assert_eq!(decompress_bytes(&repeated_compressed).unwrap(), repeated);
    }

    #[test]
    fn test_text_and_unicode_compression_ratio() {
        let text = "Estruturas de Dados II - UFPA: compressão sem perdas com árvore de Huffman serializada em arquivo binário!\n"
            .repeat(40);
        let compressed = compress_bytes(text.as_bytes());
        let restored = decompress_bytes(&compressed).unwrap();

        assert_eq!(restored, text.as_bytes());
        assert!(
            compressed.len() < text.len(),
            "Esperava redução: comprimido={} vs original={}",
            compressed.len(),
            text.len()
        );
    }

    #[test]
    fn test_all_256_byte_values_binary_roundtrip() {
        let mut data = Vec::new();
        for b in 0..=255_u8 {
            // Distribuição desbalanceada contendo todos os 256 valores possíveis de byte
            let reps = if b < 10 { 25 } else { 1 };
            for _ in 0..reps {
                data.push(b);
            }
        }

        let compressed = compress_bytes(&data);
        let restored = decompress_bytes(&compressed).unwrap();
        assert_eq!(restored, data);
    }

    #[test]
    fn test_deep_unbalanced_tree_codes() {
        // Frequências estilo Fibonacci produzem árvore profundamente desbalanceada (>16 bits de profundidade)
        let mut data = Vec::new();
        let mut a = 1_usize;
        let mut b = 1_usize;
        for sym in 0_u8..20 {
            for _ in 0..a {
                data.push(sym);
            }
            let next = a + b;
            a = b;
            b = next;
        }

        let compressed = compress_bytes(&data);
        let restored = decompress_bytes(&compressed).unwrap();
        assert_eq!(restored, data);
        assert!(compressed.len() < data.len());
    }

    #[test]
    fn test_file_compression_and_decompression_on_disk() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base =
            std::env::temp_dir().join(format!("ed2_huffman_{}_{}", std::process::id(), stamp));
        let src_path = base.with_extension("txt");
        let huf_path = base.with_extension("huf");
        let out_path = base.with_extension("restored.txt");

        let payload = "para cada rosa rosa, uma rosa é uma rosa\n".repeat(120);
        fs::write(&src_path, payload.as_bytes()).unwrap();

        let stats = compress_file(&src_path, &huf_path).unwrap();
        assert_eq!(stats.original_bytes, payload.len());
        assert!(stats.compressed_bytes < stats.original_bytes);
        assert!(stats.space_savings_percent() > 30.0);

        let restored_len = decompress_file(&huf_path, &out_path).unwrap();
        assert_eq!(restored_len, payload.len());
        assert_eq!(fs::read(&out_path).unwrap(), payload.as_bytes());

        let _ = fs::remove_file(&src_path);
        let _ = fs::remove_file(&huf_path);
        let _ = fs::remove_file(&out_path);
    }

    #[test]
    fn test_in_place_file_compression_and_decompression() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "ed2_huffman_inplace_{}_{}.dat",
            std::process::id(),
            stamp
        ));

        let payload = "compressao in-place sem perda de dados\n".repeat(80);
        fs::write(&path, payload.as_bytes()).unwrap();

        let stats = compress_file(&path, &path).unwrap();
        assert_eq!(stats.original_bytes, payload.len());
        assert!(stats.compressed_bytes > HEADER_LEN);
        assert!(stats.compressed_bytes < stats.original_bytes);

        let restored_len = decompress_file(&path, &path).unwrap();
        assert_eq!(restored_len, payload.len());
        assert_eq!(fs::read(&path).unwrap(), payload.as_bytes());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_decompress_corrupted_file_preserves_existing_destination() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!(
            "ed2_huffman_preserve_{}_{}",
            std::process::id(),
            stamp
        ));
        let bad_huf_path = base.with_extension("huf");
        let existing_out_path = base.with_extension("out");

        let sentinel = b"conteudo existente que nao pode ser apagado";
        fs::write(&bad_huf_path, b"DADOS_CORROMPIDOS").unwrap();
        fs::write(&existing_out_path, sentinel).unwrap();

        assert!(matches!(
            decompress_file(&bad_huf_path, &existing_out_path),
            Err(HuffmanError::InvalidMagic)
        ));
        assert_eq!(fs::read(&existing_out_path).unwrap(), sentinel);

        let _ = fs::remove_file(&bad_huf_path);
        let _ = fs::remove_file(&existing_out_path);
    }

    #[test]
    fn test_stream_roundtrip() {
        let original = b"teste de fluxo com Cursor em memoria: aaaaaabbbbcccdde".to_vec();
        let mut encoded = Vec::new();
        let stats = compress_stream(Cursor::new(&original), &mut encoded).unwrap();
        assert_eq!(stats.original_bytes, original.len());
        assert_eq!(stats.compressed_bytes, encoded.len());

        let mut decoded = Vec::new();
        let written = decompress_stream(Cursor::new(&encoded), &mut decoded).unwrap();
        assert_eq!(written, original.len());
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_corrupted_and_malicious_inputs() {
        // 1. Magic inválido
        let mut bad_magic = compress_bytes(b"hello world");
        bad_magic[0] = b'X';
        assert!(matches!(
            decompress_bytes(&bad_magic),
            Err(HuffmanError::InvalidMagic)
        ));

        // 2. Cabeçalho ou payload truncado
        assert!(matches!(
            decompress_bytes(b"HUF1"),
            Err(HuffmanError::TruncatedData)
        ));
        let valid = compress_bytes(b"estruturas de dados 2 - huffman!".repeat(10).as_slice());
        assert!(matches!(
            decompress_bytes(&valid[..valid.len() - 3]),
            Err(HuffmanError::TruncatedData)
        ));

        // 3. Bit alterado no payload detectado por CRC32 ou padding
        let mut mutated = valid;
        let mid = HEADER_LEN + (mutated.len() - HEADER_LEN) / 2;
        mutated[mid] ^= 0x04;
        assert!(decompress_bytes(&mutated).is_err());
        mutated[mid] ^= 0x04;

        // 4. Bytes excedentes no fim
        mutated.push(0x00);
        assert!(matches!(
            decompress_bytes(&mutated),
            Err(HuffmanError::CorruptedPayload(_))
        ));

        // 5. Bit de padding não nulo (arquivo de 1 símbolo 'Z' = 0x5A tem 7 bits de padding no último byte)
        let mut bad_padding = compress_bytes(&[b'Z'; 50]);
        *bad_padding.last_mut().unwrap() |= 0x01;
        assert!(matches!(
            decompress_bytes(&bad_padding),
            Err(HuffmanError::CorruptedPayload(_))
        ));

        // 6. Árvore corrompida com símbolo duplicado
        let mut dup_tree = Vec::new();
        dup_tree.extend_from_slice(MAGIC);
        dup_tree.extend_from_slice(&2_u64.to_le_bytes());
        dup_tree.extend_from_slice(&crc32(b"aa").to_le_bytes());
        let mut bw = BitWriter::with_capacity(8);
        bw.write_bit(false); // nó interno
        bw.write_bit(true);
        bw.write_byte(b'a'); // folha 'a'
        bw.write_bit(true);
        bw.write_byte(b'a'); // folha duplicada 'a'
        dup_tree.extend_from_slice(&bw.finish());
        assert!(matches!(
            decompress_bytes(&dup_tree),
            Err(HuffmanError::CorruptedTree(_))
        ));

        // 7. Proteção contra zip bomb (limite de saída excedido)
        let bomb = compress_bytes(&vec![b'B'; 5_000]);
        assert!(matches!(
            decompress_bytes_with_limit(&bomb, 1_024),
            Err(HuffmanError::OutputLimitExceeded {
                requested: 5_000,
                limit: 1_024
            })
        ));
    }

    #[test]
    fn test_pseudo_random_roundtrip_and_determinism() {
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };

        for case in 0..60 {
            let len = (next_u64() % 1_500) as usize + 1;
            let alphabet_mask = match case % 3 {
                0 => 0x07, // baixa entropia (8 símbolos)
                1 => 0x3F, // entropia média (64 símbolos)
                _ => 0xFF, // alta entropia (256 símbolos)
            };

            let mut input = Vec::with_capacity(len);
            for _ in 0..len {
                input.push((next_u64() as u8) & alphabet_mask);
            }

            let c1 = compress_bytes(&input);
            let c2 = compress_bytes(&input);
            assert_eq!(c1, c2, "Compressão deve ser 100% determinística");

            let restored = decompress_bytes(&c1).unwrap();
            assert_eq!(restored, input);
        }
    }

    // Contribuicao de Ingrid Noronha
    // Testes de regressao para limites e integridade de dados.

    #[test]
    fn test_decompression_exact_output_limit() {
        let single_symbol = [b'A'; 64];
        let multiple_symbols = b"estruturas de dados e algoritmos";

        for original in [single_symbol.as_slice(), multiple_symbols.as_slice()] {
            let compressed = compress_bytes(original);
            let limit = original.len();

            let restored = decompress_bytes_with_limit(&compressed, limit).unwrap();

            assert_eq!(restored, original);

            assert!(matches!(
                decompress_bytes_with_limit(&compressed, limit - 1),
                Err(HuffmanError::OutputLimitExceeded {
                    requested,
                    limit: actual_limit
                }) if requested == original.len() as u64
                    && actual_limit == limit - 1
            ));
        }
    }

    #[test]
    fn test_decompression_zero_output_limit() {
        let empty = compress_bytes(b"");

        assert!(decompress_bytes_with_limit(&empty, 0).unwrap().is_empty());

        let non_empty = compress_bytes(b"A");

        assert!(matches!(
            decompress_bytes_with_limit(&non_empty, 0),
            Err(HuffmanError::OutputLimitExceeded {
                requested: 1,
                limit: 0
            })
        ));
    }

    #[test]
    fn test_compress_missing_source_preserves_destination() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let dir = std::env::temp_dir().join(format!(
            "ed2_huffman_missing_source_{}_{}",
            std::process::id(),
            stamp
        ));

        fs::create_dir(&dir).unwrap();

        let missing_path = dir.join("missing.txt");
        let destination = dir.join("existing.huf");
        let sentinel = b"conteudo original do destino";

        fs::write(&destination, sentinel).unwrap();

        let result = compress_file(&missing_path, &destination);
        let preserved = fs::read(&destination);

        fs::remove_dir_all(&dir).unwrap();

        assert!(matches!(
            result,
            Err(HuffmanError::Io(err))
                if err.kind() == io::ErrorKind::NotFound
        ));

        assert_eq!(preserved.unwrap(), sentinel);
    }

    #[test]
    fn test_in_place_checksum_error_preserves_file() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let path = std::env::temp_dir().join(format!(
            "ed2_huffman_checksum_{}_{}.huf",
            std::process::id(),
            stamp
        ));

        let original = b"teste de integridade com Huffman";
        let mut compressed = compress_bytes(original);

        // Altera apenas o CRC32 armazenado no cabecalho.
        compressed[12] ^= 0x01;

        fs::write(&path, &compressed).unwrap();

        let result = decompress_file(&path, &path);
        let preserved = fs::read(&path);

        fs::remove_file(&path).unwrap();

        assert!(matches!(result, Err(HuffmanError::ChecksumMismatch { .. })));

        assert_eq!(preserved.unwrap(), compressed);
    }

    #[test]
    fn test_stream_checksum_error_preserves_output() {
        let mut compressed = compress_bytes(b"validacao de integridade em fluxos de dados");

        // Invalida o checksum sem modificar a arvore ou o payload.
        compressed[12] ^= 0x01;

        let sentinel = b"conteudo existente no fluxo";
        let mut output = sentinel.to_vec();

        let result = decompress_stream(Cursor::new(&compressed), &mut output);

        assert!(matches!(result, Err(HuffmanError::ChecksumMismatch { .. })));

        assert_eq!(output, sentinel);
    }
}
