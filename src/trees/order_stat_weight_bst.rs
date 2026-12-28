//! Order-Statistic Weight-Balanced BST (BST balanceada por peso com rank/kth).
//!
//! | Operação      | Tempo (pior caso) | Espaço |
//! |---------------|-------------------|--------|
//! | `insert`      | O(log n)          | O(n)   |
//! | `remove`      | O(log n)          | O(n)   |
//! | `contains`    | O(log n)          | O(n)   |
//! | `kth(k)`      | O(log n)          | O(n)   |
//! | `rank(key)`   | O(log n)          | O(n)   |
//! | `range_count` | O(log n)          | O(n)   |
//!
//! O balanceamento segue os parâmetros de Hirai–Yamamoto `(delta, gamma) = (3, 2)`
//! sobre o peso dos nós (`size + 1`), o que mantém a altura em O(log n).
//! Assim, `insert` e `remove` têm profundidade de recursão O(log n).
//! A implementação de `Drop` libera os nós de forma iterativa.

use std::fmt::{Debug, Write};

const DEFAULT_RENDER_MAX_NODES: usize = 64;
/// Uma subárvore pode pesar no máximo `DELTA` vezes o peso da irmã.
const DELTA: usize = 3;
/// Usa-se rotação dupla quando o neto interno pesa pelo menos `GAMMA` vezes
/// o peso do neto externo.
const GAMMA: usize = 2;

#[derive(Debug)]
struct Node<K: Ord> {
    key: K,
    size: usize,
    left: Option<Box<Node<K>>>,
    right: Option<Box<Node<K>>>,
}

impl<K: Ord> Node<K> {
    fn new(key: K) -> Box<Self> {
        Box::new(Self {
            key,
            size: 1,
            left: None,
            right: None,
        })
    }
}

#[derive(Debug)]
pub struct OrderStatWeightBst<K: Ord> {
    root: Option<Box<Node<K>>>,
}

impl<K: Ord> Default for OrderStatWeightBst<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> OrderStatWeightBst<K> {
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn len(&self) -> usize {
        Self::node_size(self.root.as_deref())
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    #[inline]
    fn node_size(node: Option<&Node<K>>) -> usize {
        node.map_or(0, |n| n.size)
    }

    /// Peso de uma subárvore: seu tamanho mais um (logo, uma subárvore vazia pesa 1).
    #[inline]
    fn weight(node: Option<&Node<K>>) -> usize {
        Self::node_size(node) + 1
    }

    #[inline]
    fn refresh_size(node: &mut Node<K>) {
        node.size =
            1 + Self::node_size(node.left.as_deref()) + Self::node_size(node.right.as_deref());
    }

    pub fn contains(&self, key: &K) -> bool {
        let mut curr = self.root.as_deref();
        while let Some(node) = curr {
            match key.cmp(&node.key) {
                std::cmp::Ordering::Equal => return true,
                std::cmp::Ordering::Less => curr = node.left.as_deref(),
                std::cmp::Ordering::Greater => curr = node.right.as_deref(),
            }
        }
        false
    }

    /// Retorna o `k`-ésimo menor elemento (índice começando em 0).
    pub fn kth(&self, mut k: usize) -> Option<&K> {
        let mut curr = self.root.as_deref();
        while let Some(node) = curr {
            let left_sz = Self::node_size(node.left.as_deref());
            if k < left_sz {
                curr = node.left.as_deref();
            } else if k == left_sz {
                return Some(&node.key);
            } else {
                k -= left_sz + 1;
                curr = node.right.as_deref();
            }
        }
        None
    }

    /// Quantidade de chaves estritamente menores que `key`.
    pub fn rank(&self, key: &K) -> usize {
        let mut count = 0;
        let mut curr = self.root.as_deref();
        while let Some(node) = curr {
            if *key <= node.key {
                curr = node.left.as_deref();
            } else {
                count += Self::node_size(node.left.as_deref()) + 1;
                curr = node.right.as_deref();
            }
        }
        count
    }

    /// Quantidade de chaves no intervalo fechado `[low, high]`.
    pub fn range_count(&self, low: &K, high: &K) -> usize {
        if low > high {
            return 0;
        }
        let upper = self.rank(high) + usize::from(self.contains(high));
        upper.saturating_sub(self.rank(low))
    }

    fn rotate_right(mut y: Box<Node<K>>) -> Box<Node<K>> {
        let mut x = y.left.take().expect("rotate_right exige filho esquerdo");
        y.left = x.right.take();
        Self::refresh_size(&mut y);
        x.right = Some(y);
        Self::refresh_size(&mut x);
        x
    }

    fn rotate_left(mut x: Box<Node<K>>) -> Box<Node<K>> {
        let mut y = x.right.take().expect("rotate_left exige filho direito");
        x.right = y.left.take();
        Self::refresh_size(&mut x);
        y.left = Some(x);
        Self::refresh_size(&mut y);
        y
    }

    fn rebalance(mut node: Box<Node<K>>) -> Box<Node<K>> {
        Self::refresh_size(&mut node);
        let left_w = Self::weight(node.left.as_deref());
        let right_w = Self::weight(node.right.as_deref());

        if right_w > DELTA * left_w {
            if let Some(right) = node.right.as_deref() {
                let inner = Self::weight(right.left.as_deref());
                let outer = Self::weight(right.right.as_deref());
                if inner >= GAMMA * outer {
                    let r = node.right.take().expect("filho direito existe");
                    node.right = Some(Self::rotate_right(r));
                }
            }
            return Self::rotate_left(node);
        }

        if left_w > DELTA * right_w {
            if let Some(left) = node.left.as_deref() {
                let inner = Self::weight(left.right.as_deref());
                let outer = Self::weight(left.left.as_deref());
                if inner >= GAMMA * outer {
                    let l = node.left.take().expect("filho esquerdo existe");
                    node.left = Some(Self::rotate_left(l));
                }
            }
            return Self::rotate_right(node);
        }

        node
    }

    pub fn insert(&mut self, key: K) -> bool {
        let mut inserted = false;
        let current = self.root.take();
        self.root = Self::insert_node(current, key, &mut inserted);
        inserted
    }

    fn insert_node(
        node: Option<Box<Node<K>>>,
        key: K,
        inserted: &mut bool,
    ) -> Option<Box<Node<K>>> {
        let Some(mut curr) = node else {
            *inserted = true;
            return Some(Node::new(key));
        };
        match key.cmp(&curr.key) {
            std::cmp::Ordering::Equal => return Some(curr),
            std::cmp::Ordering::Less => {
                let left = curr.left.take();
                curr.left = Self::insert_node(left, key, inserted);
            }
            std::cmp::Ordering::Greater => {
                let right = curr.right.take();
                curr.right = Self::insert_node(right, key, inserted);
            }
        }
        if *inserted {
            Some(Self::rebalance(curr))
        } else {
            Some(curr)
        }
    }

    pub fn remove(&mut self, key: &K) -> bool {
        let mut removed = false;
        let current = self.root.take();
        self.root = Self::remove_node(current, key, &mut removed);
        removed
    }

    /// Destaca o menor nó da subárvore, rebalanceando o caminho na volta.
    /// Iterativo: uma pilha explícita substitui a recursão.
    fn take_min_node(node: Box<Node<K>>) -> (K, Option<Box<Node<K>>>) {
        let mut stack: Vec<Box<Node<K>>> = Vec::new();
        let mut curr = node;
        while let Some(left) = curr.left.take() {
            stack.push(curr);
            curr = left;
        }
        let min_key = curr.key;
        let mut rebuilt = curr.right.take();
        while let Some(mut parent) = stack.pop() {
            parent.left = rebuilt;
            rebuilt = Some(Self::rebalance(parent));
        }
        (min_key, rebuilt)
    }

    fn remove_node(
        node: Option<Box<Node<K>>>,
        key: &K,
        removed: &mut bool,
    ) -> Option<Box<Node<K>>> {
        let mut curr = node?;
        match key.cmp(&curr.key) {
            std::cmp::Ordering::Less => {
                let left = curr.left.take();
                curr.left = Self::remove_node(left, key, removed);
                if !*removed {
                    return Some(curr);
                }
                return Some(Self::rebalance(curr));
            }
            std::cmp::Ordering::Greater => {
                let right = curr.right.take();
                curr.right = Self::remove_node(right, key, removed);
                if !*removed {
                    return Some(curr);
                }
                return Some(Self::rebalance(curr));
            }
            std::cmp::Ordering::Equal => {}
        }
        *removed = true;
        match (curr.left.take(), curr.right.take()) {
            (None, None) => None,
            (Some(left), None) => Some(left),
            (None, Some(right)) => Some(right),
            (Some(left), Some(right)) => {
                let (successor_key, new_right) = Self::take_min_node(right);
                curr.key = successor_key;
                curr.left = Some(left);
                curr.right = new_right;
                Some(Self::rebalance(curr))
            }
        }
    }
}

impl<K: Ord + Debug> OrderStatWeightBst<K> {
    pub fn render(&self) -> String {
        self.render_with_limit(DEFAULT_RENDER_MAX_NODES)
    }

    pub fn render_with_limit(&self, max_nodes: usize) -> String {
        if self.root.is_none() {
            return "(vazia)\n".to_string();
        }
        if max_nodes == 0 {
            return "... (truncado)\n".to_string();
        }
        let mut out = String::new();
        let mut stack: Vec<(&Node<K>, usize, &str)> = Vec::new();
        let mut current = self.root.as_deref();
        let mut depth = 0;
        let mut tag = "root";
        let mut printed = 0;
        let mut truncated = false;

        loop {
            while let Some(node) = current {
                stack.push((node, depth, tag));
                current = node.right.as_deref();
                depth += 1;
                tag = "R";
            }
            let Some((node, node_depth, node_tag)) = stack.pop() else {
                break;
            };
            if printed >= max_nodes {
                truncated = true;
                break;
            }
            let _ = writeln!(
                out,
                "{}[{}] {:?} (sz={})",
                "    ".repeat(node_depth),
                node_tag,
                node.key,
                node.size
            );
            printed += 1;
            current = node.left.as_deref();
            depth = node_depth + 1;
            tag = "L";
        }
        if truncated {
            let _ = writeln!(out, "... (truncado após {max_nodes} nós)");
        }
        out
    }
}

impl<K: Ord> Drop for OrderStatWeightBst<K> {
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<K>>> = Vec::new();
        if let Some(root) = self.root.take() {
            stack.push(root);
        }
        while let Some(mut node) = stack.pop() {
            if let Some(left) = node.left.take() {
                stack.push(left);
            }
            if let Some(right) = node.right.take() {
                stack.push(right);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// Verifica a ordem da BST, os tamanhos armazenados e o invariante de
    /// balanceamento por peso em toda a árvore (de forma iterativa) e retorna a altura.
    fn check_invariants(tree: &OrderStatWeightBst<i32>) -> usize {
        let mut height = 0;
        let mut stack: Vec<(&Node<i32>, usize)> = Vec::new();
        if let Some(root) = tree.root.as_deref() {
            stack.push((root, 1));
        }
        while let Some((node, depth)) = stack.pop() {
            height = height.max(depth);
            let lw = OrderStatWeightBst::weight(node.left.as_deref());
            let rw = OrderStatWeightBst::weight(node.right.as_deref());
            assert_eq!(
                node.size,
                lw + rw - 1,
                "tamanho desatualizado na chave {}",
                node.key
            );
            assert!(
                lw <= DELTA * rw && rw <= DELTA * lw,
                "balanceamento por peso violado na chave {}: esquerda={lw}, direita={rw}",
                node.key
            );
            if let Some(l) = node.left.as_deref() {
                assert!(l.key < node.key, "ordem da BST violada em {}", node.key);
                stack.push((l, depth + 1));
            }
            if let Some(r) = node.right.as_deref() {
                assert!(r.key > node.key, "ordem da BST violada em {}", node.key);
                stack.push((r, depth + 1));
            }
        }
        height
    }

    /// Imprime um bloco de saída de uma só vez (um único `println!`), com
    /// cabeçalho de largura fixa, para que testes paralelos não misturem as linhas.
    fn bloco(titulo: &str, corpo: &str) {
        println!("\n{:=^64}\n{}", format!(" {titulo} "), corpo.trim_end());
    }

    /// Monta linhas `rótulo : valor` com os rótulos alinhados.
    fn resumo(campos: &[(&str, String)]) -> String {
        campos
            .iter()
            .map(|(rotulo, valor)| format!("  {rotulo:<22}: {valor}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn max_height(n: usize) -> usize {
        // Limite de altura para delta = 3: log_{4/3}(n + 1) + folga.
        (((n + 1) as f64).ln() / (4.0_f64 / 3.0).ln()).ceil() as usize + 2
    }

    #[test]
    fn order_stat_bst_queries_and_visual() {
        let mut tree = OrderStatWeightBst::new();
        assert!(tree.is_empty());
        assert_eq!(tree.render(), "(vazia)\n");
        for x in [40, 10, 30, 20, 50, 5, 25] {
            assert!(tree.insert(x));
        }
        assert!(!tree.insert(30), "duplicatas devem ser rejeitadas");
        bloco(
            "consultas: árvore após inserir 7 chaves",
            &tree.render_with_limit(10),
        );
        assert_eq!(tree.kth(0), Some(&5));
        assert_eq!(tree.kth(3), Some(&25));
        assert_eq!(tree.kth(7), None);
        assert_eq!(tree.rank(&25), 3);
        assert_eq!(tree.range_count(&10, &40), 5);
        assert_eq!(tree.range_count(&40, &10), 0);
        assert!(tree.remove(&25));
        assert!(!tree.remove(&25));
        assert_eq!(tree.range_count(&10, &40), 4);
        check_invariants(&tree);
        bloco("consultas: árvore após remover 25", &tree.render());
    }

    #[test]
    fn render_truncates() {
        let mut tree = OrderStatWeightBst::new();
        for x in 0..20 {
            tree.insert(x);
        }
        let out = tree.render_with_limit(5);
        assert_eq!(out.lines().count(), 6);
        assert!(out.contains("truncado após 5 nós"));
        assert_eq!(tree.render_with_limit(0), "... (truncado)\n");
    }

    #[test]
    fn ascending_scale_insert_5000() {
        let mut tree = OrderStatWeightBst::new();
        for x in 1..=5_000 {
            assert!(tree.insert(x));
        }
        assert_eq!(tree.len(), 5_000);
        assert_eq!(tree.kth(0), Some(&1));
        assert_eq!(tree.kth(4_999), Some(&5_000));
        assert_eq!(tree.rank(&2_500), 2_499);
        assert_eq!(tree.range_count(&1_000, &2_000), 1_001);
        check_invariants(&tree);
        let h = check_invariants(&tree);

        // Árvore pequena (1..=15, inserção crescente) para mostrar o formato
        // balanceado; a árvore de 5000 chaves seria larga demais para imprimir.
        let mut pequena = OrderStatWeightBst::new();
        for x in 1..=15 {
            pequena.insert(x);
        }
        bloco("escala 5000: forma da árvore (1..=15)", &pequena.render());
        bloco(
            "escala 5000: resumo",
            &resumo(&[
                ("chaves", tree.len().to_string()),
                ("altura", h.to_string()),
                ("limite de altura", max_height(tree.len()).to_string()),
            ]),
        );
    }

    #[test]
    fn stress_descending_100k() {
        let n = 100_000_i32;
        let mut tree = OrderStatWeightBst::new();
        for k in (0..n).rev() {
            assert!(tree.insert(k));
        }
        assert_eq!(tree.len(), n as usize);
        let h = check_invariants(&tree);
        assert!(h <= max_height(n as usize), "altura {h} grande demais");
        assert_eq!(tree.kth(0), Some(&0));
        assert_eq!(tree.kth(n as usize - 1), Some(&(n - 1)));
        assert_eq!(tree.rank(&50_000), 50_000);
        bloco(
            "escala decrescente 100k",
            &resumo(&[
                ("chaves", tree.len().to_string()),
                ("altura", h.to_string()),
                ("limite de altura", max_height(tree.len()).to_string()),
            ]),
        );
    }

    #[test]
    fn stress_ascending_100k_then_drain() {
        let n = 100_000_i32;
        let mut tree = OrderStatWeightBst::new();
        for k in 0..n {
            assert!(tree.insert(k));
        }
        let h = check_invariants(&tree);
        assert!(h <= max_height(n as usize), "altura {h} grande demais");
        for k in 0..n {
            assert!(tree.remove(&k));
            if k % 10_000 == 0 {
                check_invariants(&tree);
            }
        }
        assert!(tree.is_empty());
        bloco(
            "escala crescente 100k + esvaziar",
            &resumo(&[
                ("chaves inseridas", n.to_string()),
                ("altura ao inserir", h.to_string()),
                ("limite de altura", max_height(n as usize).to_string()),
                ("chaves após remover", tree.len().to_string()),
            ]),
        );
    }

    #[test]
    fn stress_pseudo_random_differential() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut tree = OrderStatWeightBst::new();
        let mut reference = BTreeSet::new();
        for i in 0..100_000_i32 {
            let key = (xorshift(&mut state) % 20_000) as i32;
            if i % 3 == 0 {
                assert_eq!(tree.remove(&key), reference.remove(&key));
            } else {
                assert_eq!(tree.insert(key), reference.insert(key));
            }
            assert_eq!(tree.len(), reference.len());
            if i % 5_000 == 0 {
                check_invariants(&tree);
                assert_eq!(tree.contains(&key), reference.contains(&key));
            }
        }
        let sorted: Vec<i32> = reference.iter().copied().collect();
        for (i, key) in sorted.iter().enumerate().step_by(97) {
            assert_eq!(tree.kth(i), Some(key));
            assert_eq!(tree.rank(key), i);
        }
        for _ in 0..2_000 {
            let a = (xorshift(&mut state) % 20_000) as i32;
            let b = (xorshift(&mut state) % 20_000) as i32;
            let expected = if a > b {
                0
            } else {
                reference.range(a..=b).count()
            };
            assert_eq!(tree.range_count(&a, &b), expected);
        }
        let h = check_invariants(&tree);
        bloco(
            "diferencial pseudoaleatório 100k",
            &resumo(&[
                ("operações", "100000".to_string()),
                ("chaves finais", tree.len().to_string()),
                ("altura", h.to_string()),
                ("limite de altura", max_height(tree.len()).to_string()),
            ]),
        );
    }
}
