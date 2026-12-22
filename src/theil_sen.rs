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
    // Uma reserva quadrática desperdiçaria memória em amostras com abscissas repetidas.
    let mut slopes = Vec::with_capacity(points.len().saturating_sub(1));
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

/// Retorna (a, b) da reta y = ax + b, com b igual à mediana de y − ax.
/// A condição de existência é a mesma de [slope].
pub fn fit(points: &[(i32, i32)]) -> Option<(f64, f64)> {
    let a = slope(points)?;
    let b = median(
        points
            .iter()
            .map(|&(x, y)| f64::from(y) - a * f64::from(x))
            .collect(),
    )?;
    Some((a, b))
}

#[test]
fn resists_one_outlier() {
    let mut points = [(0, 3), (1, 5), (2, 7), (3, 9), (4, -200)];
    let fitted = fit(&points);
    println!("Pontos {points:?}, coeficientes (a, b) {fitted:?}");
    assert_eq!(fitted, Some((2., 3.)));
    points.reverse();
    assert_eq!(fit(&points), Some((2., 3.)));
    assert_eq!(fit(&points[..1]), None);
}
