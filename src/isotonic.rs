//! Regressão isotônica com pesos uniformes.

/// Minimiza a soma dos quadrados dos resíduos sob ordem não decrescente.
/// Cada bloco entra e sai da pilha no máximo uma vez. Tempo e espaço O(n).
pub fn fit(values: &[i32]) -> Vec<f64> {
    let mut blocks: Vec<(i128, usize)> = Vec::with_capacity(values.len());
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
    let mut fitted = Vec::with_capacity(values.len());
    for (sum, count) in blocks {
        fitted.extend(std::iter::repeat_n(sum as f64 / count as f64, count));
    }
    fitted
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

#[test]
fn matches_min_max_formula() {
    // Fórmula independente: máximo dos mínimos das médias de intervalos contendo i.
    for code in 0..243 {
        let x: Vec<i32> = (0..5).map(|j| code / 3_i32.pow(j) % 3 - 1).collect();
        for (i, y) in fit(&x).into_iter().enumerate() {
            let expected = (0..=i)
                .map(|l| {
                    (i..x.len())
                        .map(|r| x[l..=r].iter().sum::<i32>() as f64 / (r - l + 1) as f64)
                        .fold(f64::INFINITY, f64::min)
                })
                .fold(f64::NEG_INFINITY, f64::max);
            assert_eq!(y, expected, "{x:?}");
        }
    }
}
