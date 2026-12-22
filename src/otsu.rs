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

/// Binariza no próprio vetor (0 ou 255) e devolve o limiar utilizado.
/// Preserva a entrada quando não há contraste.
pub fn binarize(pixels: &mut [u8]) -> Option<u8> {
    let limit = threshold(pixels)?;
    for p in pixels {
        *p = if *p <= limit { 0 } else { 255 };
    }
    Some(limit)
}

#[test]
fn binarizes_full_range() {
    let mut ramp: Vec<_> = (0..=255).collect();
    assert_eq!(binarize(&mut ramp), Some(127));
    assert_eq!(ramp[..128], [0; 128]);
    assert_eq!(ramp[128..], [255; 128]);
    let mut flat = [17; 3];
    assert_eq!(binarize(&mut flat), None);
    assert_eq!(flat, [17; 3]);
}
