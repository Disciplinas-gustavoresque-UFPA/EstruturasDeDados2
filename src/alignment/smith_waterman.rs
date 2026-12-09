use super::{Alignment, Scoring};
use std::ops::Range;

/// Alinhamento local e intervalos de bytes nas duas sequências originais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalAlignment {
    /// Pontuação e colunas alinhadas. none representa uma lacuna.
    pub alignment: Alignment,
    pub first_range: Range<usize>,
    pub second_range: Range<usize>,
}

pub fn smith_waterman_score(first: &[u8], second: &[u8], scoring: &Scoring) -> i64 {
    // A pontuação é simétrica, então a menor sequência pode ficar nas colunas.
    let (rows, columns) = if first.len() >= second.len() {
        (first, second)
    } else {
        (second, first)
    };
    let gap = i64::from(scoring.gap_score);
    let mut previous = vec![0; columns.len() + 1];
    let mut current = vec![0; columns.len() + 1];
    let mut best_score = 0;

    // A coluna zero permanece zerada nas duas linhas.
    for &row_symbol in rows {
        for (index, &column_symbol) in columns.iter().enumerate() {
            let column = index + 1;
            let diagonal =
                previous[column - 1] + substitution_score(row_symbol, column_symbol, scoring);
            let above = previous[column] + gap;
            let left = current[column - 1] + gap;
            let score = diagonal.max(above).max(left).max(0);
            current[column] = score;
            best_score = best_score.max(score);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    best_score
}

pub fn smith_waterman(first: &[u8], second: &[u8], scoring: &Scoring) -> LocalAlignment {
    let (matrix, (end_row, end_column)) = score_matrix(first, second, scoring);
    let gap = i64::from(scoring.gap_score);
    let score = matrix[end_row][end_column];
    let (mut row, mut column) = (end_row, end_column);
    let mut aligned_first = Vec::new();
    let mut aligned_second = Vec::new();

    while matrix[row][column] > 0 {
        // As bordas são zero, então os dois índices são positivos neste ponto.
        let current = matrix[row][column];
        let diagonal = matrix[row - 1][column - 1]
            + substitution_score(first[row - 1], second[column - 1], scoring);

        if current == diagonal {
            row -= 1;
            column -= 1;
            aligned_first.push(Some(first[row]));
            aligned_second.push(Some(second[column]));
        } else if current == matrix[row - 1][column] + gap {
            row -= 1;
            aligned_first.push(Some(first[row]));
            aligned_second.push(None);
        } else {
            column -= 1;
            aligned_first.push(None);
            aligned_second.push(Some(second[column]));
        }
    }

    aligned_first.reverse();
    aligned_second.reverse();
    LocalAlignment {
        alignment: Alignment {
            score,
            first: aligned_first,
            second: aligned_second,
        },
        first_range: row..end_row,
        second_range: column..end_column,
    }
}

fn score_matrix(first: &[u8], second: &[u8], scoring: &Scoring) -> (Vec<Vec<i64>>, (usize, usize)) {
    let gap = i64::from(scoring.gap_score);
    let mut matrix = vec![vec![0; second.len() + 1]; first.len() + 1];
    let mut best_score = 0;
    let mut best_position = (0, 0);

    for (first_index, &first_symbol) in first.iter().enumerate() {
        let row = first_index + 1;
        for (second_index, &second_symbol) in second.iter().enumerate() {
            let column = second_index + 1;
            let diagonal = matrix[row - 1][column - 1]
                + substitution_score(first_symbol, second_symbol, scoring);
            let above = matrix[row - 1][column] + gap;
            let left = matrix[row][column - 1] + gap;
            let score = diagonal.max(above).max(left).max(0);
            matrix[row][column] = score;

            // Conserva a primeira célula de maior pontuação em caso de empate.
            if score > best_score {
                best_score = score;
                best_position = (row, column);
            }
        }
    }

    (matrix, best_position)
}

fn substitution_score(first: u8, second: u8, scoring: &Scoring) -> i64 {
    i64::from(if first == second {
        scoring.match_score
    } else {
        scoring.mismatch_score
    })
}

#[cfg(test)]
mod tests {
    use super::{Scoring, score_matrix, smith_waterman, smith_waterman_score};

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Confere que o trecho ótimo pode terminar antes da última coluna.
    #[test]
    fn scores_the_best_local_region() {
        let first = b"TACG";
        let second = b"GACGT";
        let (matrix, best_position) = score_matrix(first, second, &SCORING);

        assert_eq!(smith_waterman_score(first, second, &SCORING), 6);
        assert_eq!(best_position, (4, 4));
        assert!(matrix[first.len()][second.len()] < 6);
    }

    // Confere a penalidade de uma lacuna interna em qualquer uma das entradas.
    #[test]
    fn scores_a_gap_inside_the_local_region() {
        assert_eq!(smith_waterman_score(b"AACGG", b"AAGG", &SCORING), 6);
        assert_eq!(smith_waterman_score(b"AAGG", b"AACGG", &SCORING), 6);
    }

    // Confere o zero para divergências e para entradas vazias.
    #[test]
    fn returns_zero_when_no_alignment_scores_positively() {
        assert_eq!(smith_waterman_score(b"AAA", b"CCC", &SCORING), 0);
        assert_eq!(smith_waterman_score(b"", b"ACG", &SCORING), 0);
        assert_eq!(smith_waterman_score(b"ACG", b"", &SCORING), 0);
        assert_eq!(smith_waterman_score(b"", b"", &SCORING), 0);
    }

    // Compara a pontuação de duas linhas com a da matriz completa em ambas as ordens.
    #[test]
    fn score_matches_full_matrix() {
        let sequences: [&[u8]; 7] = [b"", b"A", b"CCC", b"TACG", b"GACGT", b"AACGG", b"AAGG"];
        let scores = [
            SCORING,
            Scoring {
                gap_score: 0,
                ..SCORING
            },
            Scoring {
                gap_score: 1,
                ..SCORING
            },
        ];

        for scoring in &scores {
            for first in sequences {
                for second in sequences {
                    assert_eq!(
                        smith_waterman_score(first, second, scoring),
                        smith_waterman(first, second, scoring).alignment.score,
                        "pontuação diferente para {first:?} e {second:?} com {scoring:?}"
                    );
                }
            }
        }
    }

    // Confere que o empate preserva a primeira posição de pontuação máxima.
    #[test]
    fn keeps_the_first_position_when_maxima_tie() {
        let (_, best_position) = score_matrix(b"AA", b"A", &SCORING);
        assert_eq!(best_position, (1, 1));
    }

    // Confere os trechos e suas posições quando começam em índices diferentes.
    #[test]
    fn reconstructs_local_regions_at_different_offsets() {
        let first = b"TTACGCC";
        let second = b"GACGT";
        let local = smith_waterman(first, second, &SCORING);
        let expected = [Some(b'A'), Some(b'C'), Some(b'G')];

        assert_eq!(
            local.alignment.score,
            smith_waterman_score(first, second, &SCORING)
        );
        assert_eq!(local.alignment.score, 6);
        assert_eq!(local.alignment.first, expected);
        assert_eq!(local.alignment.second, expected);
        assert_eq!(local.first_range, 2..5);
        assert_eq!(local.second_range, 1..4);
    }

    // Confere a representação da lacuna em qualquer uma das sequências.
    #[test]
    fn reconstructs_a_gap_in_either_local_region() {
        let full = [Some(b'A'), Some(b'A'), Some(b'C'), Some(b'G'), Some(b'G')];
        let with_gap = [Some(b'A'), Some(b'A'), None, Some(b'G'), Some(b'G')];

        let local = smith_waterman(b"AACGG", b"AAGG", &SCORING);
        assert_eq!(local.alignment.score, 6);
        assert_eq!(local.alignment.first, full);
        assert_eq!(local.alignment.second, with_gap);
        assert_eq!(local.first_range, 0..5);
        assert_eq!(local.second_range, 0..4);

        let local = smith_waterman(b"AAGG", b"AACGG", &SCORING);
        assert_eq!(local.alignment.score, 6);
        assert_eq!(local.alignment.first, with_gap);
        assert_eq!(local.alignment.second, full);
        assert_eq!(local.first_range, 0..4);
        assert_eq!(local.second_range, 0..5);
    }

    // Confere os trechos e intervalos vazios quando a pontuação é zero.
    #[test]
    fn reconstructs_an_empty_alignment_when_the_score_is_zero() {
        let cases: [(&[u8], &[u8]); 4] =
            [(b"AAA", b"CCC"), (b"", b"ACG"), (b"ACG", b""), (b"", b"")];
        for (first, second) in cases {
            let local = smith_waterman(first, second, &SCORING);
            assert_eq!(local.alignment.score, 0);
            assert!(local.alignment.first.is_empty());
            assert!(local.alignment.second.is_empty());
            assert_eq!(local.first_range, 0..0);
            assert_eq!(local.second_range, 0..0);
        }
    }

    // Confere que o primeiro trecho é escolhido quando dois têm a mesma pontuação.
    #[test]
    fn reconstructs_from_the_first_position_when_maxima_tie() {
        let local = smith_waterman(b"AA", b"A", &SCORING);
        assert_eq!(local.alignment.score, 2);
        assert_eq!(local.alignment.first, [Some(b'A')]);
        assert_eq!(local.alignment.second, [Some(b'A')]);
        assert_eq!(local.first_range, 0..1);
        assert_eq!(local.second_range, 0..1);
    }

    // Confere a prioridade da diagonal quando dois movimentos empatam.
    #[test]
    fn prefers_the_diagonal_when_traceback_moves_tie() {
        let scoring = Scoring {
            gap_score: 0,
            ..SCORING
        };
        let local = smith_waterman(b"AAB", b"AB", &scoring);
        assert_eq!(local.alignment.score, 4);
        assert_eq!(local.alignment.first, [Some(b'A'), Some(b'B')]);
        assert_eq!(local.alignment.second, [Some(b'A'), Some(b'B')]);
        assert_eq!(local.first_range, 1..3);
        assert_eq!(local.second_range, 0..2);
    }
}
