use super::Scoring;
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

#[cfg(test)]
mod tests {
    use super::{BlastConfig, BlastError, Scoring};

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
}
