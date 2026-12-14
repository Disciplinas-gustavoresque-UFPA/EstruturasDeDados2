use super::Scoring;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::Range;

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

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
struct DiagonalRegion {
    diagonal: isize,
    score: i64,
    first_range: Range<usize>,
    second_range: Range<usize>,
}

#[allow(dead_code)]
fn substitution_score(first: u8, second: u8, scoring: &Scoring) -> i64 {
    i64::from(if first == second {
        scoring.match_score
    } else {
        scoring.mismatch_score
    })
}

#[allow(dead_code)]
fn active_diagonals(first: &[u8], second: &[u8], ktup: usize) -> HashSet<isize> {
    let mut diagonals = HashSet::new();
    if ktup == 0 || first.len() < ktup || second.len() < ktup {
        return diagonals;
    }

    let mut index: HashMap<&[u8], Vec<usize>> = HashMap::new();
    for (position, word) in first.windows(ktup).enumerate() {
        index.entry(word).or_default().push(position);
    }

    for (second_pos, word) in second.windows(ktup).enumerate() {
        if let Some(first_positions) = index.get(word) {
            for &first_pos in first_positions {
                diagonals.insert(first_pos as isize - second_pos as isize);
            }
        }
    }

    diagonals
}

#[allow(dead_code)]
fn best_region_on_diagonal(
    first: &[u8],
    second: &[u8],
    diagonal: isize,
    scoring: &Scoring,
) -> Option<DiagonalRegion> {
    let (first_start, second_start) = if diagonal >= 0 {
        (diagonal as usize, 0)
    } else {
        (0, diagonal.unsigned_abs())
    };
    let length = (first.len() - first_start).min(second.len() - second_start);

    let mut best_score = 0;
    let mut best_start = 0;
    let mut best_end = 0;
    let mut current_score = 0;
    let mut current_start = 0;

    for step in 0..length {
        let delta = substitution_score(
            first[first_start + step],
            second[second_start + step],
            scoring,
        );
        if current_score <= 0 {
            current_score = delta;
            current_start = step;
        } else {
            current_score += delta;
        }

        if current_score > best_score {
            best_score = current_score;
            best_start = current_start;
            best_end = step + 1;
        }
    }

    if best_score > 0 {
        Some(DiagonalRegion {
            diagonal,
            score: best_score,
            first_range: (first_start + best_start)..(first_start + best_end),
            second_range: (second_start + best_start)..(second_start + best_end),
        })
    } else {
        None
    }
}

#[allow(dead_code)]
fn top_diagonal_regions(
    first: &[u8],
    second: &[u8],
    config: &FastaConfig,
) -> Vec<DiagonalRegion> {
    let scoring = config.scoring();
    let mut regions: Vec<DiagonalRegion> = active_diagonals(first, second, config.ktup())
        .into_iter()
        .filter_map(|diagonal| best_region_on_diagonal(first, second, diagonal, &scoring))
        .collect();

    regions.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.first_range.start.cmp(&right.first_range.start))
            .then_with(|| left.second_range.start.cmp(&right.second_range.start))
            .then_with(|| left.diagonal.cmp(&right.diagonal))
    });
    regions.truncate(config.top_diagonals());
    regions
}

#[allow(dead_code)]
fn chain_diagonal_regions(regions: &[DiagonalRegion], scoring: &Scoring) -> i64 {
    if regions.is_empty() {
        return 0;
    }

    let mut ordered = regions.to_vec();
    ordered.sort_by(|left, right| {
        left.first_range
            .start
            .cmp(&right.first_range.start)
            .then_with(|| left.second_range.start.cmp(&right.second_range.start))
            .then_with(|| left.first_range.end.cmp(&right.first_range.end))
    });

    let gap = i64::from(scoring.gap_score);
    let mismatch = i64::from(scoring.mismatch_score);
    let mut best_chain: Vec<i64> = ordered.iter().map(|region| region.score).collect();

    for current in 0..ordered.len() {
        for previous in 0..current {
            if ordered[previous].first_range.end <= ordered[current].first_range.start
                && ordered[previous].second_range.end <= ordered[current].second_range.start
            {
                let first_gap =
                    ordered[current].first_range.start - ordered[previous].first_range.end;
                let second_gap =
                    ordered[current].second_range.start - ordered[previous].second_range.end;
                let indels = first_gap.abs_diff(second_gap) as i64;
                let substitutions = first_gap.min(second_gap) as i64;
                let candidate = best_chain[previous]
                    + indels * gap
                    + substitutions * mismatch
                    + ordered[current].score;
                if candidate > best_chain[current] {
                    best_chain[current] = candidate;
                }
            }
        }
    }

    best_chain.into_iter().max().unwrap_or(0)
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
