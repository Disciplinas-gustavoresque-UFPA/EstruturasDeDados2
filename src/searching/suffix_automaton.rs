//! Implementação de Autômato de Sufixos (Suffix Automaton / SAM) em Rust.

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct State {
    len: usize,
    link: Option<usize>,
    next: BTreeMap<u8, usize>,
}

impl State {
    fn new(len: usize) -> Self {
        Self {
            len,
            link: None,
            next: BTreeMap::new(),
        }
    }
}

/// Autômato de Sufixos minimalista construído de forma incremental em O(n).
#[derive(Debug, Clone)]
pub struct SuffixAutomaton {
    states: Vec<State>,
    last: usize,
}

impl Default for SuffixAutomaton {
    fn default() -> Self {
        Self::new()
    }
}

impl SuffixAutomaton {
    /// Cria um autômato vazio.
    pub fn new() -> Self {
        Self {
            states: vec![State::new(0)],
            last: 0,
        }
    }

    /// Constrói um `SuffixAutomaton` a partir de um texto.
    pub fn from_text(text: &str) -> Self {
        let mut sam = Self::new();
        for &b in text.as_bytes() {
            sam.extend(b);
        }
        sam
    }

    /// Estende o autômato com um novo byte em tempo amortizado O(1).
    pub fn extend(&mut self, c: u8) {
        let cur = self.states.len();
        let prev_len = self.states[self.last].len;
        self.states.push(State::new(prev_len + 1));

        let mut p: Option<usize> = Some(self.last);
        while let Some(state_idx) = p {
            if self.states[state_idx].next.contains_key(&c) {
                break;
            }
            self.states[state_idx].next.insert(c, cur);
            p = self.states[state_idx].link;
        }

        let Some(p_idx) = p else {
            self.states[cur].link = Some(0);
            self.last = cur;
            return;
        };

        let q = self.states[p_idx].next[&c];
        if self.states[p_idx].len + 1 == self.states[q].len {
            self.states[cur].link = Some(q);
        } else {
            let clone = self.states.len();
            let cloned_next = self.states[q].next.clone();
            let cloned_len = self.states[p_idx].len + 1;
            self.states.push(State {
                len: cloned_len,
                link: self.states[q].link,
                next: cloned_next,
            });

            let mut cur_p: Option<usize> = Some(p_idx);
            while let Some(state_idx) = cur_p {
                if self.states[state_idx].next.get(&c) == Some(&q) {
                    self.states[state_idx].next.insert(c, clone);
                    cur_p = self.states[state_idx].link;
                } else {
                    break;
                }
            }

            self.states[q].link = Some(clone);
            self.states[cur].link = Some(clone);
        }

        self.last = cur;
    }

    /// Quantidade de estados no autômato.
    pub fn len(&self) -> usize {
        self.states.len()
    }

    /// Retorna `true` se o autômato contiver apenas o estado inicial.
    pub fn is_empty(&self) -> bool {
        self.states.len() == 1
    }

    /// Verifica se `pattern` ocorre como substring.
    pub fn contains_substring(&self, pattern: &str) -> bool {
        let mut curr = 0usize;
        for &b in pattern.as_bytes() {
            match self.states[curr].next.get(&b) {
                Some(&nxt) => curr = nxt,
                None => return false,
            }
        }
        true
    }

    /// Conta o número total de substrings não vazias distintas.
    pub fn count_distinct_substrings(&self) -> usize {
        self.states[1..]
            .iter()
            .map(|s| {
                let link_len = s.link.map_or(0, |l| self.states[l].len);
                s.len.saturating_sub(link_len)
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_sam_basic_and_distinct_substrings() {
        let sam = SuffixAutomaton::from_text("ababa");
        assert!(sam.contains_substring(""));
        assert!(sam.contains_substring("aba"));
        assert!(sam.contains_substring("baba"));
        assert!(!sam.contains_substring("abb"));
        assert_eq!(sam.count_distinct_substrings(), 9);
    }

    #[test]
    fn test_sam_empty() {
        let sam = SuffixAutomaton::new();
        assert!(sam.is_empty());
        assert_eq!(sam.len(), 1);
        assert_eq!(sam.count_distinct_substrings(), 0);
        assert!(sam.contains_substring(""));
        assert!(!sam.contains_substring("a"));
    }

    #[test]
    fn test_all_substrings_short_texts() {
        for text in ["", "a", "ab", "aab", "ababa", "banana"] {
            let sam = SuffixAutomaton::from_text(text);
            let mut expected = HashSet::new();
            for i in 0..text.len() {
                for j in (i + 1)..=text.len() {
                    expected.insert(&text[i..j]);
                }
            }

            assert_eq!(sam.count_distinct_substrings(), expected.len());
            for sub in &expected {
                assert!(
                    sam.contains_substring(sub),
                    "faltou substring {sub} em {text}"
                );
            }
            assert!(!sam.contains_substring("zzzz"));
        }
    }
}
