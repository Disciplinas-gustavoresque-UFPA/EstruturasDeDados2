/// Array LPS (Longest Prefix Suffix) para o padrão fornecido.
/// Otimiza os saltos em caso de incompatibilidade durante a busca.
fn build_lps(pattern: &[u8]) -> Vec<usize> {
    let mut lps = vec![0; pattern.len()];
    let mut len = 0; // tamanho da borda atual

    for i in 1..pattern.len() {
        // recua para bordas menores até conseguir estender
        while len > 0 && pattern[i] != pattern[len] {
            len = lps[len - 1];
        }
        if pattern[i] == pattern[len] {
            len += 1;
        }
        lps[i] = len;
    }
    lps
}

/// Algoritmo Knuth-Morris-Pratt (KMP).
/// Realiza a busca de um padrão de texto em uma string maior.
//// Retorna os índices iniciais em **bytes** (a mesma convenção de `str::find`).
/// Padrão vazio retorna um vetor vazio.
pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    let(text, pattern) = (text.as_bytes(), pattern.as_bytes());
    let mut occurrences = Vec::new();

    if pattern.is_empty() || text.is_empty() || pattern.len() > text.len() {
        return occurrences;
    }

    let lps = build_lps(pattern);
    let mut j = 0; // Índice para percorrer o padrão

   for (i, &byte) in text.iter().enumerate() {
        // em falha, desliza o padrão sem voltar no texto
        while j > 0 && byte != pattern[j] {
            j = lps[j - 1];
        }
        if byte == pattern[j] {
            j += 1;
        }
        if j == pattern.len() {
            occurrences.push(i + 1 - j);
            j = lps[j - 1]; // permite ocorrências sobrepostas
        }
    }
    occurrences
}

#[cfg(test)]
mod tests {
    use super::*;

    // melhor caso da busca: nenhum casamento parcial, N comparações de avanço
    #[test]
    fn melhor_caso() {
        assert!(kmp_search(&"a".repeat(10_000), "b").is_empty());
    }

    // pior caso: falha após casamento parcial longo, o que seria O(N*M) na força bruta
    #[test]
    fn pior_caso() {
        let text = "a".repeat(10_000);
        let pattern = "a".repeat(100) + "b";
        assert!(kmp_search(&text, &pattern).is_empty());
    }

    #[test]
    fn confere_com_forca_bruta() {
        let text = "abaabababbaabaababaaab";
        for start in 0..text.len() {
            for end in start + 1..=text.len() {
                let p = &text[start..end];
                let expected: Vec<usize> = (0..=text.len() - p.len())
                    .filter(|&i| text[i..].starts_with(p))
                    .collect();
                assert_eq!(kmp_search(text, p), expected, "padrão {p}");
            }
        }
    }
}