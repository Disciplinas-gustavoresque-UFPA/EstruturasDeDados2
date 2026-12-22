use super::{Alignment, LocalAlignment, Scoring};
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

/// Pontuações obtidas nas etapas clássicas do algoritmo FASTA (`init1`, `initn` e `opt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FastaScores {
    pub init1: i64,
    pub initn: i64,
    pub opt: i64,
}

/// Executa o alinhamento local heurístico FASTA.
///
/// Localiza *k-tuples* compartilhadas, seleciona a melhor diagonal (`init1`) e refina
/// o alinhamento com Smith-Waterman restrito à banda configurada (`opt`).
/// Retorna `None` quando não há *k-tuples* em comum ou pontuação positiva.
pub fn fasta(first: &[u8], second: &[u8], config: &FastaConfig) -> Option<LocalAlignment> {
    let regions = top_diagonal_regions(first, second, config);
    let best_diagonal = regions.first()?.diagonal;
    let local = banded_smith_waterman(
        first,
        second,
        best_diagonal,
        config.band_width(),
        &config.scoring(),
    );
    (local.alignment.score > 0).then_some(local)
}

/// Calcula as pontuações `init1`, `initn` e `opt` do pipeline FASTA.
pub fn fasta_scores(first: &[u8], second: &[u8], config: &FastaConfig) -> FastaScores {
    let regions = top_diagonal_regions(first, second, config);
    let Some(best) = regions.first() else {
        return FastaScores {
            init1: 0,
            initn: 0,
            opt: 0,
        };
    };

    let scoring = config.scoring();
    let init1 = best.score;
    let initn = chain_diagonal_regions(&regions, &scoring);
    let opt = banded_smith_waterman(first, second, best.diagonal, config.band_width(), &scoring)
        .alignment
        .score;

    FastaScores { init1, initn, opt }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DiagonalRegion {
    diagonal: isize,
    score: i64,
    first_range: Range<usize>,
    second_range: Range<usize>,
}

fn substitution_score(first: u8, second: u8, scoring: &Scoring) -> i64 {
    i64::from(if first == second {
        scoring.match_score
    } else {
        scoring.mismatch_score
    })
}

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

fn top_diagonal_regions(first: &[u8], second: &[u8], config: &FastaConfig) -> Vec<DiagonalRegion> {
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

fn banded_smith_waterman(
    first: &[u8],
    second: &[u8],
    center_diagonal: isize,
    band_width: usize,
    scoring: &Scoring,
) -> LocalAlignment {
    let band = band_width as isize;
    let width = 2 * band_width + 1;
    let gap = i64::from(scoring.gap_score);
    let mut matrix = vec![vec![0_i64; width]; first.len() + 1];
    let mut best_score = 0;
    let mut best_position = (0, 0);

    for row in 1..=first.len() {
        let min_col = (row as isize - center_diagonal - band).max(1);
        let max_col = (row as isize - center_diagonal + band).min(second.len() as isize);
        if min_col > max_col {
            continue;
        }

        for col in (min_col as usize)..=(max_col as usize) {
            let band_idx = (col as isize - (row as isize - center_diagonal) + band) as usize;
            let diagonal = matrix[row - 1][band_idx]
                + substitution_score(first[row - 1], second[col - 1], scoring);
            let mut score = diagonal.max(0);
            if band_idx + 1 < width {
                score = score.max(matrix[row - 1][band_idx + 1] + gap);
            }
            if band_idx > 0 {
                score = score.max(matrix[row][band_idx - 1] + gap);
            }

            matrix[row][band_idx] = score;
            if score > best_score {
                best_score = score;
                best_position = (row, col);
            }
        }
    }

    let (mut row, mut col) = best_position;
    let mut aligned_first = Vec::new();
    let mut aligned_second = Vec::new();

    while row > 0 && col > 0 {
        let band_idx = (col as isize - (row as isize - center_diagonal) + band) as usize;
        let current = matrix[row][band_idx];
        if current == 0 {
            break;
        }

        let diagonal = matrix[row - 1][band_idx]
            + substitution_score(first[row - 1], second[col - 1], scoring);
        if current == diagonal {
            row -= 1;
            col -= 1;
            aligned_first.push(Some(first[row]));
            aligned_second.push(Some(second[col]));
        } else if band_idx + 1 < width && current == matrix[row - 1][band_idx + 1] + gap {
            row -= 1;
            aligned_first.push(Some(first[row]));
            aligned_second.push(None);
        } else {
            col -= 1;
            aligned_first.push(None);
            aligned_second.push(Some(second[col]));
        }
    }

    aligned_first.reverse();
    aligned_second.reverse();

    LocalAlignment {
        alignment: Alignment {
            score: best_score,
            first: aligned_first,
            second: aligned_second,
        },
        first_range: row..best_position.0,
        second_range: col..best_position.1,
    }
}

#[cfg(test)]
mod tests {
    use super::super::smith_waterman;
    use super::{FastaConfig, FastaError, FastaScores, Scoring, fasta, fasta_scores};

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

    // Confere o melhor caso: sem k-tuples em comum, entradas vazias ou menores que ktup.
    #[test]
    fn handles_best_case_without_shared_ktuples() {
        let config = FastaConfig::new(3, 10, 2, SCORING).unwrap();

        for (first, second) in [
            (&b"AAAAAAAA"[..], &b"CCCCCCCC"[..]),
            (&b""[..], &b"ACGTACGT"[..]),
            (&b"AC"[..], &b"ACGTACGT"[..]),
        ] {
            assert_eq!(fasta(first, second, &config), None);
            assert_eq!(
                fasta_scores(first, second, &config),
                FastaScores {
                    init1: 0,
                    initn: 0,
                    opt: 0,
                }
            );
        }
    }

    // Confere init1, encadeamento initn e o efeito da largura da banda em opt.
    #[test]
    fn chains_diagonal_regions_and_refines_with_band() {
        let first = b"ACGTZTGCA";
        let second = b"ACGTTGCA";

        let ungapped = FastaConfig::new(3, 10, 0, SCORING).unwrap();
        assert_eq!(
            fasta_scores(first, second, &ungapped),
            FastaScores {
                init1: 8,
                initn: 14,
                opt: 8,
            }
        );

        let banded = FastaConfig::new(3, 10, 1, SCORING).unwrap();
        assert_eq!(
            fasta_scores(first, second, &banded),
            FastaScores {
                init1: 8,
                initn: 14,
                opt: 14,
            }
        );
        let local = fasta(first, second, &banded).unwrap();
        assert_eq!(local.alignment.score, 14);
        assert_eq!(local.first_range, 0..9);
        assert_eq!(local.second_range, 0..8);
    }

    // Confere o pior caso com sequências repetitivas gerando hits em várias diagonais.
    #[test]
    fn handles_worst_case_repetitive_sequences() {
        let config = FastaConfig::new(2, 10, 2, SCORING).unwrap();
        let local = fasta(b"AAAAAA", b"AAAAAA", &config).unwrap();

        assert_eq!(
            fasta_scores(b"AAAAAA", b"AAAAAA", &config),
            FastaScores {
                init1: 12,
                initn: 12,
                opt: 12,
            }
        );
        assert_eq!(local.alignment.score, 12);
        assert_eq!(local.first_range, 0..6);
        assert_eq!(local.second_range, 0..6);
    }

    // Confere consistência com Smith-Waterman quando o alinhamento ótimo cabe na banda.
    #[test]
    fn matches_smith_waterman_within_band() {
        let config = FastaConfig::new(2, 10, 2, SCORING).unwrap();

        for (first, second) in [
            (&b"TTACGCC"[..], &b"GACGT"[..]),
            (&b"ACGTZTGCA"[..], &b"ACGTTGCA"[..]),
            (&b"AACGG"[..], &b"AAGG"[..]),
        ] {
            assert_eq!(
                fasta(first, second, &config).unwrap(),
                smith_waterman(first, second, &SCORING)
            );
        }
    }
}
