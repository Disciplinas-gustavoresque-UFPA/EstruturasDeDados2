//! Árvore palindrômica sobre caracteres Unicode, sem normalização.
use std::collections::BTreeMap;

#[derive(Default)]
struct Node {
    len: isize,
    end: usize,
    link: usize,
    edges: BTreeMap<char, usize>,
}

/// Um nó por palíndromo distinto, além das raízes de comprimentos -1 e 0.
/// As arestas envolvem um palíndromo com o mesmo caractere nas duas pontas.
pub struct Eertree {
    text: Vec<char>,
    nodes: Vec<Node>,
    last: usize,
    history: Vec<usize>,
}
impl Default for Eertree {
    fn default() -> Self {
        Self {
            text: vec![],
            nodes: vec![
                Node {
                    len: -1,
                    ..Node::default()
                },
                Node::default(),
            ],
            last: 1,
            history: Vec::new(),
        }
    }
}
impl Eertree {
    /// Número de palíndromos distintos não vazios.
    pub fn distinct(&self) -> usize {
        self.nodes.len() - 2
    }
    fn extendable(&self, mut id: usize, pos: usize) -> usize {
        loop {
            // Na raiz de comprimento -1, a comparação sempre usa o próprio caractere.
            let offset = (self.nodes[id].len + 1) as usize;
            if pos >= offset && self.text[pos - offset] == self.text[pos] {
                return id;
            }
            id = self.nodes[id].link;
        }
    }
    /// Acrescenta um caractere e indica se surgiu um palíndromo distinto.
    pub fn push(&mut self, c: char) -> bool {
        let pos = self.text.len();
        self.text.push(c);
        let parent = self.extendable(self.last, pos);
        if let Some(&id) = self.nodes[parent].edges.get(&c) {
            self.last = id;
            self.history.push(id);
            return false;
        }
        let len = self.nodes[parent].len + 2;
        let link = if len == 1 {
            1
        } else {
            let suffix = self.extendable(self.nodes[parent].link, pos);
            self.nodes[suffix].edges[&c]
        };
        self.last = self.nodes.len();
        self.history.push(self.last);
        self.nodes.push(Node {
            len,
            link,
            end: pos + 1,
            ..Node::default()
        });
        self.nodes[parent].edges.insert(c, self.last);
        true
    }
}
#[test]
fn insertion() {
    let mut t = Eertree::default();
    assert_eq!(t.distinct(), 0);
    for c in "abc".chars() {
        assert!(t.push(c))
    }
    assert!(!t.push('a'));
    assert_eq!(t.distinct(), 3);
}

impl Extend<char> for Eertree {
    fn extend<I: IntoIterator<Item = char>>(&mut self, it: I) {
        let chars = it.into_iter();
        let additional = chars.size_hint().0;
        self.text.reserve(additional);
        self.history.reserve(additional);
        for c in chars {
            self.push(c);
        }
    }
}
impl FromIterator<char> for Eertree {
    fn from_iter<I: IntoIterator<Item = char>>(it: I) -> Self {
        let mut tree = Self::default();
        tree.extend(it);
        tree
    }
}
#[test]
fn chunks() {
    let mut t: Eertree = "ab".chars().collect();
    t.extend("aba".chars());
    assert_eq!(t.distinct(), 5);
}

impl Eertree {
    pub fn longest_suffix(&self) -> &[char] {
        &self.text[self.text.len() - self.nodes[self.last].len as usize..]
    }
}
#[test]
fn suffix() {
    let t: Eertree = "abcçc".chars().collect();
    assert_eq!(t.longest_suffix(), ['c', 'ç', 'c']);
    assert!(Eertree::default().longest_suffix().is_empty());
}

impl Eertree {
    /// Visita somente os sufixos não vazios, em tempo proporcional à quantidade.
    pub fn suffixes(&self) -> impl Iterator<Item = &[char]> {
        std::iter::successors(Some(self.last), |&i| (i > 1).then(|| self.nodes[i].link))
            .take_while(|&i| i > 1)
            .map(|i| &self.text[self.text.len() - self.nodes[i].len as usize..])
    }
}
#[test]
fn chain() {
    let t: Eertree = "ababa".chars().collect();
    assert_eq!(
        t.suffixes().map(<[char]>::len).collect::<Vec<_>>(),
        [5, 3, 1]
    );
}

impl Eertree {
    /// Intervalos semiabertos em caracteres, na ordem de descoberta.
    pub fn spans(&self) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        self.nodes[2..]
            .iter()
            .map(|n| n.end - n.len as usize..n.end)
    }
}
#[test]
fn first_positions() {
    let t: Eertree = "🦀x🦀".chars().collect();
    assert_eq!(t.spans().collect::<Vec<_>>(), [0..1, 1..2, 0..3]);
}

impl Eertree {
    pub fn longest(&self) -> &[char] {
        let best = self
            .spans()
            .min_by_key(|r| std::cmp::Reverse(r.len()))
            .unwrap_or(0..0);
        &self.text[best]
    }
}
#[test]
fn tied_max() {
    let t: Eertree = "abacdcd".chars().collect();
    assert_eq!(t.longest(), ['a', 'b', 'a']);
}

impl Eertree {
    /// Não considera a palavra vazia.
    pub fn contains(&self, word: &[char]) -> bool {
        let mut id = if word.len().is_multiple_of(2) { 1 } else { 0 };
        for i in (0..word.len().div_ceil(2)).rev() {
            if word[i] != word[word.len() - 1 - i] {
                return false;
            }
            let Some(&child) = self.nodes[id].edges.get(&word[i]) else {
                return false;
            };
            id = child;
        }
        id > 1
    }
}
#[test]
fn membership() {
    let t: Eertree = "abba".chars().collect();
    assert!(t.contains(&['b', 'b']));
    assert!(!t.contains(&['b', 'a']));
    assert!(!t.contains(&[]));
}

impl Eertree {
    pub fn suffix_lengths(&self) -> impl Iterator<Item = usize> + '_ {
        self.history.iter().map(|&id| self.nodes[id].len as usize)
    }
}
#[test]
fn previous_suffixes() {
    let t: Eertree = "abca".chars().collect();
    assert_eq!(t.suffix_lengths().collect::<Vec<_>>(), [1, 1, 1, 1]);
}

impl Eertree {
    /// Frequências na mesma ordem de spans, em tempo e espaço O(n).
    pub fn frequencies(&self) -> Vec<usize> {
        let mut counts = vec![0; self.nodes.len()];
        for &id in &self.history {
            counts[id] += 1
        }
        // Os destinos das ligações sempre precedem suas origens.
        for id in (2..self.nodes.len()).rev() {
            counts[self.nodes[id].link] += counts[id]
        }
        counts.drain(..2);
        counts
    }
}
#[test]
fn overlapping() {
    let t: Eertree = "aaaa".chars().collect();
    assert_eq!(t.frequencies(), [4, 3, 2, 1]);
}

impl Eertree {
    pub fn total_occurrences(&self) -> u128 {
        let mut depth = vec![0u128; self.nodes.len()];
        for i in 2..self.nodes.len() {
            depth[i] = 1 + depth[self.nodes[i].link]
        }
        self.history.iter().map(|&i| depth[i]).sum()
    }
}
#[test]
fn total() {
    let t: Eertree = "ababa".chars().collect();
    assert_eq!(t.total_occurrences(), 9);
}

impl Eertree {
    /// Comprimentos das bordas palindrômicas próprias e não vazias.
    pub fn borders(&self) -> impl Iterator<Item = usize> + '_ {
        self.suffixes()
            .map(<[char]>::len)
            .filter(|&n| n < self.text.len() && self.nodes[self.history[n - 1]].len as usize == n)
    }
}
#[test]
fn proper_borders() {
    let t: Eertree = "aaaa".chars().collect();
    assert_eq!(t.borders().collect::<Vec<_>>(), [3, 2, 1]);
}

impl Eertree {
    /// Devolve somente os caracteres que faltam à direita.
    pub fn completion(&self) -> impl Iterator<Item = char> + '_ {
        self.text[..self.text.len() - self.longest_suffix().len()]
            .iter()
            .rev()
            .copied()
    }
}
#[test]
fn complete() {
    let t: Eertree = "abcc".chars().collect();
    assert_eq!(t.completion().collect::<String>(), "ba");
}

impl Eertree {
    /// O(n²) no pior caso e O(n) de memória auxiliar.
    pub fn partition(&self) -> Vec<&[char]> {
        let mut dp = Vec::with_capacity(self.history.len() + 1);
        dp.push((0, 0));
        for (i, &last) in self.history.iter().enumerate() {
            let mut id = last;
            let mut best = (usize::MAX, 0);
            while id > 1 {
                let start = i + 1 - self.nodes[id].len as usize;
                best = best.min((dp[start].0 + 1, start));
                id = self.nodes[id].link;
            }
            dp.push(best);
        }
        let mut end = self.text.len();
        let mut parts = Vec::with_capacity(dp[end].0);
        while end > 0 {
            let start = dp[end].1;
            parts.push(&self.text[start..end]);
            end = start;
        }
        parts.reverse();
        parts
    }
}
#[test]
fn factors() {
    let t: Eertree = "aabcb".chars().collect();
    assert_eq!(
        t.partition().iter().map(|s| s.len()).collect::<Vec<_>>(),
        [2, 3]
    );
}

#[test]
fn exhaustive() {
    for n in 0..=8 {
        for mask in 0..1 << n {
            let x: Vec<_> = (0..n)
                .map(|i| if mask & (1 << i) == 0 { 'a' } else { 'b' })
                .collect();
            let tree: Eertree = x.iter().copied().collect();
            let mut freq = BTreeMap::new();
            let mut cuts: Vec<_> = (0..=n).collect();
            for j in 1..=n {
                for i in 0..j {
                    let w = &x[i..j];
                    if w.iter().eq(w.iter().rev()) {
                        *freq.entry(w).or_insert(0) += 1;
                        cuts[j] = cuts[j].min(1 + cuts[i]);
                    }
                }
            }
            assert_eq!(tree.partition().len(), cuts[n]);
            assert_eq!(
                tree.spans()
                    .map(|r| &x[r])
                    .zip(tree.frequencies())
                    .collect::<BTreeMap<_, _>>(),
                freq
            );
        }
    }
}

#[test]
fn deep_links() {
    let t: Eertree = std::iter::repeat_n('x', 10000).collect();
    assert_eq!(t.suffixes().count(), 10000);
    assert_eq!(t.total_occurrences(), 50005000);
}
