//! Algoritmo Z para prefixos e casamento exato de cadeias.

/// Calcula o vetor Z de uma sequência.
///
/// `z[i]` representa o tamanho do maior prefixo que também aparece
/// a partir da posição `i`. Por convenção, `z[0] = 0`.
///
/// Complexidade: O(n) em tempo e O(n) em espaço, onde n é a
/// quantidade de elementos da sequência.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados_2::searching::z_function;
///
/// assert_eq!(z_function(b"aaaaa"), vec![0, 4, 3, 2, 1]);
/// ```
pub fn z_function<T: Eq>(sequence: &[T]) -> Vec<usize> {
    let n = sequence.len();
    let mut z = vec![0; n];
    // Janela [left, right): todos os seus elementos correspondem
    // ao prefixo de mesmo comprimento.
    let (mut left, mut right) = (0, 0);

    for i in 1..n {
        // Reutiliza os valores conhecidos dentro da janela atual.
        if i < right {
            z[i] = z[i - left].min(right - i);
        }

        // Tenta ampliar a correspondência apenas a partir da
        // fronteira que ainda não foi confirmada.
        while i + z[i] < n && sequence[z[i]] == sequence[i + z[i]] {
            z[i] += 1;
        }

        if i + z[i] > right {
            left = i;
            right = i + z[i];
        }
    }
    z
}

/// Encontra todas as ocorrências de `pattern` dentro de `text`,
/// inclusive as sobrepostas.
///
/// Retorna deslocamentos **em bytes**, como os usados para indexar `str`
/// em Rust. Para um padrão vazio, retorna todos os limites válidos de
/// caracteres Unicode, incluindo o fim do texto.
///
/// A entrada é válida mesmo se contiver `\0`: a separação entre padrão
/// e texto usa `None`, que não colide com nenhum byte real (`Some(u8)`).
///
/// Complexidade: O(n + m) em tempo e espaço, onde n e m são os
/// comprimentos em bytes do texto e do padrão, respectivamente.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados_2::searching::z_search;
///
/// assert_eq!(z_search("banana", "ana"), vec![1, 3]);
/// assert_eq!(z_search("🦀🦀🦀", "🦀🦀"), vec![0, 4]);
/// ```
pub fn z_search(text: &str, pattern: &str) -> Vec<usize> {
    if pattern.is_empty() {
        return text
            .char_indices()
            .map(|(index, _)| index)
            .chain(std::iter::once(text.len()))
            .collect();
    }
    if pattern.len() > text.len() {
        return Vec::new();
    }

    let offset = pattern.len() + 1;
    let mut combined = Vec::with_capacity(offset + text.len());
    combined.extend(pattern.bytes().map(Some));
    combined.push(None);
    combined.extend(text.bytes().map(Some));

    let z = z_function(&combined);
    (offset..combined.len())
        .filter(|&i| z[i] >= pattern.len())
        .map(|i| i - offset)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{z_function, z_search};

    fn reference_z<T: Eq>(sequence: &[T]) -> Vec<usize> {
        (0..sequence.len())
            .map(|i| {
                if i == 0 {
                    return 0;
                }
                let mut length = 0;
                while i + length < sequence.len() && sequence[length] == sequence[i + length] {
                    length += 1;
                }
                length
            })
            .collect()
    }

    fn reference_search(text: &str, pattern: &str) -> Vec<usize> {
        text.char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
            .filter(|&i| text[i..].starts_with(pattern))
            .collect()
    }

    fn binary_strings(len: usize) -> Vec<String> {
        (0..(1usize << len))
            .map(|mask| {
                (0..len)
                    .map(|i| if (mask >> i) & 1 == 0 { 'a' } else { 'b' })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn vetor_z_exemplos_e_sequencias_genericas() {
        assert_eq!(z_function(b""), Vec::<usize>::new());
        assert_eq!(z_function(b"a"), vec![0]);
        assert_eq!(z_function(b"aaaaa"), vec![0, 4, 3, 2, 1]);
        assert_eq!(z_function(b"abacaba"), vec![0, 0, 1, 0, 3, 0, 1]);
        assert_eq!(z_function(&[1, 2, 1, 2, 1]), vec![0, 0, 3, 0, 1]);
    }

    #[test]
    fn busca_basica_e_sobreposicoes() {
        assert_eq!(z_search("banana", "ana"), vec![1, 3]);
        assert_eq!(z_search("aaaaa", "aa"), vec![0, 1, 2, 3]);
        assert_eq!(z_search("abc", "abc"), vec![0]);
        assert_eq!(z_search("abc", "xyz"), Vec::<usize>::new());
        assert_eq!(z_search("abc", "abcd"), Vec::<usize>::new());
        assert_eq!(z_search("", "a"), Vec::<usize>::new());
    }

    #[test]
    fn padrao_vazio_e_unicode() {
        assert_eq!(z_search("", ""), vec![0]);
        assert_eq!(z_search("abc", ""), vec![0, 1, 2, 3]);
        assert_eq!(z_search("a🦀b", ""), vec![0, 1, 5, 6]);
        assert_eq!(z_search("🦀🦀🦀", "🦀🦀"), vec![0, 4]);
        assert_eq!(z_search("ação e ação", "ação"), vec![0, 9]);
    }

    #[test]
    fn separador_nao_colide_com_caracteres_especiais() {
        assert_eq!(z_search("a\0a\0a", "a\0a"), vec![0, 2]);
        assert_eq!(z_search("$#$#$", "$#"), vec![0, 2]);
        assert_eq!(z_search("\0\0\0", "\0\0"), vec![0, 1]);
    }

    #[test]
    fn casos_exaustivos_contra_implementacoes_simples() {
        for text_len in 0..=6 {
            for text in binary_strings(text_len) {
                assert_eq!(z_function(text.as_bytes()), reference_z(text.as_bytes()));
                for pattern_len in 0..=4 {
                    for pattern in binary_strings(pattern_len) {
                        assert_eq!(
                            z_search(&text, &pattern),
                            reference_search(&text, &pattern),
                            "texto={text:?}, padrao={pattern:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn entrada_repetitiva_grande() {
        let text = "a".repeat(100_000);
        let pattern = "a".repeat(100);
        let result = z_search(&text, &pattern);
        assert_eq!(result.len(), 99_901);
        assert_eq!(result.first(), Some(&0));
        assert_eq!(result.last(), Some(&99_900));
    }
}
