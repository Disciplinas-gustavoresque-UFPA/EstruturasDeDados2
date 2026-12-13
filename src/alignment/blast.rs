use super::Scoring;
use std::collections::HashMap;
use std::fmt;

/// Erro de validação nos parâmetros do algoritmo BLAST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlastError {
    InvalidWordSize { word_size: usize },
    NegativeXDrop { x_drop: i64 },
    NonPositiveMinScore { min_score: i64 },
}

impl fmt::Display for BlastError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWordSize { word_size } => {
                write!(
                    formatter,
                    "word_size deve ser ao menos 1, mas foi {word_size}"
                )
            }
            Self::NegativeXDrop { x_drop } => {
                write!(formatter, "x_drop não pode ser negativo, mas foi {x_drop}")
            }
            Self::NonPositiveMinScore { min_score } => {
                write!(
                    formatter,
                    "min_score deve ser positivo, mas foi {min_score}"
                )
            }
        }
    }
}

impl std::error::Error for BlastError {}

/// Configuração validada para execução do algoritmo BLAST.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlastConfig {
    word_size: usize,
    x_drop: i64,
    min_score: i64,
    scoring: Scoring,
}

impl BlastConfig {
    /// Cria uma configuração validada para o BLAST.
    pub fn new(
        word_size: usize,
        x_drop: i64,
        min_score: i64,
        scoring: Scoring,
    ) -> Result<Self, BlastError> {
        if word_size == 0 {
            return Err(BlastError::InvalidWordSize { word_size });
        }
        if x_drop < 0 {
            return Err(BlastError::NegativeXDrop { x_drop });
        }
        if min_score <= 0 {
            return Err(BlastError::NonPositiveMinScore { min_score });
        }

        Ok(Self {
            word_size,
            x_drop,
            min_score,
            scoring,
        })
    }

    /// Devolve o tamanho das palavras (*k-mers*) usadas como *seeds*.
    pub fn word_size(&self) -> usize {
        self.word_size
    }

    /// Devolve a queda máxima de pontuação permitida na extensão (*X-drop*).
    pub fn x_drop(&self) -> i64 {
        self.x_drop
    }

    /// Devolve a pontuação mínima para um HSP ser retornado.
    pub fn min_score(&self) -> i64 {
        self.min_score
    }

    /// Devolve o esquema de pontuação configurado.
    pub fn scoring(&self) -> Scoring {
        self.scoring
    }
}

#[allow(dead_code)]
fn index_seeds(sequence: &[u8], word_size: usize) -> HashMap<&[u8], Vec<usize>> {
    let mut index: HashMap<&[u8], Vec<usize>> = HashMap::new();
    if word_size == 0 || sequence.len() < word_size {
        return index;
    }

    for (position, word) in sequence.windows(word_size).enumerate() {
        index.entry(word).or_default().push(position);
    }

    index
}

#[allow(dead_code)]
fn find_hits(first: &[u8], second: &[u8], word_size: usize) -> Vec<(usize, usize)> {
    if word_size == 0 || first.len() < word_size || second.len() < word_size {
        return Vec::new();
    }

    let seed_index = index_seeds(first, word_size);
    let mut hits = Vec::new();

    for (second_pos, word) in second.windows(word_size).enumerate() {
        if let Some(first_positions) = seed_index.get(word) {
            for &first_pos in first_positions {
                hits.push((first_pos, second_pos));
            }
        }
    }

    hits
}

#[cfg(test)]
mod tests {
    use super::{BlastConfig, BlastError, Scoring, find_hits, index_seeds};

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Confere a criação de uma configuração válida e o acesso aos seus campos.
    #[test]
    fn creates_valid_config() {
        let config = BlastConfig::new(3, 0, 4, SCORING).unwrap();

        assert_eq!(config.word_size(), 3);
        assert_eq!(config.x_drop(), 0);
        assert_eq!(config.min_score(), 4);
        assert_eq!(config.scoring(), SCORING);
    }

    // Confere a rejeição de word_size igual a zero.
    #[test]
    fn rejects_zero_word_size() {
        let error = BlastConfig::new(0, 2, 4, SCORING).unwrap_err();
        assert_eq!(error, BlastError::InvalidWordSize { word_size: 0 });
    }

    // Confere a rejeição de x_drop negativo.
    #[test]
    fn rejects_negative_x_drop() {
        let error = BlastConfig::new(3, -1, 4, SCORING).unwrap_err();
        assert_eq!(error, BlastError::NegativeXDrop { x_drop: -1 });
    }

    // Confere a rejeição de min_score nulo ou negativo.
    #[test]
    fn rejects_non_positive_min_score() {
        for min_score in [0, -3] {
            let error = BlastConfig::new(3, 2, min_score, SCORING).unwrap_err();
            assert_eq!(error, BlastError::NonPositiveMinScore { min_score });
        }
    }

    // Confere a indexação de k-mers repetidos preservando a ordem das posições.
    #[test]
    fn indexes_repeated_seeds_in_order() {
        let index = index_seeds(b"ABAB", 2);

        assert_eq!(index.get(&b"AB"[..]), Some(&vec![0, 2]));
        assert_eq!(index.get(&b"BA"[..]), Some(&vec![1]));
        assert_eq!(index.len(), 2);
    }

    // Confere que sequências vazias ou menores que word_size não geram hits.
    #[test]
    fn returns_no_hits_for_empty_or_short_sequences() {
        assert!(find_hits(b"", b"ACGT", 3).is_empty());
        assert!(find_hits(b"ACGT", b"", 3).is_empty());
        assert!(find_hits(b"AC", b"ACGT", 3).is_empty());
        assert!(find_hits(b"ACGT", b"AC", 3).is_empty());
    }

    // Confere que sequências sem k-mers em comum não geram hits.
    #[test]
    fn returns_no_hits_when_sequences_do_not_share_seeds() {
        assert!(find_hits(b"AAAA", b"CCCC", 2).is_empty());
    }

    // Confere a localização de hits exatos entre duas sequências.
    #[test]
    fn finds_exact_seed_hits() {
        assert_eq!(find_hits(b"TACG", b"GACGT", 3), vec![(1, 1)]);
        assert_eq!(find_hits(b"TACG", b"GACGT", 2), vec![(1, 1), (2, 2)]);
    }

    // Confere todos os pares gerados quando um k-mer ocorre várias vezes.
    #[test]
    fn finds_all_hits_for_repeated_seeds() {
        assert_eq!(
            find_hits(b"AAA", b"AAA", 2),
            vec![(0, 0), (1, 0), (0, 1), (1, 1)]
        );
    }
}
