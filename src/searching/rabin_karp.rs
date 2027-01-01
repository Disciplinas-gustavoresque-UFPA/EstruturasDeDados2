//! Busca exata por Rabin–Karp com hash polinomial deslizante.
//!
//! A igualdade dos hashes seleciona candidatos; a comparação dos bytes confirma
//! cada ocorrência, evitando falsos positivos mesmo quando há colisões.

const BASE: u64 = 257;
const MODULUS: u64 = 1_000_000_007;

/// Retorna todas as posições de `pattern` em `text`, incluindo sobreposições.
///
/// Os índices são offsets em **bytes** UTF-8. A comparação é exata, com distinção
/// de maiúsculas/minúsculas e sem normalização Unicode. Padrão vazio ou maior
/// que o texto produz um vetor vazio. As entradas não são modificadas.
///
/// Para `n` bytes de texto, `m` de padrão e `c` janelas com hash coincidente,
/// o tempo é O(n + m + c·m). Com poucas verificações, o custo é O(n + m);
/// colisões ou muitas ocorrências verdadeiras podem levar a O(n·m).
/// O espaço auxiliar é O(1), além dos O(k) índices da saída.
pub fn rabin_karp(text: &str, pattern: &str) -> Vec<usize> {
    let text = text.as_bytes();
    let pattern = pattern.as_bytes();
    let m = pattern.len();
    let mut positions = Vec::new();

    if m == 0 || m > text.len() {
        return positions;
    }

    // BASE^(m - 1) mod MODULUS: peso do byte que deixa a janela.
    let mut highest_power = 1;
    for _ in 1..m {
        highest_power = highest_power * BASE % MODULUS;
    }

    let pattern_hash = hash(pattern);
    let mut window_hash = hash(&text[..m]);
    let last_start = text.len() - m;

    for start in 0..=last_start {
        if window_hash == pattern_hash && &text[start..start + m] == pattern {
            positions.push(start);
        }

        if start < last_start {
            let outgoing = u64::from(text[start]) * highest_power % MODULUS;
            // Os parâmetros fixos limitam este intermediário a menos de
            // 2·MODULUS·BASE + 256, muito abaixo de u64::MAX.
            window_hash =
                ((window_hash + MODULUS - outgoing) * BASE + u64::from(text[start + m])) % MODULUS;
        }
    }

    positions
}

fn hash(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |value, &byte| (value * BASE + u64::from(byte)) % MODULUS)
}

#[cfg(test)]
mod tests {
    use super::{hash, rabin_karp};

    // Oráculo independente: percorre fronteiras de caracteres e usa starts_with,
    // sem hash, atualização deslizante ou aritmética modular.
    fn reference(text: &str, pattern: &str) -> Vec<usize> {
        if pattern.is_empty() {
            return Vec::new();
        }
        text.char_indices()
            .filter_map(|(index, _)| text[index..].starts_with(pattern).then_some(index))
            .collect()
    }

    #[test]
    fn empty_inputs() {
        assert!(rabin_karp("", "").is_empty());
        assert!(rabin_karp("abc", "").is_empty());
        assert!(rabin_karp("", "abc").is_empty());
    }

    #[test]
    fn pattern_longer_than_text() {
        assert!(rabin_karp("abc", "abcdef").is_empty());
        assert!(rabin_karp("a", "🦀").is_empty());
    }

    #[test]
    fn single_byte_inputs() {
        assert_eq!(rabin_karp("a", "a"), vec![0]);
        assert!(rabin_karp("a", "b").is_empty());
    }

    #[test]
    fn full_text_match() {
        assert_eq!(rabin_karp("algoritmo", "algoritmo"), vec![0]);
        assert_eq!(rabin_karp("á🦀", "á🦀"), vec![0]);
    }

    #[test]
    fn first_middle_and_last_positions() {
        assert_eq!(rabin_karp("abcde", "abc"), vec![0]);
        assert_eq!(rabin_karp("abcdef", "cd"), vec![2]);
        assert_eq!(rabin_karp("abcde", "cde"), vec![2]);
    }

    #[test]
    fn absent_pattern() {
        assert!(rabin_karp("abcdef", "xyz").is_empty());
    }

    #[test]
    fn multiple_and_overlapping_occurrences() {
        assert_eq!(rabin_karp("ab x ab y ab", "ab"), vec![0, 5, 10]);
        assert_eq!(rabin_karp("banana", "ana"), vec![1, 3]);
        assert_eq!(rabin_karp("aaaa", "aa"), vec![0, 1, 2]);
    }

    #[test]
    fn accented_characters_use_byte_offsets() {
        assert_eq!(rabin_karp("áéíóú", "íó"), vec![4]);
        assert_eq!(rabin_karp("Ação", "çã"), vec![1]);
    }

    #[test]
    fn overlapping_four_byte_emojis() {
        assert_eq!(rabin_karp("🦀🦀🦀", "🦀🦀"), vec![0, 4]);
        assert_eq!(rabin_karp("a🦀a🦀", "🦀"), vec![1, 6]);
    }

    #[test]
    fn embedded_zero_bytes() {
        assert_eq!(rabin_karp("\0a\0a\0", "\0a\0"), vec![0, 2]);
        assert_eq!(rabin_karp("\0\0\0", "\0\0"), vec![0, 1]);
    }

    #[test]
    fn exact_case_sensitive_comparison_without_normalization() {
        assert_eq!(rabin_karp("Rust rust RUST", "Rust"), vec![0]);
        assert!(rabin_karp("é", "e\u{301}").is_empty());
        assert_eq!(rabin_karp("é e\u{301}", "e\u{301}"), vec![3]);
    }

    #[test]
    fn real_hash_collision_does_not_become_a_match() {
        // Colisão real para BASE=257 e MODULUS=1_000_000_007, obtida
        // enumerando strings ASCII com semente fixa, não por um hash simulado.
        let first = "CwF0leGy";
        let second = "kAYzxuVy";
        assert_ne!(first, second);
        assert_eq!(hash(first.as_bytes()), 816_798_586);
        assert_eq!(hash(second.as_bytes()), 816_798_586);
        assert!(rabin_karp(first, second).is_empty());
        assert_eq!(
            rabin_karp(&format!("{first}{second}{first}{second}"), second),
            vec![8, 24]
        );
    }

    fn binary_strings(max_length: u32) -> Vec<String> {
        (0..=max_length)
            .flat_map(|length| {
                (0..2usize.pow(length)).map(move |value| {
                    (0..length)
                        .map(|bit| if value & (1 << bit) == 0 { 'a' } else { 'b' })
                        .collect()
                })
            })
            .collect()
    }

    #[test]
    fn exhaustive_small_inputs_match_an_independent_reference() {
        let texts = binary_strings(7);
        let patterns = binary_strings(5);
        for text in &texts {
            for pattern in &patterns {
                assert_eq!(
                    rabin_karp(text, pattern),
                    reference(text, pattern),
                    "texto={text:?}; padrao={pattern:?}"
                );
            }
        }
    }

    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 32
    }

    fn generated_text(state: &mut u64, length: usize) -> String {
        const TOKENS: [&str; 7] = ["a", "b", " ", "á", "🦀", "\0", "\u{301}"];
        (0..length)
            .map(|_| TOKENS[next(state) as usize % TOKENS.len()])
            .collect()
    }

    #[test]
    fn deterministic_mixed_utf8_inputs_match_reference() {
        let mut state = 20_261_126;
        for case in 0..2_000 {
            let length = (next(&mut state) % 129) as usize;
            let text = generated_text(&mut state, length);
            let pattern = if case % 2 == 0 && !text.is_empty() {
                let boundaries: Vec<_> = text
                    .char_indices()
                    .map(|(index, _)| index)
                    .chain(std::iter::once(text.len()))
                    .collect();
                let a = next(&mut state) as usize % boundaries.len();
                let b = next(&mut state) as usize % boundaries.len();
                text[boundaries[a.min(b)]..boundaries[a.max(b)]].to_string()
            } else {
                let length = (next(&mut state) % 17) as usize;
                generated_text(&mut state, length)
            };
            assert_eq!(
                rabin_karp(&text, &pattern),
                reference(&text, &pattern),
                "caso {case}; texto={text:?}; padrao={pattern:?}"
            );
        }
    }

    #[test]
    fn long_pattern_and_large_repetitive_text() {
        let text = "ab".repeat(100_000);
        let pattern = format!("{}x", "ba".repeat(512));
        assert!(rabin_karp(&text, &pattern).is_empty());
        let pattern = "ab".repeat(512);
        let expected: Vec<_> = (0..=text.len() - pattern.len()).step_by(2).collect();
        assert_eq!(rabin_karp(&text, &pattern), expected);
    }
}
