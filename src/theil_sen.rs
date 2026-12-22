//! Regressão robusta para pequenas amostras de pontos inteiros.

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable_by(f64::total_cmp);
    Some((values[(values.len() - 1) / 2] + values[values.len() / 2]) / 2.)
}

/// Mediana das inclinações de pares com abscissas distintas.
/// Retorna None quando todos os pontos estão na mesma vertical ou faltam dados.
/// Para n pontos, usa O(n²) de memória e O(n² log n) de tempo no pior caso.
pub fn slope(points: &[(i32, i32)]) -> Option<f64> {
    let mut slopes = Vec::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        for &(u, v) in &points[..i] {
            if x != u {
                slopes.push((f64::from(y) - f64::from(v)) / (f64::from(x) - f64::from(u)));
            }
        }
    }
    median(slopes)
}

#[test]
fn vertical_pairs() {
    assert_eq!(slope(&[]), None);
    assert_eq!(slope(&[(1, 2), (1, 5)]), None);
    assert_eq!(slope(&[(1, 2), (1, 5), (2, 5)]), Some(1.5));
}
#[test]
fn full_range() {
    assert_eq!(
        slope(&[(i32::MIN, i32::MAX), (i32::MAX, i32::MIN)]),
        Some(-1.)
    );
}
