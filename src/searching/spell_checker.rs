// Corretor Ortográfico com Árvore Trie e Distância de Edição (Damerau-Levenshtein / OSA)
// Aluno: Andrielson Lopes Estumano

use std::cmp::Ordering;

/// Sugestão de correção acompanhada da distância de edição até a consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub word: String,
    pub distance: usize,
}

#[derive(Debug, Default, Clone)]
struct TrieNode {
    children: Vec<(char, TrieNode)>,
    is_terminal: bool,
}

impl TrieNode {
    fn find_child_index(&self, target: char) -> Result<usize, usize> {
        let mut low = 0;
        let mut high = self.children.len();

        while low < high {
            let mid = low + (high - low) / 2;
            match self.children[mid].0.cmp(&target) {
                Ordering::Equal => return Ok(mid),
                Ordering::Less => low = mid + 1,
                Ordering::Greater => high = mid,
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

    fn count_nodes(&self) -> usize {
        1 + self
            .children
            .iter()
            .map(|(_, child)| child.count_nodes())
            .sum::<usize>()
    }
}

struct OsaContext<'a> {
    target: &'a [char],
    max_distance: usize,
    current_word: String,
    results: Vec<Suggestion>,
}

/// Dicionário em Trie com busca exata, autocompletar por prefixo e sugestões por distância de edição.
#[derive(Debug, Default, Clone)]
pub struct SpellChecker {
    root: TrieNode,
    word_count: usize,
}

impl SpellChecker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_words(words: &[&str]) -> Self {
        let mut checker = Self::new();
        for &word in words {
            checker.insert(word);
        }
        checker
    }

    pub fn len(&self) -> usize {
        self.word_count
    }

    pub fn is_empty(&self) -> bool {
        self.word_count == 0
    }

    /// Retorna o total de nós alocados na Trie (incluindo a raiz).
    pub fn node_count(&self) -> usize {
        self.root.count_nodes()
    }

    /// Insere uma palavra normalizada no dicionário. Retorna `true` se for uma nova palavra.
    pub fn insert(&mut self, word: &str) -> bool {
        let normalized = Self::normalize(word);
        if normalized.is_empty() {
            return false;
        }

        let mut node = &mut self.root;
        for ch in normalized.chars() {
            node = node.get_or_insert_child(ch);
        }

        if !node.is_terminal {
            node.is_terminal = true;
            self.word_count += 1;
            true
        } else {
            false
        }
    }

    /// Remove uma palavra do dicionário, podando nós órfãos até a raiz.
    pub fn remove(&mut self, word: &str) -> bool {
        let normalized = Self::normalize(word);
        if normalized.is_empty() {
            return false;
        }

        let chars: Vec<char> = normalized.chars().collect();
        let (removed, _) = Self::remove_recursive(&mut self.root, &chars);
        if removed {
            self.word_count -= 1;
        }
        removed
    }

    fn remove_recursive(node: &mut TrieNode, chars: &[char]) -> (bool, bool) {
        let Some((&first, rest)) = chars.split_first() else {
            if !node.is_terminal {
                return (false, false);
            }
            node.is_terminal = false;
            return (true, node.children.is_empty());
        };

        let Ok(idx) = node.find_child_index(first) else {
            return (false, false);
        };

        let (removed, prune_child) = Self::remove_recursive(&mut node.children[idx].1, rest);
        if prune_child {
            node.children.remove(idx);
        }

        let prune_self = removed && !node.is_terminal && node.children.is_empty();
        (removed, prune_self)
    }

    /// Verifica se a palavra existe exatamente no dicionário.
    pub fn contains(&self, word: &str) -> bool {
        let normalized = Self::normalize(word);
        if normalized.is_empty() {
            return false;
        }

        let mut node = &self.root;
        for ch in normalized.chars() {
            match node.get_child(ch) {
                Some(next) => node = next,
                None => return false,
            }
        }
        node.is_terminal
    }

    /// Lista todas as palavras do dicionário que começam com `prefix` em ordem lexicográfica.
    pub fn prefix_search(&self, prefix: &str) -> Vec<String> {
        let normalized = Self::normalize(prefix);
        let mut node = &self.root;

        for ch in normalized.chars() {
            match node.get_child(ch) {
                Some(next) => node = next,
                None => return Vec::new(),
            }
        }

        let mut current = normalized;
        let mut results = Vec::new();
        Self::collect_words(node, &mut current, &mut results);
        results
    }

    fn collect_words(node: &TrieNode, current: &mut String, results: &mut Vec<String>) {
        if node.is_terminal {
            results.push(current.clone());
        }
        for (ch, child) in &node.children {
            current.push(*ch);
            Self::collect_words(child, current, results);
            current.pop();
        }
    }

    /// Retorna sugestões a distância de até 1 erro (substituição, deleção, inserção ou transposição).
    pub fn suggest(&self, word: &str) -> Vec<String> {
        self.suggest_within(word, 1)
            .into_iter()
            .map(|s| s.word)
            .collect()
    }

    /// Retorna sugestões com distância de edição (OSA / Damerau-Levenshtein) até `max_distance`,
    /// ordenadas por menor distância e depois por ordem lexicográfica.
    /// Retorna vazio se a entrada não contiver caracteres alfanuméricos.
    pub fn suggest_within(&self, word: &str, max_distance: usize) -> Vec<Suggestion> {
        let normalized = Self::normalize(word);
        if normalized.is_empty() {
            return Vec::new();
        }

        let target: Vec<char> = normalized.chars().collect();
        let initial_row: Vec<usize> = (0..=target.len()).collect();

        let mut ctx = OsaContext {
            target: &target,
            max_distance,
            current_word: String::new(),
            results: Vec::new(),
        };

        for (ch, child) in &self.root.children {
            ctx.current_word.push(*ch);
            Self::dfs_osa(child, *ch, None, None, &initial_row, &mut ctx);
            ctx.current_word.pop();
        }

        ctx.results.sort_by(|a, b| {
            a.distance
                .cmp(&b.distance)
                .then_with(|| a.word.cmp(&b.word))
        });

        ctx.results
    }

    // Programação dinâmica por linha na Trie com poda de subárvores acima de `max_distance`
    fn dfs_osa(
        node: &TrieNode,
        ch: char,
        prev_ch: Option<char>,
        prev_prev_row: Option<&[usize]>,
        prev_row: &[usize],
        ctx: &mut OsaContext<'_>,
    ) {
        let m = ctx.target.len();
        let mut current_row = Vec::with_capacity(m + 1);
        current_row.push(prev_row[0] + 1);
        let mut row_min = current_row[0];

        for j in 1..=m {
            let cost = usize::from(ch != ctx.target[j - 1]);
            let mut val = (prev_row[j] + 1)
                .min(current_row[j - 1] + 1)
                .min(prev_row[j - 1] + cost);

            if let (Some(p_ch), Some(pp_row)) = (prev_ch, prev_prev_row)
                && j >= 2
                && ch == ctx.target[j - 2]
                && p_ch == ctx.target[j - 1]
            {
                val = val.min(pp_row[j - 2] + 1);
            }

            current_row.push(val);
            if val < row_min {
                row_min = val;
            }
        }

        let dist = current_row[m];
        if node.is_terminal && dist <= ctx.max_distance {
            ctx.results.push(Suggestion {
                word: ctx.current_word.clone(),
                distance: dist,
            });
        }

        if row_min <= ctx.max_distance {
            for (next_ch, child) in &node.children {
                ctx.current_word.push(*next_ch);
                Self::dfs_osa(child, *next_ch, Some(ch), Some(prev_row), &current_row, ctx);
                ctx.current_word.pop();
            }
        }
    }

    fn normalize(word: &str) -> String {
        word.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn brute_force_osa(a: &str, b: &str) -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        let n = a_chars.len();
        let m = b_chars.len();
        let mut dp = vec![vec![0usize; m + 1]; n + 1];

        for (i, row) in dp.iter_mut().enumerate() {
            row[0] = i;
        }
        for (j, cell) in dp[0].iter_mut().enumerate() {
            *cell = j;
        }

        for i in 1..=n {
            for j in 1..=m {
                let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
                let mut val = (dp[i - 1][j] + 1)
                    .min(dp[i][j - 1] + 1)
                    .min(dp[i - 1][j - 1] + cost);

                if i >= 2
                    && j >= 2
                    && a_chars[i - 1] == b_chars[j - 2]
                    && a_chars[i - 2] == b_chars[j - 1]
                {
                    val = val.min(dp[i - 2][j - 2] + 1);
                }
                dp[i][j] = val;
            }
        }

        dp[n][m]
    }

    #[test]
    fn test_slide_example_substitution_and_deletion() {
        let checker = SpellChecker::from_words(&["ABA", "ANDA", "MACA", "MESA", "MORTE", "MOSCA"]);

        assert!(checker.contains("aba"));
        assert!(!checker.contains("ada"));

        // "aba" por substituição (D -> B) e "anda" por deleção (faltou N)
        assert_eq!(checker.suggest("ADA"), vec!["aba", "anda"]);
    }

    #[test]
    fn test_all_four_single_edit_operations() {
        let checker = SpellChecker::from_words(&["casa", "mesa", "morte", "dado", "dados"]);

        // Substituição: "caza" -> "casa"
        assert_eq!(checker.suggest("caza"), vec!["casa"]);
        // Inserção (letra extra na consulta): "meesa" -> "mesa"
        assert_eq!(checker.suggest("meesa"), vec!["mesa"]);
        // Deleção (letra faltando no fim): "dad" -> "dado"
        assert_eq!(checker.suggest("dad"), vec!["dado"]);
        // Transposição de caracteres adjacentes: "mrote" -> "morte"
        assert_eq!(checker.suggest("mrote"), vec!["morte"]);
        // Consulta exata aparece primeiro (distância 0), seguida por distância 1
        assert_eq!(checker.suggest("dado"), vec!["dado", "dados"]);
    }

    #[test]
    fn test_higher_edit_distance_ordering() {
        let checker = SpellChecker::from_words(&["algoritmo", "algoritmos", "logaritmo", "rust"]);

        let results = checker.suggest_within("algoritm", 2);
        assert_eq!(
            results,
            vec![
                Suggestion {
                    word: String::from("algoritmo"),
                    distance: 1,
                },
                Suggestion {
                    word: String::from("algoritmos"),
                    distance: 2,
                },
            ]
        );
    }

    #[test]
    fn test_remove_prunes_unused_nodes() {
        let mut checker = SpellChecker::new();
        assert!(checker.insert("casa"));
        assert!(!checker.insert("CASA")); // duplicata normalizada
        assert!(checker.insert("casamento"));
        assert_eq!(checker.len(), 2);

        let nodes_before = checker.node_count();
        // Remover prefixo não pode apagar os nós de "casamento"
        assert!(checker.remove("casa"));
        assert!(!checker.contains("casa"));
        assert!(checker.contains("casamento"));
        assert_eq!(checker.node_count(), nodes_before);

        // Remover "casamento" deve podar todos os nós exceto a raiz
        assert!(checker.remove("casamento"));
        assert!(checker.is_empty());
        assert_eq!(checker.node_count(), 1);
        assert!(!checker.remove("inexistente"));
    }

    #[test]
    fn test_unicode_and_accented_portuguese_words() {
        let checker = SpellChecker::from_words(&["árvore", "ação", "coração", "função"]);

        assert!(checker.contains("ÁRVORE"));
        assert_eq!(checker.suggest("arvore"), vec!["árvore"]);
        assert_eq!(checker.suggest("açao"), vec!["ação"]);
        assert_eq!(checker.suggest("coraçao"), vec!["coração"]);
    }

    #[test]
    fn test_prefix_search_autocomplete() {
        let checker = SpellChecker::from_words(&["trie", "triagem", "triangulo", "arvore"]);

        assert_eq!(
            checker.prefix_search("tri"),
            vec!["triagem", "triangulo", "trie"]
        );
        assert!(checker.prefix_search("xyz").is_empty());
    }

    #[test]
    fn test_empty_and_punctuation_only_inputs() {
        let mut checker = SpellChecker::new();
        assert!(!checker.insert(""));
        assert!(!checker.insert("!!! ---"));
        assert!(checker.is_empty());
        assert!(checker.suggest("teste").is_empty());
        assert!(checker.suggest("...").is_empty());
    }

    #[test]
    fn test_differential_against_brute_force_osa() {
        let alphabet = ['a', 'b', 'c', 'd', 'e', 'á', 'ç'];
        let mut seed: u64 = 0xD1C7_10AA_5EED_2026;
        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };

        let mut checker = SpellChecker::new();
        let mut reference: BTreeSet<String> = BTreeSet::new();

        // Gera 140 palavras pseudoaleatórias de tamanho 1..=7
        for _ in 0..140 {
            let len = (next_u64() % 7) as usize + 1;
            let mut word = String::with_capacity(len);
            for _ in 0..len {
                let idx = (next_u64() as usize) % alphabet.len();
                word.push(alphabet[idx]);
            }
            assert_eq!(checker.insert(&word), reference.insert(word));
        }

        // Remove parte do dicionário para testar a integridade pós-remoção
        let to_remove: Vec<String> = reference.iter().step_by(5).cloned().collect();
        for word in to_remove {
            assert_eq!(checker.remove(&word), reference.remove(&word));
        }

        assert_eq!(checker.len(), reference.len());

        // Executa 40 consultas pseudoaleatórias em distâncias 0, 1, 2 e 3
        for _ in 0..40 {
            let len = (next_u64() % 7) as usize + 1;
            let mut query = String::with_capacity(len);
            for _ in 0..len {
                let idx = (next_u64() as usize) % alphabet.len();
                query.push(alphabet[idx]);
            }

            for max_dist in 0..=3 {
                let mut expected: Vec<Suggestion> = reference
                    .iter()
                    .filter_map(|w| {
                        let d = brute_force_osa(w, &query);
                        (d <= max_dist).then(|| Suggestion {
                            word: w.clone(),
                            distance: d,
                        })
                    })
                    .collect();

                expected.sort_by(|a, b| {
                    a.distance
                        .cmp(&b.distance)
                        .then_with(|| a.word.cmp(&b.word))
                });

                assert_eq!(
                    checker.suggest_within(&query, max_dist),
                    expected,
                    "Divergência para consulta '{query}' com max_distance={max_dist}"
                );
            }
        }
    }
}
