use super::Scoring;

pub fn needleman_wunsch_score(first: &[u8], second: &[u8], scoring: Scoring) -> i64 {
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
            let substitution = if first_symbol == second_symbol {
                scoring.match_score
            } else {
                scoring.mismatch_score
            };
            let diagonal = matrix[row - 1][column - 1] + i64::from(substitution);
            let above = matrix[row - 1][column] + gap;
            let left = matrix[row][column - 1] + gap;
            matrix[row][column] = diagonal.max(above).max(left);
        }
    }

    matrix[first.len()][second.len()]
}

#[cfg(test)]
mod tests {
    use super::{Scoring, needleman_wunsch_score};

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Testa a soma das três correspondências.
    #[test]
    fn scores_identical_sequences() {
        assert_eq!(needleman_wunsch_score(b"ACG", b"ACG", SCORING), 6);
    }

    // Testa a penalidade de gap em qualquer uma das entradas.
    #[test]
    fn scores_a_gap_in_either_sequence() {
        assert_eq!(needleman_wunsch_score(b"ACG", b"AG", SCORING), 2);
        assert_eq!(needleman_wunsch_score(b"AG", b"ACG", SCORING), 2);
    }

    // Testa o comportamento diante de três divergências produzem uma pontuação negativa.
    #[test]
    fn allows_negative_global_scores() {
        assert_eq!(needleman_wunsch_score(b"AAA", b"CCC", SCORING), -3);
    }

    // Testa o resultado com uma ou ambas as entradas vazias.
    #[test]
    fn scores_empty_sequences() {
        assert_eq!(needleman_wunsch_score(b"", b"", SCORING), 0);
        assert_eq!(needleman_wunsch_score(b"ACG", b"", SCORING), -6);
        assert_eq!(needleman_wunsch_score(b"", b"ACG", SCORING), -6);
    }

    // Testa o comportamento da soma acima do limite de i32.
    #[test]
    fn accumulates_scores_above_the_i32_range() {
        let scoring = Scoring {
            match_score: i32::MAX,
            ..SCORING
        };
        assert_eq!(
            needleman_wunsch_score(b"AC", b"AC", scoring),
            2 * i64::from(i32::MAX)
        );
    }
}
