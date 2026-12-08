use std::borrow::Borrow;
use std::cmp::Ordering;
use std::iter::FusedIterator;
use std::mem;

/// Grau mínimo padrão (`t = 6`), até `11` chaves e `12` filhos por nó.
pub const DEFAULT_MIN_DEGREE: usize = 6;

#[derive(Clone, Debug)]
struct Entry<K, V> {
    key: K,
    value: V,
}

#[derive(Clone, Debug)]
struct Node<K, V> {
    entries: Vec<Entry<K, V>>,
    children: Vec<Node<K, V>>,
}

impl<K, V> Node<K, V> {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            children: Vec::new(),
        }
    }

    #[inline]
    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    #[inline]
    fn is_full(&self, min_degree: usize) -> bool {
        self.entries.len() == 2 * min_degree - 1
    }

    fn search_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q> + Ord,
        Q: Ord + ?Sized,
    {
        match self.entries.binary_search_by(|e| e.key.borrow().cmp(key)) {
            Ok(idx) => Some(&mut self.entries[idx].value),
            Err(idx) => {
                if self.is_leaf() {
                    None
                } else {
                    self.children[idx].search_mut(key)
                }
            }
        }
    }
}

/// B-Tree genérica de grau mínimo configurável (`t >= 2`) para pares chave-valor.
#[derive(Clone, Debug)]
pub struct BTree<K, V> {
    root: Option<Node<K, V>>,
    min_degree: usize,
    len: usize,
}

impl<K: Ord, V> Default for BTree<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord, V> BTree<K, V> {
    pub fn new() -> Self {
        Self::with_min_degree(DEFAULT_MIN_DEGREE)
    }

    /// Cria uma B-Tree vazia com grau mínimo explícito `t >= 2`.
    pub fn with_min_degree(min_degree: usize) -> Self {
        assert!(
            min_degree >= 2,
            "o grau mínimo (t) de uma B-Tree deve ser pelo menos 2"
        );
        assert!(
            min_degree.checked_mul(2).is_some(),
            "o grau mínimo (t) excede o limite suportado"
        );

        Self {
            root: None,
            min_degree,
            len: 0,
        }
    }

    pub fn min_degree(&self) -> usize {
        self.min_degree
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna a altura da árvore (`0` se vazia, `1` para raiz folha).
    pub fn height(&self) -> usize {
        let mut h = 0;
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            h += 1;
            current = node.children.first();
        }
        h
    }

    pub fn clear(&mut self) {
        self.root = None;
        self.len = 0;
    }

    pub fn search<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let mut current = self.root.as_ref()?;
        loop {
            match current
                .entries
                .binary_search_by(|e| e.key.borrow().cmp(key))
            {
                Ok(idx) => return Some(&current.entries[idx].value),
                Err(idx) => {
                    if current.is_leaf() {
                        return None;
                    }
                    current = &current.children[idx];
                }
            }
        }
    }

    pub fn search_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.root.as_mut()?.search_mut(key)
    }

    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.search(key).is_some()
    }

    pub fn min(&self) -> Option<(&K, &V)> {
        let mut current = self.root.as_ref()?;
        while let Some(first_child) = current.children.first() {
            current = first_child;
        }
        current.entries.first().map(|e| (&e.key, &e.value))
    }

    pub fn max(&self) -> Option<(&K, &V)> {
        let mut current = self.root.as_ref()?;
        while let Some(last_child) = current.children.last() {
            current = last_child;
        }
        current.entries.last().map(|e| (&e.key, &e.value))
    }

    /// Insere `(key, value)`, retornando o valor anterior se a chave já existir.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let min_degree = self.min_degree;

        if self.root.is_none() {
            let mut root = Node::new();
            root.entries.push(Entry { key, value });
            self.root = Some(root);
            self.len = 1;
            return None;
        }

        if self.root.as_ref().is_some_and(|r| r.is_full(min_degree)) {
            let old_root = self.root.take().expect("raiz presente ao dividir");
            let mut new_root = Node::new();
            new_root.children.push(old_root);
            Self::split_child(&mut new_root, 0, min_degree);
            self.root = Some(new_root);
        }

        let root = self.root.as_mut().expect("raiz presente após preparação");
        let previous = Self::insert_non_full(root, key, value, min_degree);
        if previous.is_none() {
            self.len += 1;
        }
        previous
    }

    /// Remove a entrada associada a `key`, retornando o valor removido se existir.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let min_degree = self.min_degree;
        let removed = {
            let root = self.root.as_mut()?;
            Self::remove_from_node(root, key, min_degree)
        };

        // Mesmo quando a chave não existe, fusões descendentes podem esvaziar a raiz.
        if let Some(root) = self.root.as_mut()
            && root.entries.is_empty()
        {
            self.root = if root.is_leaf() {
                None
            } else {
                Some(
                    root.children
                        .pop()
                        .expect("raiz interna vazia deve possuir exatamente um filho"),
                )
            };
        }

        if removed.is_some() {
            self.len -= 1;
        }

        removed
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.root.as_ref(), self.len)
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }

    fn split_child(parent: &mut Node<K, V>, child_idx: usize, min_degree: usize) {
        let child = &mut parent.children[child_idx];
        debug_assert!(child.is_full(min_degree));

        let right_entries = child.entries.split_off(min_degree);
        let median = child
            .entries
            .pop()
            .expect("nó cheio sempre possui entrada mediana");

        let right_children = if child.is_leaf() {
            Vec::new()
        } else {
            child.children.split_off(min_degree)
        };

        let right_node = Node {
            entries: right_entries,
            children: right_children,
        };

        parent.entries.insert(child_idx, median);
        parent.children.insert(child_idx + 1, right_node);
    }

    fn insert_non_full(
        mut node: &mut Node<K, V>,
        key: K,
        value: V,
        min_degree: usize,
    ) -> Option<V> {
        loop {
            match node.entries.binary_search_by(|e| e.key.cmp(&key)) {
                Ok(idx) => {
                    return Some(mem::replace(&mut node.entries[idx].value, value));
                }
                Err(mut idx) => {
                    if node.is_leaf() {
                        node.entries.insert(idx, Entry { key, value });
                        return None;
                    }

                    if node.children[idx].is_full(min_degree) {
                        Self::split_child(node, idx, min_degree);
                        match key.cmp(&node.entries[idx].key) {
                            Ordering::Equal => {
                                return Some(mem::replace(&mut node.entries[idx].value, value));
                            }
                            Ordering::Greater => idx += 1,
                            Ordering::Less => {}
                        }
                    }

                    node = &mut node.children[idx];
                }
            }
        }
    }

    fn remove_from_node<Q>(mut node: &mut Node<K, V>, key: &Q, min_degree: usize) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        loop {
            match node.entries.binary_search_by(|e| e.key.borrow().cmp(key)) {
                Ok(idx) => {
                    if node.is_leaf() {
                        return Some(node.entries.remove(idx).value);
                    }

                    if node.children[idx].entries.len() >= min_degree {
                        let predecessor = Self::remove_max(&mut node.children[idx], min_degree);
                        let old = mem::replace(&mut node.entries[idx], predecessor);
                        return Some(old.value);
                    }

                    if node.children[idx + 1].entries.len() >= min_degree {
                        let successor = Self::remove_min(&mut node.children[idx + 1], min_degree);
                        let old = mem::replace(&mut node.entries[idx], successor);
                        return Some(old.value);
                    }

                    // Ambos os filhos possuem t - 1 chaves: funde antes de descer.
                    Self::merge_children(node, idx);
                    node = &mut node.children[idx];
                }
                Err(idx) => {
                    if node.is_leaf() {
                        return None;
                    }

                    let target_idx = if node.children[idx].entries.len() == min_degree - 1 {
                        Self::rebalance_child(node, idx, min_degree)
                    } else {
                        idx
                    };

                    node = &mut node.children[target_idx];
                }
            }
        }
    }

    fn remove_max(mut node: &mut Node<K, V>, min_degree: usize) -> Entry<K, V> {
        loop {
            if node.is_leaf() {
                return node
                    .entries
                    .pop()
                    .expect("nó folha deve possuir ao menos uma entrada");
            }

            let last_idx = node.children.len() - 1;
            let target_idx = if node.children[last_idx].entries.len() == min_degree - 1 {
                Self::rebalance_child(node, last_idx, min_degree)
            } else {
                last_idx
            };

            node = &mut node.children[target_idx];
        }
    }

    fn remove_min(mut node: &mut Node<K, V>, min_degree: usize) -> Entry<K, V> {
        loop {
            if node.is_leaf() {
                return node.entries.remove(0);
            }

            let target_idx = if node.children[0].entries.len() == min_degree - 1 {
                Self::rebalance_child(node, 0, min_degree)
            } else {
                0
            };

            node = &mut node.children[target_idx];
        }
    }

    // Garante que o filho em `child_idx` tenha ao menos `t` chaves antes da descida.
    fn rebalance_child(parent: &mut Node<K, V>, child_idx: usize, min_degree: usize) -> usize {
        if child_idx > 0 && parent.children[child_idx - 1].entries.len() >= min_degree {
            Self::borrow_from_left(parent, child_idx);
            child_idx
        } else if child_idx + 1 < parent.children.len()
            && parent.children[child_idx + 1].entries.len() >= min_degree
        {
            Self::borrow_from_right(parent, child_idx);
            child_idx
        } else if child_idx + 1 < parent.children.len() {
            Self::merge_children(parent, child_idx);
            child_idx
        } else {
            Self::merge_children(parent, child_idx - 1);
            child_idx - 1
        }
    }

    fn borrow_from_left(parent: &mut Node<K, V>, child_idx: usize) {
        let (left_slice, right_slice) = parent.children.split_at_mut(child_idx);
        let left_sibling = &mut left_slice[child_idx - 1];
        let child = &mut right_slice[0];

        let borrowed_entry = left_sibling
            .entries
            .pop()
            .expect("irmão esquerdo deve possuir entrada excedente");
        let separator = mem::replace(&mut parent.entries[child_idx - 1], borrowed_entry);
        child.entries.insert(0, separator);

        if !left_sibling.is_leaf() {
            let borrowed_child = left_sibling
                .children
                .pop()
                .expect("irmão esquerdo interno deve possuir filho correspondente");
            child.children.insert(0, borrowed_child);
        }
    }

    fn borrow_from_right(parent: &mut Node<K, V>, child_idx: usize) {
        let (left_slice, right_slice) = parent.children.split_at_mut(child_idx + 1);
        let child = &mut left_slice[child_idx];
        let right_sibling = &mut right_slice[0];

        let borrowed_entry = right_sibling.entries.remove(0);
        let separator = mem::replace(&mut parent.entries[child_idx], borrowed_entry);
        child.entries.push(separator);

        if !right_sibling.is_leaf() {
            let borrowed_child = right_sibling.children.remove(0);
            child.children.push(borrowed_child);
        }
    }

    fn merge_children(parent: &mut Node<K, V>, idx: usize) {
        let separator = parent.entries.remove(idx);
        let mut right_sibling = parent.children.remove(idx + 1);
        let left_child = &mut parent.children[idx];

        left_child.entries.push(separator);
        left_child.entries.append(&mut right_sibling.entries);
        left_child.children.append(&mut right_sibling.children);
    }
}

impl<K: Ord + PartialEq, V: PartialEq> PartialEq for BTree<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<K: Ord + Eq, V: Eq> Eq for BTree<K, V> {}

impl<K: Ord, V> FromIterator<(K, V)> for BTree<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut tree = Self::new();
        for (k, v) in iter {
            tree.insert(k, v);
        }
        tree
    }
}

/// Iterador em ordem crescente sobre referências `(&K, &V)` de uma `BTree`.
pub struct Iter<'a, K, V> {
    stack: Vec<(&'a Node<K, V>, usize)>,
    remaining: usize,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn new(root: Option<&'a Node<K, V>>, len: usize) -> Self {
        let mut stack = Vec::new();
        Self::push_left_spine(&mut stack, root);
        Self {
            stack,
            remaining: len,
        }
    }

    fn push_left_spine(
        stack: &mut Vec<(&'a Node<K, V>, usize)>,
        mut current: Option<&'a Node<K, V>>,
    ) {
        while let Some(node) = current {
            stack.push((node, 0));
            current = node.children.first();
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((node, idx)) = self.stack.last_mut() {
            if *idx < node.entries.len() {
                let entry = &node.entries[*idx];
                *idx += 1;
                let next_child_idx = *idx;
                let parent = *node;
                if !parent.is_leaf() {
                    let next_child = &parent.children[next_child_idx];
                    Self::push_left_spine(&mut self.stack, Some(next_child));
                }
                self.remaining -= 1;
                return Some((&entry.key, &entry.value));
            }
            self.stack.pop();
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

impl<K, V> FusedIterator for Iter<'_, K, V> {}

impl<'a, K: Ord, V> IntoIterator for &'a BTree<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
#[path = "b_tree_tests.rs"]
mod tests;
