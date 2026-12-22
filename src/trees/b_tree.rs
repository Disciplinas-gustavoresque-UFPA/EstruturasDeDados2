use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::VecDeque;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem;
use std::ops::{Bound, RangeBounds};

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
    /// Cria uma B-Tree vazia com grau mínimo padrão ([`DEFAULT_MIN_DEGREE`]).
    ///
    /// Complexidade: `O(1)`.
    pub fn new() -> Self {
        Self::with_min_degree(DEFAULT_MIN_DEGREE)
    }

    /// Cria uma B-Tree vazia com grau mínimo explícito `t >= 2`.
    ///
    /// # Panics
    /// Entra em pânico se `min_degree < 2` ou se `2 * min_degree` causar overflow.
    ///
    /// Complexidade: `O(1)`.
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

    /// Retorna o grau mínimo `t` configurado na árvore.
    ///
    /// Complexidade: `O(1)`.
    pub fn min_degree(&self) -> usize {
        self.min_degree
    }

    /// Retorna o número de entradas armazenadas na árvore.
    ///
    /// Complexidade: `O(1)`.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore não contiver entradas.
    ///
    /// Complexidade: `O(1)`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna a altura da árvore (`0` se vazia, `1` para raiz folha).
    ///
    /// Complexidade: `O(log_t n)`.
    pub fn height(&self) -> usize {
        let mut h = 0;
        let mut current = self.root.as_ref();
        while let Some(node) = current {
            h += 1;
            current = node.children.first();
        }
        h
    }

    /// Remove todas as entradas da árvore, preservando o grau mínimo `t`.
    ///
    /// Complexidade: `O(n)`.
    pub fn clear(&mut self) {
        self.root = None;
        self.len = 0;
    }

    /// Busca o valor associado a `key`.
    ///
    /// Complexidade: `O(log n)` comparações (`O(log_t n)` nós visitados).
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

    /// Busca uma referência mutável para o valor associado a `key`.
    ///
    /// Complexidade: `O(log n)` comparações (`O(log_t n)` nós visitados).
    pub fn search_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.root.as_mut()?.search_mut(key)
    }

    /// Verifica se `key` está presente na árvore.
    ///
    /// Complexidade: `O(log n)` comparações.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.search(key).is_some()
    }

    /// Retorna o menor par `(&K, &V)` da árvore, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(log_t n)`.
    pub fn min(&self) -> Option<(&K, &V)> {
        let mut current = self.root.as_ref()?;
        while let Some(first_child) = current.children.first() {
            current = first_child;
        }
        current.entries.first().map(|e| (&e.key, &e.value))
    }

    /// Retorna o maior par `(&K, &V)` da árvore, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(log_t n)`.
    pub fn max(&self) -> Option<(&K, &V)> {
        let mut current = self.root.as_ref()?;
        while let Some(last_child) = current.children.last() {
            current = last_child;
        }
        current.entries.last().map(|e| (&e.key, &e.value))
    }

    /// Insere `(key, value)`, retornando o valor anterior se a chave já existir.
    ///
    /// Usa inserção proativa em passagem única (CLRS): nós cheios encontrados durante
    /// a descida são divididos preventivamente mesmo quando a chave já existe e será
    /// apenas atualizada, preservando todas as invariantes da B-Tree sem retrocesso.
    ///
    /// Complexidade: `O(t * log_t n)`.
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
    ///
    /// Usa remoção proativa em passagem única (CLRS): filhos com `t - 1` chaves no
    /// caminho de descida são rebalanceados (por empréstimo ou fusão) antes da entrada,
    /// podendo alterar a estrutura da árvore e reduzir a altura mesmo se `key` não existir.
    ///
    /// Complexidade: `O(t * log_t n)`.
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

    /// Retorna um iterador bidirecional em ordem crescente sobre `(&K, &V)`.
    ///
    /// Complexidade: `O(log_t n)` na criação, `O(n)` na travessia completa e `O(log_t n)` de pilha.
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self.root.as_ref(), self.len)
    }

    /// Retorna um iterador em ordem crescente sobre as entradas cujas chaves pertencem a `range`.
    ///
    /// Desce diretamente até o limite inferior sem percorrer subárvores anteriores e encerra
    /// assim que o limite superior é ultrapassado.
    ///
    /// # Panics
    /// Entra em pânico se o limite inicial for maior que o final, ou se ambos forem
    /// excluídos e iguais (ex.: `(Excluded(x), Excluded(x))`).
    ///
    /// Complexidade: `O(log n + k)` comparações, onde `k` é o número de entradas no intervalo.
    pub fn range<Q, R>(&self, range: R) -> Range<'_, K, V, R, Q>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        match (range.start_bound(), range.end_bound()) {
            (Bound::Included(s), Bound::Included(e))
            | (Bound::Included(s), Bound::Excluded(e))
            | (Bound::Excluded(s), Bound::Included(e))
                if s > e =>
            {
                panic!("limite inicial do intervalo não pode ser maior que o limite final");
            }
            (Bound::Excluded(s), Bound::Excluded(e)) if s >= e => {
                panic!("limite inicial excluído deve ser estritamente menor que o final excluído");
            }
            _ => {}
        }

        Range::new(self.root.as_ref(), range)
    }

    /// Retorna um iterador em ordem crescente sobre as chaves da árvore.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }

    /// Retorna um iterador sobre os valores na ordem crescente de suas chaves.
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

/// Iterador bidirecional em ordem crescente sobre referências `(&K, &V)` de uma [`BTree`].
pub struct Iter<'a, K, V> {
    front_stack: Vec<(&'a Node<K, V>, usize)>,
    back_stack: Vec<(&'a Node<K, V>, usize)>,
    remaining: usize,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn new(root: Option<&'a Node<K, V>>, len: usize) -> Self {
        let mut front_stack = Vec::new();
        let mut back_stack = Vec::new();
        Self::push_left_spine(&mut front_stack, root);
        Self::push_right_spine(&mut back_stack, root);
        Self {
            front_stack,
            back_stack,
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

    fn push_right_spine(
        stack: &mut Vec<(&'a Node<K, V>, usize)>,
        mut current: Option<&'a Node<K, V>>,
    ) {
        while let Some(node) = current {
            stack.push((node, node.entries.len()));
            current = node.children.last();
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some((node, idx)) = self.front_stack.last_mut() {
            if *idx < node.entries.len() {
                let entry = &node.entries[*idx];
                *idx += 1;
                let next_child_idx = *idx;
                let parent = *node;
                if !parent.is_leaf() {
                    let next_child = &parent.children[next_child_idx];
                    Self::push_left_spine(&mut self.front_stack, Some(next_child));
                }
                self.remaining -= 1;
                return Some((&entry.key, &entry.value));
            }
            self.front_stack.pop();
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<'a, K, V> DoubleEndedIterator for Iter<'a, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some((node, idx)) = self.back_stack.last_mut() {
            if *idx > 0 {
                *idx -= 1;
                let entry = &node.entries[*idx];
                let prev_child_idx = *idx;
                let parent = *node;
                if !parent.is_leaf() {
                    let prev_child = &parent.children[prev_child_idx];
                    Self::push_right_spine(&mut self.back_stack, Some(prev_child));
                }
                self.remaining -= 1;
                return Some((&entry.key, &entry.value));
            }
            self.back_stack.pop();
        }
        None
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

/// Iterador em ordem crescente sobre um subintervalo de chaves de uma [`BTree`].
pub struct Range<'a, K, V, R, Q: ?Sized> {
    stack: Vec<(&'a Node<K, V>, usize)>,
    range: R,
    _marker: PhantomData<&'a Q>,
}

impl<'a, K, V, R, Q> Range<'a, K, V, R, Q>
where
    K: Borrow<Q> + Ord,
    Q: Ord + ?Sized,
    R: RangeBounds<Q>,
{
    fn new(root: Option<&'a Node<K, V>>, range: R) -> Self {
        let mut stack = Vec::new();
        match range.start_bound() {
            Bound::Unbounded => Iter::push_left_spine(&mut stack, root),
            Bound::Included(lo) => {
                let mut current = root;
                while let Some(node) = current {
                    match node.entries.binary_search_by(|e| e.key.borrow().cmp(lo)) {
                        Ok(idx) => {
                            stack.push((node, idx));
                            break;
                        }
                        Err(idx) => {
                            if idx < node.entries.len() {
                                stack.push((node, idx));
                            }
                            current = if node.is_leaf() {
                                None
                            } else {
                                Some(&node.children[idx])
                            };
                        }
                    }
                }
            }
            Bound::Excluded(lo) => {
                let mut current = root;
                while let Some(node) = current {
                    match node.entries.binary_search_by(|e| e.key.borrow().cmp(lo)) {
                        Ok(idx) => {
                            if idx + 1 < node.entries.len() {
                                stack.push((node, idx + 1));
                            }
                            if !node.is_leaf() {
                                Iter::push_left_spine(&mut stack, Some(&node.children[idx + 1]));
                            }
                            break;
                        }
                        Err(idx) => {
                            if idx < node.entries.len() {
                                stack.push((node, idx));
                            }
                            current = if node.is_leaf() {
                                None
                            } else {
                                Some(&node.children[idx])
                            };
                        }
                    }
                }
            }
        }

        Self {
            stack,
            range,
            _marker: PhantomData,
        }
    }
}

impl<'a, K, V, R, Q> Iterator for Range<'a, K, V, R, Q>
where
    K: Borrow<Q> + Ord,
    Q: Ord + ?Sized,
    R: RangeBounds<Q>,
{
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((node, idx)) = self.stack.last_mut() {
            if *idx < node.entries.len() {
                let entry = &node.entries[*idx];
                let within_end = match self.range.end_bound() {
                    Bound::Unbounded => true,
                    Bound::Included(hi) => entry.key.borrow() <= hi,
                    Bound::Excluded(hi) => entry.key.borrow() < hi,
                };
                if !within_end {
                    self.stack.clear();
                    return None;
                }
                *idx += 1;
                let next_child_idx = *idx;
                let parent = *node;
                if !parent.is_leaf() {
                    Iter::push_left_spine(&mut self.stack, Some(&parent.children[next_child_idx]));
                }
                return Some((&entry.key, &entry.value));
            }
            self.stack.pop();
        }
        None
    }
}

impl<K, V, R, Q> FusedIterator for Range<'_, K, V, R, Q>
where
    K: Borrow<Q> + Ord,
    Q: Ord + ?Sized,
    R: RangeBounds<Q>,
{
}

struct IntoIterFrame<K, V> {
    entries: VecDeque<Entry<K, V>>,
    children: VecDeque<Node<K, V>>,
}

/// Iterador em ordem crescente por valor que consome uma [`BTree`].
pub struct IntoIter<K, V> {
    stack: Vec<IntoIterFrame<K, V>>,
    remaining: usize,
}

impl<K, V> IntoIter<K, V> {
    fn new(root: Option<Node<K, V>>, len: usize) -> Self {
        let mut iter = Self {
            stack: Vec::new(),
            remaining: len,
        };
        if let Some(node) = root {
            iter.push_left_spine(node);
        }
        iter
    }

    fn push_left_spine(&mut self, mut node: Node<K, V>) {
        loop {
            let entries = VecDeque::from(node.entries);
            let mut children = VecDeque::from(node.children);
            let next_child = children.pop_front();
            self.stack.push(IntoIterFrame { entries, children });
            match next_child {
                Some(child) => node = child,
                None => break,
            }
        }
    }
}

impl<K, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(frame) = self.stack.last_mut() {
            if let Some(entry) = frame.entries.pop_front() {
                let next_child = frame.children.pop_front();
                if frame.entries.is_empty() && frame.children.is_empty() {
                    self.stack.pop();
                }
                if let Some(child) = next_child {
                    self.push_left_spine(child);
                }
                self.remaining -= 1;
                return Some((entry.key, entry.value));
            }
            self.stack.pop();
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<K, V> ExactSizeIterator for IntoIter<K, V> {}

impl<K, V> FusedIterator for IntoIter<K, V> {}

impl<K, V> IntoIterator for BTree<K, V> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter::new(self.root, self.len)
    }
}

#[cfg(test)]
#[path = "b_tree_tests.rs"]
mod tests;
