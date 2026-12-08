/// Pontuação e colunas de um alinhamento global.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alignment {
    pub score: i64,
    pub first: Vec<Option<u8>>,
    pub second: Vec<Option<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scoring {
    pub match_score: i32,
    pub mismatch_score: i32,
    pub gap_score: i32,
}

pub fn needleman_wunsch_score(first: &[u8], second: &[u8], scoring: &Scoring) -> i64 {
    // A pontuação é simétrica, então a menor sequência pode ficar nas colunas.
    let (rows, columns) = if first.len() >= second.len() {
        (first, second)
    } else {
        (second, first)
    };
    let gap = i64::from(scoring.gap_score);
    let mut previous = vec![0; columns.len() + 1];
    let mut current = vec![0; columns.len() + 1];

    for column in 1..=columns.len() {
        previous[column] = previous[column - 1] + gap;
    }

    for &row_symbol in rows {
        current[0] = previous[0] + gap;
        for (index, &column_symbol) in columns.iter().enumerate() {
            let column = index + 1;
            let diagonal =
                previous[column - 1] + substitution_score(row_symbol, column_symbol, scoring);
            let above = previous[column] + gap;
            let left = current[column - 1] + gap;
            current[column] = diagonal.max(above).max(left);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[columns.len()]
}

pub fn needleman_wunsch(first: &[u8], second: &[u8], scoring: &Scoring) -> Alignment {
    let matrix = score_matrix(first, second, scoring);
    let gap = i64::from(scoring.gap_score);
    let (mut row, mut column) = (first.len(), second.len());
    let score = matrix[row][column];
    let mut aligned_first = Vec::with_capacity(row.max(column));
    let mut aligned_second = Vec::with_capacity(row.max(column));

    while row > 0 || column > 0 {
        let current = matrix[row][column];
        if row > 0
            && column > 0
            && current
                == matrix[row - 1][column - 1]
                    + substitution_score(first[row - 1], second[column - 1], scoring)
        {
            row -= 1;
            column -= 1;
            aligned_first.push(Some(first[row]));
            aligned_second.push(Some(second[column]));
        } else if row > 0 && current == matrix[row - 1][column] + gap {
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
    Alignment {
        score,
        first: aligned_first,
        second: aligned_second,
    }
}

fn score_matrix(first: &[u8], second: &[u8], scoring: &Scoring) -> Vec<Vec<i64>> {
    let gap = i64::from(scoring.gap_score);
    let mut matrix = vec![vec![0; second.len() + 1]; first.len() + 1];

    // cada borda alinha um prefixo da outra sequência apenas com lacunas.
    for column in 1..=second.len() {
        matrix[0][column] = matrix[0][column - 1] + gap;
    }
    for row in 1..=first.len() {
        matrix[row][0] = matrix[row - 1][0] + gap;
    }

    for (first_index, &first_symbol) in first.iter().enumerate() {
        let row = first_index + 1;
        for (second_index, &second_symbol) in second.iter().enumerate() {
            let column = second_index + 1;
            let diagonal = matrix[row - 1][column - 1]
                + substitution_score(first_symbol, second_symbol, scoring);
            let above = matrix[row - 1][column] + gap;
            let left = matrix[row][column - 1] + gap;
            matrix[row][column] = diagonal.max(above).max(left);
        }
    }

    matrix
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
    use super::{Scoring, needleman_wunsch, needleman_wunsch_score};

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Testa a soma das três correspondências.
    #[test]
    fn scores_identical_sequences() {
        assert_eq!(needleman_wunsch_score(b"ACG", b"ACG", &SCORING), 6);
    }

    // Testa a penalidade de gap em qualquer uma das entradas.
    #[test]
    fn scores_a_gap_in_either_sequence() {
        assert_eq!(needleman_wunsch_score(b"ACG", b"AG", &SCORING), 2);
        assert_eq!(needleman_wunsch_score(b"AG", b"ACG", &SCORING), 2);
    }

    // Testa o comportamento diante de três divergências produzem uma pontuação negativa.
    #[test]
    fn allows_negative_global_scores() {
        assert_eq!(needleman_wunsch_score(b"AAA", b"CCC", &SCORING), -3);
    }

    // Testa o resultado com uma ou ambas as entradas vazias.
    #[test]
    fn scores_empty_sequences() {
        assert_eq!(needleman_wunsch_score(b"", b"", &SCORING), 0);
        assert_eq!(needleman_wunsch_score(b"ACG", b"", &SCORING), -6);
        assert_eq!(needleman_wunsch_score(b"", b"ACG", &SCORING), -6);
    }

    // Testa o comportamento da soma acima do limite de i32.
    #[test]
    fn accumulates_scores_above_the_i32_range() {
        let scoring = Scoring {
            match_score: i32::MAX,
            ..SCORING
        };
        assert_eq!(
            needleman_wunsch_score(b"AC", b"AC", &scoring),
            2 * i64::from(i32::MAX)
        );
    }

    // Compara a pontuação de duas linhas com a da matriz completa em ambas as ordens.
    #[test]
    fn score_matches_full_matrix() {
        let sequences: [&[u8]; 5] = [b"", b"A", b"TG", b"ACGTG", b"TTAGCTA"];
        let scores = [
            SCORING,
            Scoring {
                mismatch_score: -5,
                ..SCORING
            },
        ];

        for scoring in &scores {
            for first in sequences {
                for second in sequences {
                    assert_eq!(
                        needleman_wunsch_score(first, second, scoring),
                        needleman_wunsch(first, second, scoring).score,
                        "pontuação diferente para {first:?} e {second:?} com {scoring:?}"
                    );
                }
            }
        }
    }

    // Confere as colunas retornadas e a lacuna em qualquer uma das entradas.
    #[test]
    fn reconstructs_a_gap_in_either_sequence() {
        let full = [Some(b'A'), Some(b'C'), Some(b'G')];
        let with_gap = [Some(b'A'), None, Some(b'G')];

        let alignment = needleman_wunsch(b"ACG", b"AG", &SCORING);
        assert_eq!(
            alignment.score,
            needleman_wunsch_score(b"ACG", b"AG", &SCORING)
        );
        assert_eq!(alignment.first, full);
        assert_eq!(alignment.second, with_gap);

        let alignment = needleman_wunsch(b"AG", b"ACG", &SCORING);
        assert_eq!(alignment.score, 2);
        assert_eq!(alignment.first, with_gap);
        assert_eq!(alignment.second, full);
    }

    // Testa a reconstrução quando uma ou as duas entradas estão vazias.
    #[test]
    fn reconstructs_empty_sequences() {
        let both_empty = needleman_wunsch(b"", b"", &SCORING);
        assert_eq!(both_empty.score, 0);
        assert!(both_empty.first.is_empty());
        assert!(both_empty.second.is_empty());

        let first_empty = needleman_wunsch(b"", b"AC", &SCORING);
        assert_eq!(first_empty.score, -4);
        assert_eq!(first_empty.first, [None, None]);
        assert_eq!(first_empty.second, [Some(b'A'), Some(b'C')]);

        let second_empty = needleman_wunsch(b"AC", b"", &SCORING);
        assert_eq!(second_empty.score, -4);
        assert_eq!(second_empty.first, [Some(b'A'), Some(b'C')]);
        assert_eq!(second_empty.second, [None, None]);
    }

    // Testa a prioridade da diagonal e, em seguida, do movimento para cima.
    #[test]
    fn breaks_traceback_ties_in_diagonal_up_left_order() {
        let diagonal = needleman_wunsch(b"AA", b"A", &SCORING);
        assert_eq!(diagonal.second, [None, Some(b'A')]);

        let scoring = Scoring {
            mismatch_score: -5,
            ..SCORING
        };
        let up = needleman_wunsch(b"A", b"C", &scoring);
        assert_eq!(up.score, -4);
        assert_eq!(up.first, [None, Some(b'A')]);
        assert_eq!(up.second, [Some(b'C'), None]);
    }
}
