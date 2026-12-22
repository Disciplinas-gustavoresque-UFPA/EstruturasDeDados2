//! Classificação unidimensional por quebras naturais.

/// Retorna os limites superiores inclusivos de k classes de variância interna
/// total mínima (soma dos quadrados dos desvios em relação às médias).
/// Não separa valores iguais. Retorna None se k for zero ou exceder
/// o número de valores distintos. Em empates escolhe o último corte mais à direita.
/// Tempo O(n log n + k n²), espaço O(kn). Custos aproximados em f64.
pub fn breaks(values: &[i32], k: usize) -> Option<Vec<i32>> {
    let n = values.len();
    if k == 0 || k > n {
        return None;
    }
    let mut x = values.to_vec();
    x.sort_unstable();
    if x.chunk_by(|a, b| a == b).count() < k {
        return None;
    }

    // previous[i] guarda o custo ótimo do prefixo de tamanho i na camada anterior.
    let mut previous = vec![f64::INFINITY; n + 1];
    previous[0] = 0.;
    let mut cuts = Vec::with_capacity(k);
    for classes in 1..=k {
        let mut cost = vec![f64::INFINITY; n + 1];
        let mut starts = vec![0; n + 1];
        for end in classes..=n {
            if end < n && x[end - 1] == x[end] {
                continue;
            }
            let (mut mean, mut error) = (0., 0.);
            for start in (classes - 1..end).rev() {
                // Recorrência de Welford para ampliar a última classe sem recalcular sua média.
                let value = f64::from(x[start]);
                let delta = value - mean;
                mean += delta / (end - start) as f64;
                error += delta * (value - mean);
                let candidate = previous[start] + error;
                if candidate < cost[end] {
                    cost[end] = candidate;
                    starts[end] = start;
                }
            }
        }
        previous = cost;
        cuts.push(starts);
    }
    let mut limits = Vec::with_capacity(k);
    let mut end = n;
    for row in cuts.iter().rev() {
        limits.push(x[end - 1]);
        end = row[end];
    }
    limits.reverse();
    Some(limits)
}

#[test]
fn invalid_classes() {
    assert_eq!(breaks(&[], 1), None);
    assert_eq!(breaks(&[1], 0), None);
    assert_eq!(breaks(&[1, 1, 2], 3), None);
}
#[test]
fn reconstructs_limits() {
    assert_eq!(breaks(&[12, 2, 10, 1, 2, 50], 3), Some(vec![2, 12, 50]));
    assert_eq!(breaks(&[i32::MAX, i32::MIN], 1), Some(vec![i32::MAX]));
    assert_eq!(breaks(&[1, 2, 3], 2), Some(vec![2, 3]));
}
