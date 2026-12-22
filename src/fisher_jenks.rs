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

#[test]
fn matches_exhaustive_partitions() -> Result<(), &'static str> {
    fn cost(mut data: &[i32], limits: &[i32]) -> f64 {
        let mut total = 0.;
        for &limit in limits {
            let (group, rest) = data.split_at(data.partition_point(|&v| v <= limit));
            assert_eq!(group.last(), Some(&limit));
            let mean = group.iter().sum::<i32>() as f64 / group.len() as f64;
            total += group
                .iter()
                .map(|&v| (f64::from(v) - mean).powi(2))
                .sum::<f64>();
            data = rest;
        }
        assert!(data.is_empty());
        total
    }
    for data in [&[-8, -2, -1, 0, 6, 7][..], &[1, 1, 1, 3, 5, 5, 8, 9]] {
        let mut distinct = data.to_vec();
        distinct.dedup();
        let last = distinct
            .pop()
            .ok_or("A amostra de referência deve ter pelo menos um valor")?;
        for mask in 0..1usize << distinct.len() {
            let mut limits: Vec<_> = distinct
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, v)| *v)
                .collect();
            limits.push(last);
            let actual = breaks(data, limits.len())
                .ok_or("A partição enumerada prova que o número de classes é viável")?;
            assert!(cost(data, &actual) <= cost(data, &limits) + 1e-10);
        }
    }
    Ok(())
}
