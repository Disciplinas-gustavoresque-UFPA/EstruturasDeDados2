//! Regressão isotônica com pesos uniformes.

/// Minimiza a soma dos quadrados dos resíduos sob ordem não decrescente.
/// Cada bloco entra e sai da pilha no máximo uma vez. Tempo e espaço O(n).
pub fn fit(values: &[i32]) -> Vec<f64> {
    let mut blocks: Vec<(i128, usize)> = Vec::new();
    for &value in values {
        let (mut sum, mut count) = (i128::from(value), 1usize);
        // Uma inversão entre médias obriga os dois blocos a compartilhar o ajuste.
        while let Some(&(s, n)) = blocks.last() {
            if s as f64 / n as f64 <= sum as f64 / count as f64 {
                break;
            }
            blocks.pop();
            sum += s;
            count += n;
        }
        blocks.push((sum, count));
    }
    blocks
        .into_iter()
        .flat_map(|(s, n)| std::iter::repeat_n(s as f64 / n as f64, n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_order() {
        assert!(fit(&[]).is_empty());
        assert_eq!(fit(&[-1, 2, 2]), [-1., 2., 2.]);
    }
    #[test]
    fn pools_violations() {
        assert_eq!(fit(&[4, 3, 2, 1]), [2.5; 4]);
        assert_eq!(fit(&[0, 5, 4, 0, 7]), [0., 3., 3., 3., 7.]);
    }
}
