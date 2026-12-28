// Filtro de Bloom (Bloom Filter) com Vetor de Bits Compactado e Hashing Duplo Aprimorado
// Aluno: Andrielson Lopes Estumano

use std::fmt;
use std::hash::{Hash, Hasher};

const MAGIC: &[u8; 4] = b"BLM1";
const HEADER_LEN: usize = 16; // 4 (magic) + 8 (num_bits) + 4 (num_hashes)
const MAX_BITS: usize = 1 << 30; // Limite de 128 MiB para evitar alocações abusivas

const SEED_1: u64 = 0x243F_6A88_85A3_08D3;
const SEED_2: u64 = 0x9E37_79B9_7F4A_7C15;

/// Erros possíveis na criação, combinação ou desserialização de um Bloom Filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BloomError {
    InvalidCapacity,
    InvalidFalsePositiveRate,
    InvalidDimensions,
    FilterTooLarge,
    IncompatibleFilters {
        left_bits: usize,
        left_hashes: u32,
        right_bits: usize,
        right_hashes: u32,
    },
    InvalidMagic,
    TruncatedData,
    CorruptedData(&'static str),
}

impl fmt::Display for BloomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCapacity => {
                write!(f, "A quantidade esperada de itens deve ser maior que zero")
            }
            Self::InvalidFalsePositiveRate => {
                write!(
                    f,
                    "A taxa de falsos positivos deve estar no intervalo aberto (0, 1)"
                )
            }
            Self::InvalidDimensions => {
                write!(
                    f,
                    "O número de bits e de funções hash devem ser maiores que zero"
                )
            }
            Self::FilterTooLarge => write!(f, "Tamanho do filtro excede o limite suportado"),
            Self::IncompatibleFilters {
                left_bits,
                left_hashes,
                right_bits,
                right_hashes,
            } => write!(
                f,
                "Filtros incompatíveis: ({left_bits} bits, {left_hashes} hashes) vs ({right_bits} bits, {right_hashes} hashes)"
            ),
            Self::InvalidMagic => write!(f, "Cabeçalho inválido: formato esperado BLM1"),
            Self::TruncatedData => write!(f, "Dados serializados incompletos"),
            Self::CorruptedData(msg) => write!(f, "Dados serializados corrompidos: {msg}"),
        }
    }
}

impl std::error::Error for BloomError {}

/// Hasher FNV-1a 64-bit com finalizador de avalanche SplitMix64 (sem std::collections).
struct SplitMixFnvHasher {
    state: u64,
    seed: u64,
}

impl SplitMixFnvHasher {
    fn new(seed: u64) -> Self {
        Self {
            state: 0xCBF2_9CE4_8422_2325_u64 ^ seed,
            seed,
        }
    }

    fn mix64(mut z: u64) -> u64 {
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Hasher for SplitMixFnvHasher {
    fn finish(&self) -> u64 {
        Self::mix64(self.state.wrapping_add(self.seed))
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.state ^= u64::from(byte);
            self.state = self.state.wrapping_mul(0x0100_0000_01B3);
        }
    }
}

/// Estrutura probabilística de pertinência sem falsos negativos e com taxa controlada de falsos positivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BloomFilter {
    bits: Vec<u64>,
    num_bits: usize,
    num_hashes: u32,
}

impl BloomFilter {
    /// Cria um Bloom Filter com número ótimo de bits (m) e funções hash (k) para
    /// `expected_items` elementos e taxa alvo de falsos positivos `fp_rate` em `(0, 1)`.
    pub fn with_false_positive_rate(
        expected_items: usize,
        fp_rate: f64,
    ) -> Result<Self, BloomError> {
        if expected_items == 0 {
            return Err(BloomError::InvalidCapacity);
        }
        if !fp_rate.is_finite() || fp_rate <= 0.0 || fp_rate >= 1.0 {
            return Err(BloomError::InvalidFalsePositiveRate);
        }

        let ln2 = std::f64::consts::LN_2;
        let m_f64 = (-(expected_items as f64) * fp_rate.ln() / (ln2 * ln2)).ceil();
        if !m_f64.is_finite() || m_f64 > MAX_BITS as f64 {
            return Err(BloomError::FilterTooLarge);
        }

        let num_bits = (m_f64 as usize).max(1);
        let k_f64 = ((num_bits as f64 / expected_items as f64) * ln2).round();
        let num_hashes = (k_f64 as u32).max(1);

        Self::with_dimensions(num_bits, num_hashes)
    }

    /// Cria um Bloom Filter com dimensões explícitas `num_bits` (m) e `num_hashes` (k).
    pub fn with_dimensions(num_bits: usize, num_hashes: u32) -> Result<Self, BloomError> {
        if num_bits == 0 || num_hashes == 0 {
            return Err(BloomError::InvalidDimensions);
        }
        if num_bits > MAX_BITS {
            return Err(BloomError::FilterTooLarge);
        }

        let num_words = num_bits.div_ceil(64);
        Ok(Self {
            bits: vec![0_u64; num_words],
            num_bits,
            num_hashes,
        })
    }

    pub fn num_bits(&self) -> usize {
        self.num_bits
    }

    pub fn num_hashes(&self) -> u32 {
        self.num_hashes
    }

    /// Retorna quantos bits estão atualmente marcados com 1.
    pub fn set_bits(&self) -> usize {
        self.bits.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.set_bits() == 0
    }

    /// Fração de bits ligados no filtro (`set_bits / num_bits`).
    pub fn fill_ratio(&self) -> f64 {
        self.set_bits() as f64 / self.num_bits as f64
    }

    /// Estima a quantidade de elementos distintos inseridos pela fórmula de Swamidass-Baldi:
    /// n* = -(m / k) * ln(1 - X / m).
    pub fn estimated_count(&self) -> f64 {
        let set = self.set_bits();
        if set == 0 {
            return 0.0;
        }
        if set == self.num_bits {
            return f64::INFINITY;
        }
        let m = self.num_bits as f64;
        let k = f64::from(self.num_hashes);
        let ratio = set as f64 / m;
        -(m / k) * (-ratio).ln_1p()
    }

    /// Estima a taxa atual de falsos positivos com base na ocupação real: (X / m)^k.
    pub fn estimated_fp_rate(&self) -> f64 {
        self.fill_ratio().powf(f64::from(self.num_hashes))
    }

    fn hash_with_seed<T: Hash + ?Sized>(item: &T, seed: u64) -> u64 {
        let mut hasher = SplitMixFnvHasher::new(seed);
        item.hash(&mut hasher);
        hasher.finish()
    }

    fn hash_pair<T: Hash + ?Sized>(item: &T) -> (u64, u64) {
        let h1 = Self::hash_with_seed(item, SEED_1);
        let h2 = Self::hash_with_seed(item, SEED_2) | 1;
        (h1, h2)
    }

    /// Insere um elemento no filtro. Retorna `true` se ao menos um bit mudou de 0 para 1
    /// (indicando com certeza que o item ainda não estava presente).
    pub fn insert<T: Hash + ?Sized>(&mut self, item: &T) -> bool {
        let mut flipped = false;
        let (mut h1, mut h2) = Self::hash_pair(item);
        let m = self.num_bits as u64;

        // Enhanced double hashing: g_i(x) = (h1 + i*h2 + i*(i-1)/2) mod m
        for i in 0..self.num_hashes {
            let bit_idx = (h1 % m) as usize;
            let word = &mut self.bits[bit_idx / 64];
            let mask = 1_u64 << (bit_idx % 64);
            if (*word & mask) == 0 {
                *word |= mask;
                flipped = true;
            }
            h1 = h1.wrapping_add(h2);
            h2 = h2.wrapping_add(u64::from(i));
        }

        flipped
    }

    /// Verifica se o elemento pode estar no conjunto.
    /// `false` garante ausência absoluta; `true` indica presença provável.
    pub fn contains<T: Hash + ?Sized>(&self, item: &T) -> bool {
        let (mut h1, mut h2) = Self::hash_pair(item);
        let m = self.num_bits as u64;

        for i in 0..self.num_hashes {
            let bit_idx = (h1 % m) as usize;
            let mask = 1_u64 << (bit_idx % 64);
            if (self.bits[bit_idx / 64] & mask) == 0 {
                return false;
            }
            h1 = h1.wrapping_add(h2);
            h2 = h2.wrapping_add(u64::from(i));
        }

        true
    }

    /// Zera todos os bits do filtro mantendo suas dimensões.
    pub fn clear(&mut self) {
        for word in &mut self.bits {
            *word = 0;
        }
    }

    fn ensure_compatible(&self, other: &Self) -> Result<(), BloomError> {
        if self.num_bits != other.num_bits || self.num_hashes != other.num_hashes {
            return Err(BloomError::IncompatibleFilters {
                left_bits: self.num_bits,
                left_hashes: self.num_hashes,
                right_bits: other.num_bits,
                right_hashes: other.num_hashes,
            });
        }
        Ok(())
    }

    /// Realiza a união (OR bit a bit) de outro filtro compatível diretamente em `self`.
    pub fn union_in_place(&mut self, other: &Self) -> Result<(), BloomError> {
        self.ensure_compatible(other)?;
        for (a, &b) in self.bits.iter_mut().zip(&other.bits) {
            *a |= b;
        }
        Ok(())
    }

    /// Retorna um novo filtro representando a união (A ∪ B) de dois filtros compatíveis.
    pub fn union(&self, other: &Self) -> Result<Self, BloomError> {
        let mut combined = self.clone();
        combined.union_in_place(other)?;
        Ok(combined)
    }

    /// Retorna um novo filtro representando a interseção (AND bit a bit) de dois filtros compatíveis.
    /// Garante zero falsos negativos para elementos presentes simultaneamente em A e B.
    pub fn intersection(&self, other: &Self) -> Result<Self, BloomError> {
        self.ensure_compatible(other)?;
        let bits = self
            .bits
            .iter()
            .zip(&other.bits)
            .map(|(&a, &b)| a & b)
            .collect();

        Ok(Self {
            bits,
            num_bits: self.num_bits,
            num_hashes: self.num_hashes,
        })
    }

    /// Serializa o filtro no formato binário compacto `BLM1`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_LEN + self.bits.len() * 8);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.num_bits as u64).to_le_bytes());
        out.extend_from_slice(&self.num_hashes.to_le_bytes());
        for &word in &self.bits {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out
    }

    /// Reconstrói um filtro a partir de bytes gerados por `to_bytes`, validando integridade.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, BloomError> {
        if bytes.len() < HEADER_LEN {
            return Err(BloomError::TruncatedData);
        }
        if &bytes[0..4] != MAGIC {
            return Err(BloomError::InvalidMagic);
        }

        let mut bits_len_bytes = [0_u8; 8];
        bits_len_bytes.copy_from_slice(&bytes[4..12]);
        let num_bits_u64 = u64::from_le_bytes(bits_len_bytes);

        let mut hashes_bytes = [0_u8; 4];
        hashes_bytes.copy_from_slice(&bytes[12..16]);
        let num_hashes = u32::from_le_bytes(hashes_bytes);

        if num_bits_u64 == 0 || num_hashes == 0 {
            return Err(BloomError::InvalidDimensions);
        }

        let num_bits = usize::try_from(num_bits_u64).map_err(|_| BloomError::FilterTooLarge)?;
        if num_bits > MAX_BITS {
            return Err(BloomError::FilterTooLarge);
        }

        let num_words = num_bits.div_ceil(64);
        let expected_len = num_words
            .checked_mul(8)
            .and_then(|n| n.checked_add(HEADER_LEN))
            .ok_or(BloomError::FilterTooLarge)?;

        if bytes.len() != expected_len {
            return Err(BloomError::CorruptedData(
                "Tamanho do payload incompatível com o cabeçalho",
            ));
        }

        let mut bits = Vec::with_capacity(num_words);
        for chunk in bytes[HEADER_LEN..].chunks_exact(8) {
            let mut arr = [0_u8; 8];
            arr.copy_from_slice(chunk);
            bits.push(u64::from_le_bytes(arr));
        }

        let rem = num_bits % 64;
        if rem != 0 {
            let valid_mask = (1_u64 << rem) - 1;
            if let Some(&last) = bits.last()
                && (last & !valid_mask) != 0
            {
                return Err(BloomError::CorruptedData(
                    "Bits de preenchimento não nulos no último bloco",
                ));
            }
        }

        Ok(Self {
            bits,
            num_bits,
            num_hashes,
        })
    }
}

impl fmt::Display for BloomFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "BloomFilter {{ bits: {}, hashes: {}, ocupacao: {:.2}%, estimativa_itens: {:.1} }}",
            self.num_bits,
            self.num_hashes,
            self.fill_ratio() * 100.0,
            self.estimated_count()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_optimal_parameters_and_validation() {
        assert_eq!(
            BloomFilter::with_false_positive_rate(0, 0.01),
            Err(BloomError::InvalidCapacity)
        );
        assert_eq!(
            BloomFilter::with_false_positive_rate(100, 0.0),
            Err(BloomError::InvalidFalsePositiveRate)
        );
        assert_eq!(
            BloomFilter::with_false_positive_rate(100, 1.0),
            Err(BloomError::InvalidFalsePositiveRate)
        );
        assert_eq!(
            BloomFilter::with_false_positive_rate(100, -0.5),
            Err(BloomError::InvalidFalsePositiveRate)
        );
        assert_eq!(
            BloomFilter::with_false_positive_rate(100, f64::NAN),
            Err(BloomError::InvalidFalsePositiveRate)
        );
        assert_eq!(
            BloomFilter::with_dimensions(0, 3),
            Err(BloomError::InvalidDimensions)
        );
        assert_eq!(
            BloomFilter::with_dimensions(64, 0),
            Err(BloomError::InvalidDimensions)
        );

        // Para n = 1000 e p = 0.01: m ótimo = 9586 bits, k ótimo = 7 hashes
        let bf = BloomFilter::with_false_positive_rate(1_000, 0.01).unwrap();
        assert_eq!(bf.num_bits(), 9_586);
        assert_eq!(bf.num_hashes(), 7);
        assert!(bf.is_empty());
    }

    #[test]
    fn test_zero_false_negatives_and_multiple_types() {
        let mut bf = BloomFilter::with_false_positive_rate(200, 0.001).unwrap();

        let words = ["ufpa", "rust", "huffman", "trie", "bloom", "árvore"];
        for w in words {
            assert!(bf.insert(w));
            assert!(!bf.insert(w)); // reinserção não liga novos bits
        }
        for w in words {
            assert!(bf.contains(w));
        }

        let ints = [-1_i32, 1, -42, 42, 0, i32::MIN, i32::MAX];
        for n in ints {
            bf.insert(&n);
        }
        for n in ints {
            assert!(bf.contains(&n));
        }
    }

    #[test]
    fn test_empirical_false_positive_rate_and_cardinality_estimate() {
        let expected_items = 2_000_usize;
        let target_fp = 0.01;
        let mut bf = BloomFilter::with_false_positive_rate(expected_items, target_fp).unwrap();

        for i in 0..expected_items {
            bf.insert(&format!("item-{i}"));
        }

        // Zero falsos negativos
        for i in 0..expected_items {
            assert!(bf.contains(&format!("item-{i}")));
        }

        // Estimativa de Swamidass-Baldi deve ficar próxima de 2000
        let est = bf.estimated_count();
        assert!(
            (1_800.0..=2_200.0).contains(&est),
            "Estimativa fora do esperado: {est}"
        );

        // Testa 10.000 elementos disjuntos para medir a taxa real de falsos positivos
        let probes = 10_000_usize;
        let mut false_positives = 0_usize;
        for i in 0..probes {
            if bf.contains(&format!("ausente-{i}")) {
                false_positives += 1;
            }
        }

        let empirical_fp = false_positives as f64 / probes as f64;
        assert!(
            empirical_fp < 0.02,
            "Taxa empírica de falsos positivos acima do esperado: {empirical_fp:.4}"
        );
    }

    #[test]
    fn test_union_and_intersection_properties() {
        let mut a = BloomFilter::with_false_positive_rate(300, 0.005).unwrap();
        let mut b = BloomFilter::with_false_positive_rate(300, 0.005).unwrap();

        for i in 0..100_i32 {
            a.insert(&i);
        }
        for i in 50..150_i32 {
            b.insert(&i);
        }

        let union_ab = a.union(&b).unwrap();
        let union_ba = b.union(&a).unwrap();
        assert_eq!(union_ab, union_ba); // comutatividade
        assert_eq!(a.union(&a).unwrap(), a); // idempotência

        for i in 0..150_i32 {
            assert!(union_ab.contains(&i));
        }

        let inter_ab = a.intersection(&b).unwrap();
        for i in 50..100_i32 {
            assert!(inter_ab.contains(&i));
        }

        // Filtros com dimensões distintas devem retornar erro explícito
        let other = BloomFilter::with_dimensions(128, 3).unwrap();
        assert!(matches!(
            a.union(&other),
            Err(BloomError::IncompatibleFilters { .. })
        ));
        assert!(matches!(
            a.intersection(&other),
            Err(BloomError::IncompatibleFilters { .. })
        ));
    }

    #[test]
    fn test_serialization_roundtrip_and_corruption_checks() {
        // 100 bits não é múltiplo de 64 -> testa validação dos bits de padding finais
        let mut bf = BloomFilter::with_dimensions(100, 4).unwrap();
        bf.insert("belém");
        bf.insert("computação");
        bf.insert(&2026_i32);

        let bytes = bf.to_bytes();
        let restored = BloomFilter::from_bytes(&bytes).unwrap();
        assert_eq!(restored, bf);
        assert!(restored.contains("belém"));
        assert!(restored.contains("computação"));
        assert!(restored.contains(&2026_i32));

        // Magic inválido
        let mut bad_magic = bytes.clone();
        bad_magic[0] = b'X';
        assert_eq!(
            BloomFilter::from_bytes(&bad_magic),
            Err(BloomError::InvalidMagic)
        );

        // Cabeçalho truncado
        assert_eq!(
            BloomFilter::from_bytes(&bytes[..8]),
            Err(BloomError::TruncatedData)
        );

        // Payload com tamanho incompatível
        assert!(matches!(
            BloomFilter::from_bytes(&bytes[..bytes.len() - 1]),
            Err(BloomError::CorruptedData(_))
        ));

        // Bit de padding não nulo no último bloco (100 % 64 = 36, logo bit 63 do último u64 é inválido)
        let mut bad_padding = bytes;
        *bad_padding.last_mut().unwrap() |= 0x80;
        assert!(matches!(
            BloomFilter::from_bytes(&bad_padding),
            Err(BloomError::CorruptedData(_))
        ));
    }

    #[test]
    fn test_clear_saturation_and_display() {
        let mut bf = BloomFilter::with_dimensions(8, 3).unwrap();
        for i in 0..50_i32 {
            bf.insert(&i);
        }

        assert_eq!(bf.set_bits(), 8);
        assert!(bf.estimated_count().is_infinite());
        assert_eq!(bf.estimated_fp_rate(), 1.0);
        assert!(format!("{bf}").contains("BloomFilter"));

        bf.clear();
        assert!(bf.is_empty());
        assert_eq!(bf.set_bits(), 0);
        assert_eq!(bf.estimated_count(), 0.0);
        assert_eq!(bf.estimated_fp_rate(), 0.0);
        assert!(!bf.contains(&0_i32));
    }

    #[test]
    fn test_differential_against_std_hashset() {
        let mut bf = BloomFilter::with_false_positive_rate(1_000, 0.01).unwrap();
        let mut reference: HashSet<i32> = HashSet::new();
        let mut seed: u64 = 0xB100_0F17_ED20_2026;

        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };

        for _ in 0..1_000 {
            let key = (next_u64() as i32) % 50_000;
            bf.insert(&key);
            reference.insert(key);
        }

        // Invariante fundamental: todo elemento no HashSet deve retornar true no BloomFilter
        for &key in &reference {
            assert!(bf.contains(&key));
        }

        // Consultas aleatórias: verifica ausência de falsos negativos e taxa controlada de FPs
        let mut absent_checks = 0_usize;
        let mut false_positives = 0_usize;

        for _ in 0..3_000 {
            let key = (next_u64() as i32) % 100_000;
            let in_ref = reference.contains(&key);
            let in_bf = bf.contains(&key);

            if in_ref {
                assert!(in_bf, "Falso negativo detectado para chave {key}");
            } else {
                absent_checks += 1;
                if in_bf {
                    false_positives += 1;
                }
            }
        }

        let fp_rate = false_positives as f64 / absent_checks as f64;
        assert!(
            fp_rate < 0.025,
            "Taxa de falsos positivos elevada no teste diferencial: {fp_rate:.4}"
        );
    }
}
