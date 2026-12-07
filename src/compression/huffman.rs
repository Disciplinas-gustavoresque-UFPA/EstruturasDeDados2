//! Compressão de Huffman.
//!
//! Autor: F Cabral (Fscript06)
//!
//! Funciona com qualquer sequência de bytes (`&[u8]`), então serve tanto para
//! cadeias na memória quanto para arquivos.
//!
//! # Como funciona
//! 1. Conta a frequência de cada byte.
//! 2. Monta uma árvore binária juntando sempre os dois nós mais raros
//!    (fila de prioridade). Bytes raros ficam mais fundo na árvore.
//! 3. O caminho da raiz até cada byte vira o código dele
//!    (esquerda = 0, direita = 1). Bytes frequentes ganham códigos curtos.
//! 4. Cada byte do original é trocado pelo seu código e os bits são empacotados.
//!
//! # Complexidade
//! Seja `n` o número de bytes da entrada e `k <= 256` o número de bytes
//! distintos.
//!
//! | Operação                  | Tempo                | Espaço extra |
//! |---------------------------|----------------------|--------------|
//! | contar frequências        | O(n)                 | O(1)         |
//! | construir a árvore        | O(k log k)           | O(k)         |
//! | gerar os códigos          | O(k * h)             | O(k * h)     |
//! | comprimir (total)         | O(n + k log k)       | O(n)         |
//! | descomprimir (total)      | O(n + k log k)       | O(n)         |
//!
//! `h` é a altura da árvore (no pior caso, `k - 1`). Como `k` é limitado a
//! 256, o custo da árvore é constante em relação a `n`, e o tempo total é
//! linear no tamanho da entrada. O pior caso para a árvore ocorre quando as
//! frequências seguem a sequência de Fibonacci, gerando uma árvore bem
//! desbalanceada (veja os testes).

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fs;

// ---------------------------------------------------------------------------
// Árvore de Huffman
// ---------------------------------------------------------------------------

/// Nó da árvore de Huffman.
///
/// Folha: `byte` é `Some(..)` e não tem filhos.
/// Nó interno: `byte` é `None` e tem filho esquerdo e direito.
struct No {
    freq: usize,
    /// Desempate para a árvore ser sempre igual para as mesmas frequências
    /// (necessário para descomprimir reconstruindo a árvore).
    ordem: usize,
    byte: Option<u8>,
    esq: Option<Box<No>>,
    dir: Option<Box<No>>,
}

// A BinaryHeap do Rust é uma heap de MÁXIMO. Invertendo a comparação aqui,
// ela passa a devolver sempre o nó de MENOR frequência.
impl Ord for No {
    fn cmp(&self, outro: &Self) -> Ordering {
        outro
            .freq
            .cmp(&self.freq)
            .then_with(|| outro.ordem.cmp(&self.ordem))
    }
}

impl PartialOrd for No {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }
}

impl PartialEq for No {
    fn eq(&self, outro: &Self) -> bool {
        self.freq == outro.freq && self.ordem == outro.ordem
    }
}

impl Eq for No {}

/// Conta quantas vezes cada um dos 256 valores de byte aparece.
fn contar_frequencias(dados: &[u8]) -> [usize; 256] {
    let mut freq = [0usize; 256];
    for &b in dados {
        freq[b as usize] += 1;
    }
    freq
}

/// Constrói a árvore de Huffman. Devolve `None` se não há nenhum byte.
fn construir_arvore(freq: &[usize; 256]) -> Option<Box<No>> {
    let mut heap = BinaryHeap::new();

    // Uma folha para cada byte que aparece.
    for (b, &f) in freq.iter().enumerate() {
        if f > 0 {
            heap.push(Box::new(No {
                freq: f,
                ordem: b,
                byte: Some(b as u8),
                esq: None,
                dir: None,
            }));
        }
    }

    // Junta repetidamente os dois nós mais raros num nó pai.
    let mut proximo_id = 256;
    while heap.len() > 1 {
        let a = heap.pop()?;
        let b = heap.pop()?;
        heap.push(Box::new(No {
            freq: a.freq + b.freq,
            ordem: proximo_id,
            byte: None,
            esq: Some(a),
            dir: Some(b),
        }));
        proximo_id += 1;
    }

    heap.pop()
}

/// Percorre a árvore e guarda, para cada byte, o seu código (lista de bits).
fn gerar_codigos(no: &No, prefixo: &mut Vec<bool>, tabela: &mut [Vec<bool>]) {
    if let Some(b) = no.byte {
        // Caso especial: só existe um byte diferente, a raiz é uma folha.
        // Usamos o código "0" para ele.
        tabela[b as usize] = if prefixo.is_empty() {
            vec![false]
        } else {
            prefixo.clone()
        };
        return;
    }
    if let Some(esq) = &no.esq {
        prefixo.push(false);
        gerar_codigos(esq, prefixo, tabela);
        prefixo.pop();
    }
    if let Some(dir) = &no.dir {
        prefixo.push(true);
        gerar_codigos(dir, prefixo, tabela);
        prefixo.pop();
    }
}

/// Monta a tabela de 256 posições (código vazio = byte não aparece).
fn tabela_de_codigos(raiz: &No) -> Vec<Vec<bool>> {
    let mut tabela = vec![Vec::new(); 256];
    gerar_codigos(raiz, &mut Vec::new(), &mut tabela);
    tabela
}

// ---------------------------------------------------------------------------
// Compressão e descompressão (em memória)
// ---------------------------------------------------------------------------

/// Resultado da compressão.
#[derive(Debug)]
pub struct Comprimido {
    /// Frequência de cada byte. Guardada para reconstruir a árvore ao
    /// descomprimir.
    pub frequencias: [usize; 256],
    /// Bits do conteúdo comprimido, empacotados em bytes.
    pub bytes: Vec<u8>,
    /// Quantos bits de `bytes` são válidos (o último byte pode ter sobra).
    pub num_bits: usize,
}

/// Comprime uma sequência de bytes.
pub fn comprimir(dados: &[u8]) -> Comprimido {
    let frequencias = contar_frequencias(dados);
    let mut bytes: Vec<u8> = Vec::new();
    let mut num_bits = 0;

    if let Some(raiz) = construir_arvore(&frequencias) {
        let tabela = tabela_de_codigos(&raiz);
        // `atual` acumula bits até completar 8; então vira um byte.
        let mut atual: u8 = 0;
        let mut preenchidos: u32 = 0;
        for &b in dados {
            for &bit in &tabela[b as usize] {
                atual = (atual << 1) | u8::from(bit);
                preenchidos += 1;
                num_bits += 1;
                if preenchidos == 8 {
                    bytes.push(atual);
                    atual = 0;
                    preenchidos = 0;
                }
            }
        }
        // Último byte incompleto: alinha os bits à esquerda.
        if preenchidos > 0 {
            bytes.push(atual << (8 - preenchidos));
        }
    }

    Comprimido {
        frequencias,
        bytes,
        num_bits,
    }
}

/// Descomprime, devolvendo os bytes originais.
/// Retorna erro se os dados estiverem inconsistentes.
pub fn descomprimir(c: &Comprimido) -> Result<Vec<u8>, String> {
    let raiz = match construir_arvore(&c.frequencias) {
        Some(r) => r,
        None => return Ok(Vec::new()), // entrada vazia
    };

    // Caso especial: só um byte diferente, repetido `freq` vezes.
    if let Some(b) = raiz.byte {
        if c.num_bits != raiz.freq {
            return Err("dados comprimidos inconsistentes".to_string());
        }
        return Ok(vec![b; raiz.freq]);
    }

    if c.bytes.len() * 8 < c.num_bits {
        return Err("dados comprimidos menores que o esperado".to_string());
    }

    let mut saida = Vec::new();
    let mut atual = &raiz;
    for i in 0..c.num_bits {
        let bit = (c.bytes[i / 8] >> (7 - i % 8)) & 1 == 1;
        // Bit 1 = desce para a direita; bit 0 = desce para a esquerda.
        let proximo = if bit {
            atual.dir.as_ref()
        } else {
            atual.esq.as_ref()
        };
        atual = proximo.ok_or("sequência de bits inválida")?;
        // Chegou numa folha: achou um byte, volta para a raiz.
        if let Some(b) = atual.byte {
            saida.push(b);
            atual = &raiz;
        }
    }
    Ok(saida)
}

/// Lista os códigos gerados (byte e código em texto de 0s e 1s).
/// Útil para visualizar e estudar o resultado.
pub fn codigos_legiveis(dados: &[u8]) -> Vec<(u8, String)> {
    let freq = contar_frequencias(dados);
    let mut lista = Vec::new();
    if let Some(raiz) = construir_arvore(&freq) {
        let tabela = tabela_de_codigos(&raiz);
        for (b, codigo) in tabela.iter().enumerate() {
            if !codigo.is_empty() {
                let texto = codigo.iter().map(|&x| if x { '1' } else { '0' }).collect();
                lista.push((b as u8, texto));
            }
        }
    }
    lista
}

// ---------------------------------------------------------------------------
// Formato de arquivo
// ---------------------------------------------------------------------------
//
//   [2 bytes]  quantidade N de bytes distintos
//   N vezes:   [1 byte: valor][8 bytes: frequência]
//   [8 bytes]  num_bits
//   [resto]    bits comprimidos
//
// Todos os números são gravados em little-endian.

/// Transforma o resultado da compressão em bytes prontos para gravar.
pub fn serializar(c: &Comprimido) -> Vec<u8> {
    let distintos = c.frequencias.iter().filter(|&&f| f > 0).count();
    let mut saida = Vec::new();
    saida.extend_from_slice(&(distintos as u16).to_le_bytes());
    for (b, &f) in c.frequencias.iter().enumerate() {
        if f > 0 {
            saida.push(b as u8);
            saida.extend_from_slice(&(f as u64).to_le_bytes());
        }
    }
    saida.extend_from_slice(&(c.num_bits as u64).to_le_bytes());
    saida.extend_from_slice(&c.bytes);
    saida
}

/// Lê `n` bytes a partir de `pos`, avançando `pos`.
fn ler<'a>(dados: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], String> {
    let fim = pos.checked_add(n).ok_or("arquivo inválido")?;
    let parte = dados
        .get(*pos..fim)
        .ok_or("arquivo corrompido ou incompleto")?;
    *pos = fim;
    Ok(parte)
}

/// Lê um número de 8 bytes (u64) em little-endian.
fn ler_u64(dados: &[u8], pos: &mut usize) -> Result<u64, String> {
    let parte = ler(dados, pos, 8)?;
    let mut buf = [0u8; 8];
    buf.copy_from_slice(parte);
    Ok(u64::from_le_bytes(buf))
}

/// Faz o caminho inverso de `serializar`.
pub fn desserializar(dados: &[u8]) -> Result<Comprimido, String> {
    let mut pos = 0;
    let mut frequencias = [0usize; 256];

    let cabecalho = ler(dados, &mut pos, 2)?;
    let distintos = u16::from_le_bytes([cabecalho[0], cabecalho[1]]) as usize;
    if distintos > 256 {
        return Err("arquivo inválido".to_string());
    }

    for _ in 0..distintos {
        let byte = ler(dados, &mut pos, 1)?[0];
        frequencias[byte as usize] = ler_u64(dados, &mut pos)? as usize;
    }

    let num_bits = ler_u64(dados, &mut pos)? as usize;
    let bytes = dados[pos..].to_vec();
    if bytes.len() != num_bits.div_ceil(8) {
        return Err("tamanho dos dados não confere".to_string());
    }

    Ok(Comprimido {
        frequencias,
        bytes,
        num_bits,
    })
}

/// Comprime um arquivo e grava o resultado em outro.
pub fn comprimir_arquivo(entrada: &str, saida: &str) -> Result<(), String> {
    let dados = fs::read(entrada).map_err(|e| format!("erro ao ler {entrada}: {e}"))?;
    let bruto = serializar(&comprimir(&dados));
    fs::write(saida, bruto).map_err(|e| format!("erro ao gravar {saida}: {e}"))
}

/// Descomprime um arquivo criado por `comprimir_arquivo`.
pub fn descomprimir_arquivo(entrada: &str, saida: &str) -> Result<(), String> {
    let bruto = fs::read(entrada).map_err(|e| format!("erro ao ler {entrada}: {e}"))?;
    let dados = descomprimir(&desserializar(&bruto)?)?;
    fs::write(saida, dados).map_err(|e| format!("erro ao gravar {saida}: {e}"))
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod testes {
    use super::*;

    fn ida_e_volta(dados: &[u8]) {
        let c = comprimir(dados);
        assert_eq!(descomprimir(&c).unwrap(), dados);
    }

    #[test]
    fn texto_simples() {
        ida_e_volta(b"abracadabra alakazam");
    }

    #[test]
    fn entrada_vazia() {
        ida_e_volta(b"");
    }

    #[test]
    fn um_unico_byte_repetido() {
        ida_e_volta(b"aaaaaaaaaaaa");
    }

    #[test]
    fn um_unico_caractere() {
        ida_e_volta(b"x");
    }

    #[test]
    fn dois_simbolos() {
        ida_e_volta(b"abababbbba");
    }

    #[test]
    fn todos_os_valores_de_byte() {
        let dados: Vec<u8> = (0..=255).collect();
        ida_e_volta(&dados);
    }

    #[test]
    fn texto_com_acentos() {
        ida_e_volta("compressão de dados é útil".as_bytes());
    }

    #[test]
    fn comprime_de_verdade_quando_ha_repeticao() {
        let dados = vec![b'a'; 1000]
            .into_iter()
            .chain(vec![b'b'; 10])
            .collect::<Vec<u8>>();
        let c = comprimir(&dados);
        assert!(c.num_bits < dados.len() * 8);
    }

    #[test]
    fn codigos_sao_livres_de_prefixo() {
        let codigos = codigos_legiveis(b"abracadabra alakazam");
        for (i, (_, a)) in codigos.iter().enumerate() {
            for (j, (_, b)) in codigos.iter().enumerate() {
                if i != j {
                    assert!(!b.starts_with(a.as_str()), "{a} é prefixo de {b}");
                }
            }
        }
    }

    #[test]
    fn serializar_e_desserializar() {
        let c = comprimir(b"huffman funciona");
        let bruto = serializar(&c);
        let c2 = desserializar(&bruto).unwrap();
        assert_eq!(descomprimir(&c2).unwrap(), b"huffman funciona");
    }

    #[test]
    fn arquivo_truncado_da_erro() {
        let bruto = serializar(&comprimir(b"huffman funciona"));
        assert!(desserializar(&bruto[..5]).is_err());
    }

    #[test]
    fn arquivo_ida_e_volta() {
        let pasta = std::env::temp_dir();
        let original = pasta.join(format!("huffman_{}_orig.txt", std::process::id()));
        let comp = pasta.join(format!("huffman_{}.huf", std::process::id()));
        let volta = pasta.join(format!("huffman_{}_volta.txt", std::process::id()));

        fs::write(
            &original,
            "arquivo de teste do Huffman, com repetição repetição",
        )
        .unwrap();
        comprimir_arquivo(original.to_str().unwrap(), comp.to_str().unwrap()).unwrap();
        descomprimir_arquivo(comp.to_str().unwrap(), volta.to_str().unwrap()).unwrap();

        assert_eq!(fs::read(&original).unwrap(), fs::read(&volta).unwrap());
        let _ = fs::remove_file(original);
        let _ = fs::remove_file(comp);
        let _ = fs::remove_file(volta);
    }

    #[test]
    fn pior_caso_arvore_desbalanceada_fibonacci() {
        // Frequências de Fibonacci geram a árvore mais profunda possível.
        let mut dados = Vec::new();
        let (mut a, mut b) = (1usize, 1usize);
        for simbolo in 0..20u8 {
            dados.extend(std::iter::repeat_n(simbolo, a));
            let proximo = a + b;
            a = b;
            b = proximo;
        }
        ida_e_volta(&dados);
    }

    #[test]
    fn pior_caso_entrada_grande() {
        let dados: Vec<u8> = (0..200_000u32).map(|i| (i * 31 % 251) as u8).collect();
        ida_e_volta(&dados);
    }

    #[test]
    fn melhor_caso_um_simbolo_comprime_para_1_bit_por_byte() {
        let c = comprimir(&[7u8; 1000]);
        assert_eq!(c.num_bits, 1000);
        assert_eq!(c.bytes.len(), 125);
    }

    #[test]
    fn dados_corrompidos_dao_erro_sem_panico() {
        let mut c = comprimir(b"huffman funciona bem");
        c.num_bits += 100;
        assert!(descomprimir(&c).is_err());
    }
}
