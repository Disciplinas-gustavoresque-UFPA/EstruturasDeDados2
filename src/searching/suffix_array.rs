//! Implementação de Suffix Array (Vetor de Sufixos) e LCP Array (Algoritmo de Kasai).

/// Estrutura que armazena o vetor de sufixos (`sa`) e o vetor de Maior Prefixo Comum (`lcp`)
/// de uma sequência de bytes / string ASCII ou UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuffixArray {
    text: Vec<u8>,
    sa: Vec<usize>,
    lcp: Vec<usize>,
}

impl SuffixArray {
    /// Constrói um `SuffixArray` e o respectivo `lcp` a partir de uma fatia de string.
    pub fn new(text: &str) -> Self {
        Self::from_bytes(text.as_bytes())
    }

    /// Constrói a estrutura diretamente a partir de uma fatia de bytes.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let n = bytes.len();
        if n == 0 {
            return Self {
                text: Vec::new(),
                sa: Vec::new(),
                lcp: Vec::new(),
            };
        }

        // Rank inicial de cada sufixo (posição i) baseado no byte atual.
        let mut rank: Vec<usize> = bytes.iter().map(|&b| b as usize).collect();
        let mut tmp_rank = vec![0usize; n];
        let mut sa: Vec<usize> = (0..n).collect();

        let mut k = 1usize;
        while k < n {
            let cmp_key = |&i: &usize| -> (usize, isize) {
                let first = rank[i];
                let second = if i + k < n { rank[i + k] as isize } else { -1 };
                (first, second)
            };

            sa.sort_by_key(cmp_key);

            tmp_rank[sa[0]] = 0;
            for idx in 1..n {
                let prev = sa[idx - 1];
                let curr = sa[idx];
                tmp_rank[curr] = tmp_rank[prev] + usize::from(cmp_key(&prev) != cmp_key(&curr));
            }

            std::mem::swap(&mut rank, &mut tmp_rank);
            if rank[sa[n - 1]] == n - 1 {
                break;
            }
            k *= 2;
        }

        let lcp = Self::build_lcp(bytes, &sa);

        Self {
            text: bytes.to_vec(),
            sa,
            lcp,
        }
    }

    /// Algoritmo de Kasai: calcula `lcp[i]` como o comprimento do maior prefixo comum
    /// entre `sa[i]` e `sa[i - 1]` em tempo `O(n)`.
    fn build_lcp(bytes: &[u8], sa: &[usize]) -> Vec<usize> {
        let n = bytes.len();
        if n == 0 {
            return Vec::new();
        }

        let mut rank = vec![0usize; n];
        for (i, &suffix_pos) in sa.iter().enumerate() {
            rank[suffix_pos] = i;
        }

        let mut lcp = vec![0usize; n];
        let mut h = 0usize;

        for i in 0..n {
            if rank[i] == 0 {
                h = 0;
                continue;
            }

            let j = sa[rank[i] - 1];
            while i + h < n && j + h < n && bytes[i + h] == bytes[j + h] {
                h += 1;
            }

            lcp[rank[i]] = h;
            h = h.saturating_sub(1);
        }

        lcp
    }

    /// Retorna o tamanho do texto original.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Retorna `true` se o texto estiver vazio.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Retorna a fatia do vetor de sufixos ordenados.
    pub fn sa(&self) -> &[usize] {
        &self.sa
    }

    /// Retorna o vetor LCP (`lcp[0] == 0`; para `i >= 1`, `lcp[i] = LCP(sa[i-1], sa[i])`).
    pub fn lcp(&self) -> &[usize] {
        &self.lcp
    }

    /// Encontra o intervalo `[left, right)` em `sa` cujos sufixos começam com `pattern`.
    fn match_range(&self, pattern: &str) -> (usize, usize) {
        let pat = pattern.as_bytes();
        let n = self.sa.len();
        if pat.is_empty() || n == 0 {
            return (0, 0);
        }

        let mut lo = 0usize;
        let mut hi = n;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let suffix = &self.text[self.sa[mid]..];
            if suffix < pat {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let start = lo;

        hi = n;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let suffix = &self.text[self.sa[mid]..];
            let prefix_len = suffix.len().min(pat.len());
            if &suffix[..prefix_len] <= pat {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }

        (start, lo)
    }

    /// Verifica se `pattern` ocorre no texto em `O(m log n)`.
    pub fn contains_substring(&self, pattern: &str) -> bool {
        if pattern.is_empty() {
            return true;
        }
        let (l, r) = self.match_range(pattern);
        l < r
    }

    /// Conta quantas vezes `pattern` ocorre como subcadeia no texto em `O(m log n)`.
    pub fn count_occurrences(&self, pattern: &str) -> usize {
        if pattern.is_empty() {
            return self.text.len() + 1;
        }
        let (l, r) = self.match_range(pattern);
        r - l
    }

    /// Retorna todos os índices iniciais onde `pattern` ocorre no texto (em ordem crescente).
    ///
    /// Complexidade de tempo: `O(m log n + k + k log k)`, onde `m` é o tamanho do padrão,
    /// `n` o tamanho do texto e `k` o número de ocorrências (cópia e ordenação da saída).
    /// Complexidade de espaço: `O(k)` para o vetor de saída.
    pub fn find_occurrences(&self, pattern: &str) -> Vec<usize> {
        if pattern.is_empty() {
            return (0..=self.text.len()).collect();
        }
        let (l, r) = self.match_range(pattern);
        let mut positions: Vec<usize> = self.sa[l..r].to_vec();
        positions.sort_unstable();
        positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Função auxiliar ingênua para calcular o LCP entre duas fatias de bytes.
    fn naive_lcp(a: &[u8], b: &[u8]) -> usize {
        a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count()
    }

    #[test]
    fn test_banana_suffix_and_lcp_array() {
        let sa = SuffixArray::new("banana");
        assert_eq!(sa.sa(), &[5, 3, 1, 0, 4, 2]);
        assert_eq!(sa.lcp(), &[0, 1, 3, 0, 0, 2]);

        for i in 1..sa.sa().len() {
            let s_prev = &b"banana"[sa.sa()[i - 1]..];
            let s_curr = &b"banana"[sa.sa()[i]..];
            assert_eq!(sa.lcp()[i], naive_lcp(s_prev, s_curr));
        }
    }

    #[test]
    fn test_pattern_search_and_occurrences() {
        let sa = SuffixArray::new("abracadabra");

        assert!(sa.contains_substring("abra"));
        assert!(sa.contains_substring("cad"));
        assert!(!sa.contains_substring("xyz"));
        assert!(!sa.contains_substring("abracadabrae"));

        assert_eq!(sa.count_occurrences("abra"), 2);
        assert_eq!(sa.find_occurrences("abra"), vec![0, 7]);
        assert_eq!(sa.count_occurrences("a"), 5);
        assert_eq!(sa.find_occurrences("a"), vec![0, 3, 5, 7, 10]);
        assert_eq!(sa.count_occurrences("missing"), 0);
        assert!(sa.find_occurrences("missing").is_empty());
    }

    #[test]
    fn test_empty_and_repeated_characters() {
        let empty = SuffixArray::new("");
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert!(empty.sa().is_empty());
        assert!(empty.lcp().is_empty());
        assert!(!empty.contains_substring("a"));
        assert_eq!(empty.count_occurrences("a"), 0);

        let repeated = SuffixArray::new("aaaa");
        assert_eq!(repeated.sa(), &[3, 2, 1, 0]);
        assert_eq!(repeated.lcp(), &[0, 1, 2, 3]);
        assert_eq!(repeated.count_occurrences("aa"), 3);
        assert_eq!(repeated.find_occurrences("aa"), vec![0, 1, 2]);
    }
}
