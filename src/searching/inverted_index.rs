// Arquivo Invertido (Inverted Index) com Trie
// Aluno: Andrielson Lopes Estumano

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    pub char_offset: usize,
    pub word_index: usize,
}

#[derive(Debug, Default, Clone)]
struct TrieNode {
    // Filhos mantidos ordenados por caractere para permitir busca binária
    children: Vec<(char, TrieNode)>,
    occurrences: Vec<Occurrence>,
}

impl TrieNode {
    // Busca binária manual no vetor de filhos
    fn find_child_index(&self, target: char) -> Result<usize, usize> {
        let mut low = 0;
        let mut high = self.children.len();

        while low < high {
            let mid = low + (high - low) / 2;
            let ch = self.children[mid].0;
            if ch == target {
                return Ok(mid);
            } else if ch < target {
                low = mid + 1;
            } else {
                high = mid;
            }
        }

        Err(low)
    }

    fn get_child(&self, target: char) -> Option<&TrieNode> {
        self.find_child_index(target)
            .ok()
            .map(|idx| &self.children[idx].1)
    }

    fn get_or_insert_child(&mut self, target: char) -> &mut TrieNode {
        match self.find_child_index(target) {
            Ok(idx) => &mut self.children[idx].1,
            Err(pos) => {
                self.children.insert(pos, (target, TrieNode::default()));
                &mut self.children[pos].1
            }
        }
    }
}

/// Índice invertido que armazena o vocabulário em uma Trie e as posições de cada palavra.
#[derive(Debug, Default, Clone)]
pub struct InvertedIndex {
    root: TrieNode,
    vocabulary_size: usize,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Constrói o índice a partir de um texto, normalizando palavras para minúsculas.
    pub fn from_text(text: &str) -> Self {
        let mut index = Self::new();
        let mut word_index = 0;
        let mut current_word = String::new();
        let mut word_start = 0;

        for (char_pos, ch) in text.chars().enumerate() {
            if ch.is_alphanumeric() {
                if current_word.is_empty() {
                    word_start = char_pos;
                }
                for lower in ch.to_lowercase() {
                    current_word.push(lower);
                }
            } else if !current_word.is_empty() {
                index.insert_occurrence(
                    &current_word,
                    Occurrence {
                        char_offset: word_start,
                        word_index,
                    },
                );
                current_word.clear();
                word_index += 1;
            }
        }

        if !current_word.is_empty() {
            index.insert_occurrence(
                &current_word,
                Occurrence {
                    char_offset: word_start,
                    word_index,
                },
            );
        }

        index
    }

    pub fn vocabulary_len(&self) -> usize {
        self.vocabulary_size
    }

    pub fn is_empty(&self) -> bool {
        self.vocabulary_size == 0
    }

    /// Retorna todas as ocorrências de uma palavra no texto.
    pub fn search_word(&self, word: &str) -> Option<&[Occurrence]> {
        let normalized = Self::normalize_word(word);
        if normalized.is_empty() {
            return None;
        }

        let mut node = &self.root;
        for ch in normalized.chars() {
            node = node.get_child(ch)?;
        }

        if node.occurrences.is_empty() {
            None
        } else {
            Some(&node.occurrences)
        }
    }

    /// Busca uma frase exata percorrendo as listas de ocorrências de forma sincronizada.
    pub fn search_phrase(&self, phrase: &str) -> Vec<Occurrence> {
        let tokens = Self::tokenize(phrase);
        if tokens.is_empty() {
            return Vec::new();
        }

        let mut lists: Vec<&[Occurrence]> = Vec::with_capacity(tokens.len());
        for token in &tokens {
            match self.search_word(token) {
                Some(occs) => lists.push(occs),
                None => return Vec::new(),
            }
        }

        if lists.len() == 1 {
            return lists[0].to_vec();
        }

        let mut cursors = vec![0usize; lists.len()];
        let mut matches = Vec::new();

        'outer: for &first_occ in lists[0] {
            let base_word_idx = first_occ.word_index;

            for offset in 1..lists.len() {
                let target_word_idx = base_word_idx + offset;
                let list = lists[offset];
                let cursor = &mut cursors[offset];

                while *cursor < list.len() && list[*cursor].word_index < target_word_idx {
                    *cursor += 1;
                }

                if *cursor >= list.len() {
                    break 'outer;
                }

                if list[*cursor].word_index != target_word_idx {
                    continue 'outer;
                }
            }

            matches.push(first_occ);
        }

        matches
    }

    fn insert_occurrence(&mut self, word: &str, occurrence: Occurrence) {
        let mut node = &mut self.root;
        for ch in word.chars() {
            node = node.get_or_insert_child(ch);
        }
        if node.occurrences.is_empty() {
            self.vocabulary_size += 1;
        }
        node.occurrences.push(occurrence);
    }

    fn normalize_word(word: &str) -> String {
        word.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    }

    fn tokenize(text: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let mut current = String::new();

        for ch in text.chars() {
            if ch.is_alphanumeric() {
                for lower in ch.to_lowercase() {
                    current.push(lower);
                }
            } else if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        }

        if !current.is_empty() {
            tokens.push(current);
        }

        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slide_example_positions() {
        let text = "Texto exemplo. Texto tem palavras. Palavras exercem fascínio.";
        let index = InvertedIndex::from_text(text);

        assert_eq!(index.vocabulary_len(), 6);
        assert!(!index.is_empty());

        let offsets = |word: &str| -> Vec<usize> {
            index
                .search_word(word)
                .unwrap()
                .iter()
                .map(|o| o.char_offset)
                .collect()
        };

        assert_eq!(offsets("texto"), vec![0, 15]);
        assert_eq!(offsets("exemplo"), vec![6]);
        assert_eq!(offsets("tem"), vec![21]);
        assert_eq!(offsets("palavras"), vec![25, 35]);
        assert_eq!(offsets("exercem"), vec![44]);
        assert_eq!(offsets("fascínio"), vec![52]);
    }

    #[test]
    fn test_case_insensitive_and_missing_word() {
        let index = InvertedIndex::from_text("Rust é rápido. RUST é seguro.");
        assert_eq!(index.search_word("rust").map(<[Occurrence]>::len), Some(2));
        assert_eq!(index.search_word("RUST").map(<[Occurrence]>::len), Some(2));
        assert_eq!(index.search_word("python"), None);
    }

    #[test]
    fn test_phrase_search() {
        let text = "o rato roeu a roupa do rei de roma e o rato fugiu";
        let index = InvertedIndex::from_text(text);

        let phrase_matches = index.search_phrase("o rato");
        assert_eq!(phrase_matches.len(), 2);
        assert_eq!(phrase_matches[0].char_offset, 0);
        assert_eq!(phrase_matches[1].char_offset, 37);

        let single_match = index.search_phrase("roupa do rei");
        assert_eq!(single_match.len(), 1);
        assert_eq!(single_match[0].char_offset, 14);

        assert!(index.search_phrase("rato do rei").is_empty());
        assert!(index.search_phrase("palavra inexistente").is_empty());
    }

    #[test]
    fn test_empty_inputs() {
        let index = InvertedIndex::from_text("");
        assert!(index.is_empty());
        assert_eq!(index.vocabulary_len(), 0);
        assert_eq!(index.search_word("teste"), None);
        assert!(index.search_phrase("teste").is_empty());
        assert!(index.search_phrase("").is_empty());
    }
}
