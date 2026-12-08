//! Alinhamento local de sequências pelo algoritmo de Smith–Waterman.

use super::Scoring;

/// Calcula a melhor pontuação de alinhamento local entre duas sequências de bytes.
///
/// Retorna zero quando nenhum alinhamento tem pontuação positiva.
pub fn smith_waterman_score(first: &[u8], second: &[u8], scoring: &Scoring) -> i64 {
    let (matrix, (row, column)) = score_matrix(first, second, scoring);
    matrix[row][column]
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
            let substitution = if first_symbol == second_symbol {
                scoring.match_score
            } else {
                scoring.mismatch_score
            };
            let diagonal = matrix[row - 1][column - 1] + i64::from(substitution);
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

#[cfg(test)]
mod tests {
    use super::{Scoring, score_matrix, smith_waterman_score};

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

    // Confere que o empate preserva a primeira posição de pontuação máxima.
    #[test]
    fn keeps_the_first_position_when_maxima_tie() {
        let (_, best_position) = score_matrix(b"AA", b"A", &SCORING);
        assert_eq!(best_position, (1, 1));
    }
}
