//! Busca de palíndromos contíguos pelo algoritmo de Manacher.

use std::ops::Range;

/// Encontra o maior trecho contíguo de `values` que é igual à sua reversão.
///
/// Retorna um intervalo semiaberto em unidades da fatia. Em caso de empate,
/// escolhe o menor início. Para a fatia vazia, retorna `0..0`.
/// Em `&[u8]`, as posições são de bytes. Em `&[char]`, são de valores
/// escalares Unicode. A função não segmenta grafemas nem normaliza texto.
///
/// Executa em Θ(n) tempo para comparações de custo constante e usa Θ(n)
/// espaço auxiliar. Os elementos são comparados por referência.
///
/// ```
/// use estruturas_de_dados_2::manacher::longest_palindromic_substring;
///
/// let letras: Vec<char> = "xé🦀éy".chars().collect();
/// let maior = longest_palindromic_substring(&letras);
/// assert_eq!(maior, 1..4);
/// assert_eq!(letras[maior].iter().collect::<String>(), "é🦀é");
/// ```
pub fn longest_palindromic_substring<T: Eq>(values: &[T]) -> Range<usize> {
    let mut best = 0..0;
    let mut radii = vec![0; values.len()];

    // Núcleo vazio antes de center (par), depois o elemento center (ímpar).
    for core_len in [0, 1] {
        let mut window = 0..0;
        for center in 0..values.len() {
            let core_end = center + core_len;
            let mut radius = 0;
            if center < window.end {
                let available = window.end - core_end;
                let mirror = window.start + available;
                radius = radii[mirror].min(available);
            }

            let mut start = center - radius;
            let mut end = core_end + radius;
            // Se termina dentro da janela, a divergência do espelho já prova
            // maximalidade. Ao tocar ou ultrapassar a borda, compare o exterior.
            if end >= window.end {
                while start > 0 && end < values.len() && values[start - 1] == values[end] {
                    start -= 1;
                    end += 1;
                }
            }
            radii[center] = center - start;
            if end > window.end {
                window = start..end;
            }
            let length = end - start;
            if length > best.len() || (length == best.len() && start < best.start) {
                best = start..end;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_and_centers() {
        for (values, expected) in [
            (&b""[..], 0..0),
            (b"x", 0..1),
            (b"abcd", 0..1),
            (b"abba", 0..4),
            (b"xracecary", 1..8),
            (b"cabbaa", 1..5),
            (b"banana", 1..6),
            (b"babad", 0..3),
            (b"abbaxadda", 0..4),
        ] {
            assert_eq!(longest_palindromic_substring(values), expected);
        }
    }

    #[test]
    fn element_units_and_borrowed_values() {
        #[derive(Debug, Eq, PartialEq)]
        struct Token(u8);
        let values = [Token(1), Token(2), Token(2), Token(1), Token(3)];
        assert_eq!(longest_palindromic_substring(&values), 0..4);
        assert_eq!(values, [Token(1), Token(2), Token(2), Token(1), Token(3)]);

        let text = "xé🦀éy";
        assert_eq!(longest_palindromic_substring(text.as_bytes()), 0..1);
        let chars: Vec<_> = text.chars().collect();
        assert_eq!(longest_palindromic_substring(&chars), 1..4);
    }

    // Visita cada par central (ou elemento central) e testa cada intervalo
    // simétrico diretamente, sem raios calculados em centros anteriores.
    fn oracle<T: Eq>(values: &[T]) -> Range<usize> {
        let mut best = 0..0;
        for left_center in 0..values.len() {
            for right_center in [left_center, left_center + 1] {
                let (mut left, mut right) = (left_center, right_center);
                while right < values.len() && values[left] == values[right] {
                    let candidate = left..right + 1;
                    if candidate.len() > best.len()
                        || (candidate.len() == best.len() && left < best.start)
                    {
                        best = candidate;
                    }
                    if left == 0 {
                        break;
                    }
                    left -= 1;
                    right += 1;
                }
            }
        }
        best
    }

    fn compare(values: &[u8]) {
        let found = longest_palindromic_substring(values);
        assert_eq!(found, oracle(values), "entrada: {values:?}");
        assert!(found.start <= found.end && found.end <= values.len());
        let slice = &values[found];
        assert!(slice.iter().eq(slice.iter().rev()));
    }

    #[test]
    fn exhaustive_small_sequences() {
        for len in 0..=8 {
            let mut values = vec![0; len];
            for mut code in 0..3_usize.pow(len as u32) {
                for value in &mut values {
                    *value = (code % 3) as u8;
                    code /= 3;
                }
                compare(&values);
            }
        }
    }

    #[test]
    fn deterministic_longer_sequences() {
        let mut state = 0x19_C0_08_u32;
        for case in 0..256 {
            let alphabet = 2 + (case % 11) as u8;
            let values: Vec<_> = (0..32 + case)
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (state >> 24) as u8 % alphabet
                })
                .collect();
            compare(&values);
        }
    }

    #[test]
    fn long_uniform_sequence() {
        let values = vec![7; 100_000];
        assert_eq!(longest_palindromic_substring(&values), 0..values.len());
    }
}
