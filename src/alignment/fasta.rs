use super::Scoring;
use std::fmt;

/// Erro de validação nos parâmetros do algoritmo FASTA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FastaError {
    InvalidKtup { ktup: usize },
    InvalidTopDiagonals { top_diagonals: usize },
}

impl fmt::Display for FastaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKtup { ktup } => {
                write!(formatter, "ktup deve ser ao menos 1, mas foi {ktup}")
            }
            Self::InvalidTopDiagonals { top_diagonals } => write!(
                formatter,
                "top_diagonals deve ser ao menos 1, mas foi {top_diagonals}"
            ),
        }
    }
}

impl std::error::Error for FastaError {}

/// Configuração validada para execução do algoritmo FASTA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FastaConfig {
    ktup: usize,
    top_diagonals: usize,
    band_width: usize,
    scoring: Scoring,
}

impl FastaConfig {
    /// Cria uma configuração validada para o FASTA.
    pub fn new(
        ktup: usize,
        top_diagonals: usize,
        band_width: usize,
        scoring: Scoring,
    ) -> Result<Self, FastaError> {
        if ktup == 0 {
            return Err(FastaError::InvalidKtup { ktup });
        }
        if top_diagonals == 0 {
            return Err(FastaError::InvalidTopDiagonals { top_diagonals });
        }

        Ok(Self {
            ktup,
            top_diagonals,
            band_width,
            scoring,
        })
    }

    /// Devolve o tamanho das *k-tuples* usadas na indexação inicial.
    pub fn ktup(&self) -> usize {
        self.ktup
    }

    /// Devolve o número máximo de diagonais mantidas após a avaliação inicial.
    pub fn top_diagonals(&self) -> usize {
        self.top_diagonals
    }

    /// Devolve a meia-largura da banda usada no Smith-Waterman em banda.
    pub fn band_width(&self) -> usize {
        self.band_width
    }

    /// Devolve o esquema de pontuação configurado.
    pub fn scoring(&self) -> Scoring {
        self.scoring
    }
}

#[cfg(test)]
mod tests {
    use super::{FastaConfig, FastaError, Scoring};

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Confere a criação de configuração válida e a rejeição de parâmetros inválidos.
    #[test]
    fn validates_config_parameters() {
        let config = FastaConfig::new(2, 10, 4, SCORING).unwrap();
        assert_eq!(config.ktup(), 2);
        assert_eq!(config.top_diagonals(), 10);
        assert_eq!(config.band_width(), 4);
        assert_eq!(config.scoring(), SCORING);

        assert_eq!(
            FastaConfig::new(0, 10, 4, SCORING).unwrap_err(),
            FastaError::InvalidKtup { ktup: 0 }
        );
        assert_eq!(
            FastaConfig::new(2, 0, 4, SCORING).unwrap_err(),
            FastaError::InvalidTopDiagonals { top_diagonals: 0 }
        );
    }
}
