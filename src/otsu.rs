//! Separação de tons de cinza pela variância entre classes.

/// Retorna o menor limite superior da classe escura que maximiza a separação.
/// Sem dois níveis distintos não há divisão válida.
pub fn threshold(pixels: &[u8]) -> Option<u8> {
    let mut histogram = [0usize; 256];
    let mut total = 0u128;
    for &p in pixels {
        histogram[p as usize] += 1;
        total += u128::from(p);
    }
    let mut best = None;
    let mut score = 0.;
    let mut count = 0;
    let mut sum = 0u128;
    for (level, n) in histogram.into_iter().enumerate() {
        if n == 0 {
            continue;
        }
        count += n;
        if count == pixels.len() {
            break;
        }
        sum += level as u128 * n as u128;
        let left = count as f64;
        let right = (pixels.len() - count) as f64;
        // O fator constante 1/N² não afeta o máximo.
        let gap = (total - sum) as f64 / right - sum as f64 / left;
        let variance = left * right * gap * gap;
        if variance > score {
            best = Some(level as u8);
            score = variance;
        }
    }
    best
}

#[test]
fn requires_contrast() {
    assert_eq!(threshold(&[]), None);
    assert_eq!(threshold(&[255; 9]), None);
    assert_eq!(threshold(&[255, 0]), Some(0));
}
#[test]
fn separates_clusters() {
    assert_eq!(threshold(&[220, 10, 10, 12, 200, 210]), Some(12));
    assert_eq!(threshold(&[0, 1, 2]), Some(0));
}
