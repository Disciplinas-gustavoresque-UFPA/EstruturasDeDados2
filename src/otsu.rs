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
    let mut best_whole = 0;
    let mut best_fraction = (0, 1);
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
        let left = count as u128;
        let right = (pixels.len() - count) as u128;
        // Maximizar a variância entre classes equivale a maximizar
        // soma_esquerda² / esquerda + soma_direita² / direita.
        let (a, r) = class_score(sum, left);
        let (b, s) = class_score(total - sum, right);
        let denominator = left * right;
        let remainder = r * right + s * left;
        let whole = a + b + remainder / denominator;
        let fraction = (remainder % denominator, denominator);
        if whole > best_whole || (whole == best_whole && greater(fraction, best_fraction)) {
            best = Some(level as u8);
            best_whole = whole;
            best_fraction = fraction;
        }
    }
    best
}

// Divisão euclidiana de sum² por n sem elevar a soma inteira ao quadrado.
// A média inteira cabe em u8 e o resto é menor que o tamanho da fatia.
fn class_score(sum: u128, n: u128) -> (u128, u128) {
    let (q, r) = (sum / n, sum % n);
    (q * (sum + r) + r * r / n, r * r % n)
}

// Compara frações por divisões sucessivas, sem produtos cruzados de 256 bits.
// Ao inverter os restos, também trocamos os lados para preservar a ordem.
fn greater((mut a, mut b): (u128, u128), (mut c, mut d): (u128, u128)) -> bool {
    loop {
        if a / b != c / d {
            return a / b > c / d;
        }
        let (r, s) = (a % b, c % d);
        if r == 0 || s == 0 {
            return r > s;
        }
        (a, b, c, d) = (d, s, b, r);
    }
}

#[test]
fn large_fractions() {
    let n = isize::MAX as u128;
    assert_eq!(class_score(255 * n - 1, n), (255 * 255 * n - 510, 1));
    let den = n * n;
    assert!(greater((den - 1, den), (den - 2, den - 1)));
    assert!(!greater((den - 2, den - 1), (den - 1, den)));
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

#[test]
fn chooses_first_exact_tie() {
    let mut pixels = [0, 1, 1, 2];
    assert_eq!(binarize(&mut pixels), Some(0));
    assert_eq!(pixels, [0, 255, 255, 255]);
}

#[test]
fn matches_integer_reference() {
    for code in 0..4096 {
        let pixels = std::array::from_fn::<_, 6, _>(|i| ((code >> (2 * i)) & 3) as u8);
        let mut expected = None;
        let (mut best, mut denom) = (0, 1);
        for cut in 0..3 {
            let mut n = 0i64;
            let mut sum = 0;
            for &p in &pixels {
                if p <= cut {
                    n += 1;
                    sum += i64::from(p);
                }
            }
            let total = pixels.iter().copied().map(i64::from).sum::<i64>();
            let num = (n * total - 6 * sum).pow(2);
            let den = n * (6 - n);
            if num * denom > best * den {
                expected = Some(cut);
                (best, denom) = (num, den);
            }
        }
        assert_eq!(threshold(&pixels), expected, "{pixels:?}");
    }
}
