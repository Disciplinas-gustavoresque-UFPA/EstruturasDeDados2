//! Árvore de Intervalos (*Interval Tree*) aumentada e balanceada por AVL.

use std::cmp::Ordering;
use std::fmt;
use std::iter::FusedIterator;
use std::mem;

/// Intervalo fechado `[low, high]`, garantindo a invariante `low <= high`.
///
/// A ordenação derivada compara lexicograficamente por `(low, high)`, usada como
/// chave primária na árvore binária de busca.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval<K> {
    low: K,
    high: K,
}

impl<K> Interval<K> {
    /// Retorna uma referência ao limite inferior (`low`).
    #[inline]
    pub fn low(&self) -> &K {
        &self.low
    }

    /// Retorna uma referência ao limite superior (`high`).
    #[inline]
    pub fn high(&self) -> &K {
        &self.high
    }
}

impl<K: Clone> Interval<K> {
    /// Cria um intervalo degenerado `[value, value]` representando um único ponto.
    pub fn point(value: K) -> Self {
        Self {
            low: value.clone(),
            high: value,
        }
    }
}

impl<K: Ord> Interval<K> {
    /// Cria um intervalo fechado `[low, high]`.
    ///
    /// # Panics
    /// Entra em pânico se `low > high`.
    pub fn new(low: K, high: K) -> Self {
        assert!(
            low <= high,
            "o limite inferior (low) não pode ser maior que o limite superior (high)"
        );
        Self { low, high }
    }

    /// Tenta criar um intervalo fechado `[low, high]`, retornando `None` se `low > high`.
    pub fn try_new(low: K, high: K) -> Option<Self> {
        (low <= high).then_some(Self { low, high })
    }

    /// Verifica se dois intervalos fechados se sobrepõem (`self.low <= other.high && other.low <= self.high`).
    #[inline]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.low <= other.high && other.low <= self.high
    }

    /// Verifica se `point` pertence ao intervalo fechado `[low, high]`.
    #[inline]
    pub fn contains_point(&self, point: &K) -> bool {
        &self.low <= point && point <= &self.high
    }
}

impl<K: fmt::Display> fmt::Display for Interval<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}]", self.low, self.high)
    }
}

#[derive(Clone, Debug)]
struct Node<K, V> {
    interval: Interval<K>,
    value: V,
    left: Option<usize>,
    right: Option<usize>,
    height: usize,
    // Índice na arena do nó com o maior `high` nesta subárvore (evita exigir `K: Clone`).
    max_high_node: usize,
}

/// Árvore de Intervalos (*Interval Tree*) balanceada por AVL com alocação em arena.
///
/// Armazena intervalos fechados `[low, high]` opcionalmente associados a valores `V`.
/// Cada nó mantém o maior limite superior (`max_high`) de sua subárvore, permitindo
/// podar subárvores inteiras durante consultas de sobreposição e pertinência de ponto.
///
/// # Gestão de memória da arena
/// Remoções movem os índices liberados para uma *free-list* interna para reutilização em `O(1)`,
/// sem reduzir automaticamente o tamanho da arena. Para compactar os nós ativos e devolver
/// capacidade não utilizada após grandes remoções (ou após [`IntervalTree::clear`]), utilize
/// [`IntervalTree::shrink_to_fit`]. O [`Clone`] já constrói uma cópia compacta contendo apenas
/// os nós ativos.
#[derive(Debug)]
pub struct IntervalTree<K, V = ()> {
    nodes: Vec<Option<Node<K, V>>>,
    // Índices liberados em remoções para reutilização sem crescimento ilimitado da arena.
    free_slots: Vec<usize>,
    root: Option<usize>,
    len: usize,
}

impl<K, V> Default for IntervalTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> IntervalTree<K, V> {
    /// Cria uma árvore de intervalos vazia.
    ///
    /// Complexidade: O(1) em tempo e espaço.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free_slots: Vec::new(),
            root: None,
            len: 0,
        }
    }

    /// Retorna o número de intervalos armazenados.
    ///
    /// Complexidade: O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore não contiver intervalos.
    ///
    /// Complexidade: O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna a altura atual da árvore (`0` se estiver vazia).
    ///
    /// Complexidade: O(1).
    pub fn height(&self) -> usize {
        self.subtree_height(self.root)
    }

    /// Remove todos os intervalos da árvore, mantendo a capacidade alocada para reutilização.
    ///
    /// Para liberar também a memória reservada pela arena, chame [`IntervalTree::shrink_to_fit`]
    /// em seguida.
    ///
    /// Complexidade: O(n).
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.free_slots.clear();
        self.root = None;
        self.len = 0;
    }

    /// Compacta os nós ativos da arena removendo slots livres e reduzindo a capacidade alocada.
    ///
    /// Preserva exatamente a estrutura AVL, as alturas e os metadados `max_high` sem exigir
    /// `K: Clone` nem `V: Clone`.
    ///
    /// Complexidade: O(capacidade utilizada na arena) em tempo e O(n) de espaço final.
    pub fn shrink_to_fit(&mut self) {
        if self.len == 0 {
            self.nodes.clear();
            self.nodes.shrink_to_fit();
            self.free_slots.clear();
            self.free_slots.shrink_to_fit();
            self.root = None;
            return;
        }

        if self.free_slots.is_empty() {
            self.nodes.shrink_to_fit();
            self.free_slots.shrink_to_fit();
            return;
        }

        let mut remap = vec![0usize; self.nodes.len()];
        let mut next_idx = 0usize;
        for (old_idx, slot) in self.nodes.iter().enumerate() {
            if slot.is_some() {
                remap[old_idx] = next_idx;
                next_idx += 1;
            }
        }
        debug_assert_eq!(next_idx, self.len);

        let mut compact_nodes = Vec::with_capacity(self.len);
        for mut node in self.nodes.drain(..).flatten() {
            node.left = node.left.map(|i| remap[i]);
            node.right = node.right.map(|i| remap[i]);
            node.max_high_node = remap[node.max_high_node];
            compact_nodes.push(Some(node));
        }

        self.root = self.root.map(|r| remap[r]);
        self.nodes = compact_nodes;
        self.free_slots.clear();
        self.free_slots.shrink_to_fit();
    }

    /// Retorna um iterador em ordem crescente de `(low, high)` sobre os pares `(&Interval<K>, &V)`.
    ///
    /// Complexidade: O(log n) na criação, O(n) na travessia completa e O(log n) de espaço auxiliar.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self)
    }

    #[inline]
    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx]
            .as_ref()
            .expect("índice inválido na arena da IntervalTree")
    }

    #[inline]
    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx]
            .as_mut()
            .expect("índice inválido na arena da IntervalTree")
    }

    #[inline]
    fn subtree_height(&self, idx: Option<usize>) -> usize {
        idx.map_or(0, |i| self.node(i).height)
    }

    #[inline]
    fn max_high(&self, idx: usize) -> &K {
        let max_idx = self.node(idx).max_high_node;
        &self.node(max_idx).interval.high
    }

    fn alloc_node(&mut self, interval: Interval<K>, value: V) -> usize {
        if let Some(idx) = self.free_slots.pop() {
            self.nodes[idx] = Some(Node {
                interval,
                value,
                left: None,
                right: None,
                height: 1,
                max_high_node: idx,
            });
            idx
        } else {
            let idx = self.nodes.len();
            self.nodes.push(Some(Node {
                interval,
                value,
                left: None,
                right: None,
                height: 1,
                max_high_node: idx,
            }));
            idx
        }
    }

    fn dealloc_node(&mut self, idx: usize) -> Node<K, V> {
        let node = self.nodes[idx]
            .take()
            .expect("tentativa de liberar slot já vazio na arena");
        self.free_slots.push(idx);
        node
    }
}

impl<K: Ord, V> IntervalTree<K, V> {
    /// Insere um intervalo associado a `value`, mantendo o balanceamento AVL e os metadados `max_high`.
    ///
    /// Se o intervalo exato `[low, high]` já existir, substitui o valor associado e retorna o antigo.
    ///
    /// Complexidade: O(log n) em tempo no pior caso e O(1) de espaço amortizado.
    pub fn insert(&mut self, interval: Interval<K>, value: V) -> Option<V> {
        let (new_root, replaced) = self.insert_at(self.root, interval, value);
        self.root = Some(new_root);
        if replaced.is_none() {
            self.len += 1;
        }
        replaced
    }

    /// Remove um intervalo exato `[low, high]`, retornando o valor associado se encontrado.
    ///
    /// Complexidade: O(log n) em tempo no pior caso.
    pub fn remove(&mut self, interval: &Interval<K>) -> Option<V> {
        let (new_root, removed) = self.remove_at(self.root, interval);
        self.root = new_root;
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    /// Retorna uma referência ao valor associado ao intervalo exato, se presente.
    ///
    /// Complexidade: O(log n) em tempo no pior caso.
    pub fn get(&self, interval: &Interval<K>) -> Option<&V> {
        let mut current = self.root;
        while let Some(idx) = current {
            let node = self.node(idx);
            match interval.cmp(&node.interval) {
                Ordering::Less => current = node.left,
                Ordering::Greater => current = node.right,
                Ordering::Equal => return Some(&node.value),
            }
        }
        None
    }

    /// Retorna uma referência mutável ao valor associado ao intervalo exato, se presente.
    ///
    /// Complexidade: O(log n) em tempo no pior caso.
    pub fn get_mut(&mut self, interval: &Interval<K>) -> Option<&mut V> {
        let mut current = self.root;
        while let Some(idx) = current {
            match interval.cmp(&self.node(idx).interval) {
                Ordering::Less => current = self.node(idx).left,
                Ordering::Greater => current = self.node(idx).right,
                Ordering::Equal => return Some(&mut self.node_mut(idx).value),
            }
        }
        None
    }

    /// Verifica se o intervalo exato `[low, high]` está armazenado na árvore.
    ///
    /// Complexidade: O(log n) em tempo no pior caso.
    pub fn contains(&self, interval: &Interval<K>) -> bool {
        self.get(interval).is_some()
    }

    /// Verifica se existe pelo menos um intervalo na árvore que se sobrepõe a `query`.
    ///
    /// Complexidade: O(log n) em tempo no pior caso (algoritmo CLRS *Interval-Search*).
    pub fn has_overlap(&self, query: &Interval<K>) -> bool {
        let mut current = self.root;
        while let Some(idx) = current {
            let node = self.node(idx);
            if node.interval.overlaps(query) {
                return true;
            }
            // Se a subárvore esquerda possui algum `high >= query.low`, uma sobreposição
            // certamente existe à esquerda ou não existe em nenhuma subárvore.
            if let Some(left) = node.left
                && *self.max_high(left) >= query.low
            {
                current = Some(left);
            } else {
                current = node.right;
            }
        }
        false
    }

    /// Retorna todos os intervalos armazenados que se sobrepõem a `query`, em ordem crescente.
    ///
    /// Complexidade: O(min(n, (k + 1) log n)) em tempo, onde `k` é a quantidade de intervalos
    /// retornados (O(log n) quando `k = 0`).
    pub fn find_overlapping(&self, query: &Interval<K>) -> Vec<(&Interval<K>, &V)> {
        let mut results = Vec::new();
        if let Some(root) = self.root
            && *self.max_high(root) >= query.low
        {
            self.collect_overlapping(root, &query.low, &query.high, &mut results);
        }
        results
    }

    /// Retorna todos os intervalos armazenados que contêm `point`, em ordem crescente.
    ///
    /// Complexidade: O(min(n, (k + 1) log n)) em tempo, onde `k` é a quantidade de intervalos
    /// retornados (O(log n) quando `k = 0`).
    pub fn find_containing_point(&self, point: &K) -> Vec<(&Interval<K>, &V)> {
        let mut results = Vec::new();
        if let Some(root) = self.root
            && self.max_high(root) >= point
        {
            // Um ponto `p` equivale à consulta de sobreposição com o intervalo degenerado `[p, p]`.
            self.collect_overlapping(root, point, point, &mut results);
        }
        results
    }

    fn collect_overlapping<'a>(
        &'a self,
        idx: usize,
        query_low: &K,
        query_high: &K,
        out: &mut Vec<(&'a Interval<K>, &'a V)>,
    ) {
        let node = self.node(idx);

        // Poda à esquerda: só desce se algum intervalo à esquerda alcançar `query_low`.
        if let Some(left) = node.left
            && self.max_high(left) >= query_low
        {
            self.collect_overlapping(left, query_low, query_high, out);
        }

        if &node.interval.low <= query_high && query_low <= &node.interval.high {
            out.push((&node.interval, &node.value));
        }

        // Poda à direita: todos os nós à direita têm `low >= node.interval.low`, então
        // `node.interval.low > query_high` descarta toda a subárvore direita.
        if let Some(right) = node.right
            && &node.interval.low <= query_high
            && self.max_high(right) >= query_low
        {
            self.collect_overlapping(right, query_low, query_high, out);
        }
    }

    fn insert_at(
        &mut self,
        current: Option<usize>,
        interval: Interval<K>,
        value: V,
    ) -> (usize, Option<V>) {
        let Some(idx) = current else {
            return (self.alloc_node(interval, value), None);
        };

        let cmp = interval.cmp(&self.node(idx).interval);
        let replaced = match cmp {
            Ordering::Less => {
                let left = self.node(idx).left;
                let (new_left, replaced) = self.insert_at(left, interval, value);
                self.node_mut(idx).left = Some(new_left);
                replaced
            }
            Ordering::Greater => {
                let right = self.node(idx).right;
                let (new_right, replaced) = self.insert_at(right, interval, value);
                self.node_mut(idx).right = Some(new_right);
                replaced
            }
            Ordering::Equal => {
                let old = mem::replace(&mut self.node_mut(idx).value, value);
                return (idx, Some(old));
            }
        };

        // Apenas inserções efetivas alteram altura ou `max_high`.
        if replaced.is_none() {
            (self.balance(idx), None)
        } else {
            (idx, replaced)
        }
    }

    fn remove_at(
        &mut self,
        current: Option<usize>,
        target: &Interval<K>,
    ) -> (Option<usize>, Option<V>) {
        let idx = match current {
            Some(idx) => idx,
            None => return (None, None),
        };

        match target.cmp(&self.node(idx).interval) {
            Ordering::Less => {
                let left = self.node(idx).left;
                let (new_left, removed) = self.remove_at(left, target);
                self.node_mut(idx).left = new_left;
                if removed.is_some() {
                    (Some(self.balance(idx)), removed)
                } else {
                    (Some(idx), None)
                }
            }
            Ordering::Greater => {
                let right = self.node(idx).right;
                let (new_right, removed) = self.remove_at(right, target);
                self.node_mut(idx).right = new_right;
                if removed.is_some() {
                    (Some(self.balance(idx)), removed)
                } else {
                    (Some(idx), None)
                }
            }
            Ordering::Equal => {
                let (left, right) = {
                    let node = self.node(idx);
                    (node.left, node.right)
                };
                let removed = self.dealloc_node(idx).value;

                let replacement = match (left, right) {
                    (None, None) => None,
                    (Some(child), None) | (None, Some(child)) => Some(child),
                    (Some(l), Some(r)) => {
                        // Substitui pelo sucessor em ordem (menor nó da subárvore direita),
                        // garantindo que `new_right` já retorne rebalanceada e atualizada.
                        let (new_right, succ) = self.detach_min(r);
                        let succ_node = self.node_mut(succ);
                        succ_node.left = Some(l);
                        succ_node.right = new_right;
                        Some(self.balance(succ))
                    }
                };
                (replacement, Some(removed))
            }
        }
    }

    /// Destaca o menor nó da subárvore `idx`, rebalanceando o caminho restante.
    fn detach_min(&mut self, idx: usize) -> (Option<usize>, usize) {
        match self.node(idx).left {
            Some(left) => {
                let (new_left, min_idx) = self.detach_min(left);
                self.node_mut(idx).left = new_left;
                (Some(self.balance(idx)), min_idx)
            }
            None => {
                let right = self.node(idx).right;
                let node = self.node_mut(idx);
                node.left = None;
                node.right = None;
                (right, idx)
            }
        }
    }

    /// Recalcula `height` e `max_high_node` de `idx` a partir de seus filhos imediatos.
    fn refresh(&mut self, idx: usize) {
        let (left, right) = {
            let node = self.node(idx);
            (node.left, node.right)
        };

        let height = 1 + self.subtree_height(left).max(self.subtree_height(right));

        let mut max_high_node = idx;
        if let Some(l) = left {
            let candidate = self.node(l).max_high_node;
            if self.node(candidate).interval.high > self.node(max_high_node).interval.high {
                max_high_node = candidate;
            }
        }
        if let Some(r) = right {
            let candidate = self.node(r).max_high_node;
            if self.node(candidate).interval.high > self.node(max_high_node).interval.high {
                max_high_node = candidate;
            }
        }

        let node = self.node_mut(idx);
        node.height = height;
        node.max_high_node = max_high_node;
    }

    /// Atualiza metadados e restaura o fator de balanceamento AVL (`|h(esq) - h(dir)| <= 1`).
    fn balance(&mut self, idx: usize) -> usize {
        self.refresh(idx);

        let (left, right) = {
            let node = self.node(idx);
            (node.left, node.right)
        };
        let left_h = self.subtree_height(left);
        let right_h = self.subtree_height(right);

        if left_h > right_h + 1 {
            let l = left.expect("subárvore esquerda ausente em desbalanceamento à esquerda");
            let l_node = self.node(l);
            // Caso Esquerda-Direita: rotaciona o filho esquerdo para alinhar a subárvore.
            if self.subtree_height(l_node.right) > self.subtree_height(l_node.left) {
                self.node_mut(idx).left = Some(self.rotate_left(l));
            }
            return self.rotate_right(idx);
        }

        if right_h > left_h + 1 {
            let r = right.expect("subárvore direita ausente em desbalanceamento à direita");
            let r_node = self.node(r);
            // Caso Direita-Esquerda: rotaciona o filho direito para alinhar a subárvore.
            if self.subtree_height(r_node.left) > self.subtree_height(r_node.right) {
                self.node_mut(idx).right = Some(self.rotate_right(r));
            }
            return self.rotate_left(idx);
        }

        idx
    }

    fn rotate_right(&mut self, y: usize) -> usize {
        let x = self
            .node(y)
            .left
            .expect("rotação à direita requer filho esquerdo");
        let moved_subtree = self.node(x).right;

        self.node_mut(y).left = moved_subtree;
        self.node_mut(x).right = Some(y);

        // Atualiza primeiro o antigo topo (`y`), que agora é filho de `x`.
        self.refresh(y);
        self.refresh(x);
        x
    }

    fn rotate_left(&mut self, x: usize) -> usize {
        let y = self
            .node(x)
            .right
            .expect("rotação à esquerda requer filho direito");
        let moved_subtree = self.node(y).left;

        self.node_mut(x).right = moved_subtree;
        self.node_mut(y).left = Some(x);

        // Atualiza primeiro o antigo topo (`x`), que agora é filho de `y`.
        self.refresh(x);
        self.refresh(y);
        y
    }
}

impl<K: Clone, V: Clone> IntervalTree<K, V> {
    // Clona recursivamente a subárvore em uma arena compacta sem copiar slots vazios.
    fn clone_subtree(
        &self,
        old_idx: usize,
        new_nodes: &mut Vec<Option<Node<K, V>>>,
    ) -> (usize, usize) {
        let old_node = self.node(old_idx);
        let left = old_node.left.map(|l| self.clone_subtree(l, new_nodes));
        let right = old_node.right.map(|r| self.clone_subtree(r, new_nodes));
        let new_idx = new_nodes.len();

        let new_max_high_node = if old_node.max_high_node == old_idx {
            new_idx
        } else if let (Some(old_l), Some((_, l_max_new))) = (old_node.left, left)
            && old_node.max_high_node == self.node(old_l).max_high_node
        {
            l_max_new
        } else if let Some((_, r_max_new)) = right {
            r_max_new
        } else {
            new_idx
        };

        new_nodes.push(Some(Node {
            interval: old_node.interval.clone(),
            value: old_node.value.clone(),
            left: left.map(|(idx, _)| idx),
            right: right.map(|(idx, _)| idx),
            height: old_node.height,
            max_high_node: new_max_high_node,
        }));

        (new_idx, new_max_high_node)
    }
}

impl<K: Clone, V: Clone> Clone for IntervalTree<K, V> {
    fn clone(&self) -> Self {
        let Some(root) = self.root else {
            return Self::new();
        };

        if self.free_slots.is_empty() {
            return Self {
                nodes: self.nodes.clone(),
                free_slots: Vec::new(),
                root: self.root,
                len: self.len,
            };
        }

        let mut new_nodes = Vec::with_capacity(self.len);
        let (new_root, _) = self.clone_subtree(root, &mut new_nodes);
        Self {
            nodes: new_nodes,
            free_slots: Vec::new(),
            root: Some(new_root),
            len: self.len,
        }
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for IntervalTree<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<K: Eq, V: Eq> Eq for IntervalTree<K, V> {}

/// Iterador em ordem crescente de `(low, high)` sobre os intervalos da `IntervalTree`.
pub struct Iter<'a, K, V> {
    tree: &'a IntervalTree<K, V>,
    stack: Vec<usize>,
    remaining: usize,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn new(tree: &'a IntervalTree<K, V>) -> Self {
        let mut iter = Self {
            tree,
            stack: Vec::with_capacity(tree.height()),
            remaining: tree.len,
        };
        iter.push_left_spine(tree.root);
        iter
    }

    fn push_left_spine(&mut self, mut current: Option<usize>) {
        while let Some(idx) = current {
            self.stack.push(idx);
            current = self.tree.node(idx).left;
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a Interval<K>, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.stack.pop()?;
        let node = self.tree.node(idx);
        self.push_left_spine(node.right);
        self.remaining -= 1;
        Some((&node.interval, &node.value))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

impl<K, V> FusedIterator for Iter<'_, K, V> {}

impl<'a, K, V> IntoIterator for &'a IntervalTree<K, V> {
    type Item = (&'a Interval<K>, &'a V);
    type IntoIter = Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
#[path = "interval_tree_tests.rs"]
mod tests;
