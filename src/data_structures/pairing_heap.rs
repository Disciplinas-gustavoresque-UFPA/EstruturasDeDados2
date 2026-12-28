use std::fmt;
use std::iter::FusedIterator;

struct Node<T> {
    elem: T,
    // Representação filho-esquerdo / próximo-irmão para árvore multi-ramificada.
    child: Option<Box<Node<T>>>,
    sibling: Option<Box<Node<T>>>,
}

/// Fila de prioridade (min-heap) auto-ajustável baseada em Pairing Heap.
pub struct PairingHeap<T> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> PairingHeap<T> {
    /// Cria uma Pairing Heap vazia em tempo `O(1)`.
    #[must_use]
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna referência ao menor elemento sem removê-lo em tempo `O(1)`.
    #[must_use]
    pub fn find_min(&self) -> Option<&T> {
        self.root.as_deref().map(|node| &node.elem)
    }

    /// Alias de `find_min` em tempo `O(1)`.
    #[must_use]
    pub fn peek_min(&self) -> Option<&T> {
        self.find_min()
    }

    /// Remove todos os elementos da heap sem recursão em tempo `O(n)`.
    pub fn clear(&mut self) {
        let old = Self {
            root: self.root.take(),
            len: self.len,
        };
        self.len = 0;
        drop(old);
    }
}

impl<T: Ord> PairingHeap<T> {
    /// Insere um elemento na heap em tempo `O(1)`.
    pub fn insert(&mut self, elem: T) {
        let node = Box::new(Node {
            elem,
            child: None,
            sibling: None,
        });
        self.root = match self.root.take() {
            Some(root) => Some(merge_nodes(root, node)),
            None => Some(node),
        };
        self.len += 1;
    }

    /// Alias de `insert` em tempo `O(1)`.
    pub fn push(&mut self, elem: T) {
        self.insert(elem);
    }

    /// Funde `other` em `self` em tempo `O(1)`.
    pub fn merge(&mut self, mut other: Self) {
        let Some(other_root) = other.root.take() else {
            return;
        };
        let other_len = other.len;
        other.len = 0;

        self.root = match self.root.take() {
            Some(root) => Some(merge_nodes(root, other_root)),
            None => Some(other_root),
        };
        self.len += other_len;
    }

    /// Remove e retorna o menor elemento em tempo `O(log n)` amortizado.
    pub fn delete_min(&mut self) -> Option<T> {
        let mut root = self.root.take()?;
        let first_child = root.child.take();
        self.root = merge_pairs(first_child);
        self.len -= 1;
        Some(root.elem)
    }

    /// Alias de `delete_min` em tempo `O(log n)` amortizado.
    pub fn pop_min(&mut self) -> Option<T> {
        self.delete_min()
    }

    /// Drena todos os elementos em ordem crescente.
    #[must_use]
    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.len);
        while let Some(min) = self.delete_min() {
            result.push(min);
        }
        result
    }
}

/// Liga duas raízes isoladas tornando a maior primeiro filho da menor.
#[inline]
fn merge_nodes<T: Ord>(mut a: Box<Node<T>>, mut b: Box<Node<T>>) -> Box<Node<T>> {
    if a.elem <= b.elem {
        b.sibling = a.child.take();
        a.child = Some(b);
        a
    } else {
        a.sibling = b.child.take();
        b.child = Some(a);
        b
    }
}

/// Emparelhamento em duas passagens (esquerda->direita aos pares, depois direita->esquerda).
fn merge_pairs<T: Ord>(first_child: Option<Box<Node<T>>>) -> Option<Box<Node<T>>> {
    let mut cursor = first_child?;
    if cursor.sibling.is_none() {
        return Some(cursor);
    }

    let mut pairs = Vec::new();
    loop {
        let next = cursor.sibling.take();
        match next {
            Some(mut second) => {
                let rest = second.sibling.take();
                pairs.push(merge_nodes(cursor, second));
                match rest {
                    Some(node) => cursor = node,
                    None => break,
                }
            }
            None => {
                pairs.push(cursor);
                break;
            }
        }
    }

    let mut acc = pairs.pop()?;
    while let Some(tree) = pairs.pop() {
        acc = merge_nodes(acc, tree);
    }
    Some(acc)
}

impl<T> Default for PairingHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for PairingHeap<T> {
    // Desalocação iterativa para evitar stack overflow em listas extensas de filhos/irmãos.
    fn drop(&mut self) {
        let Some(root) = self.root.take() else {
            return;
        };
        let mut stack = vec![root];
        while let Some(mut node) = stack.pop() {
            if let Some(child) = node.child.take() {
                stack.push(child);
            }
            if let Some(sibling) = node.sibling.take() {
                stack.push(sibling);
            }
        }
    }
}

impl<T: Ord + Clone> Clone for PairingHeap<T> {
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        let Some(root) = self.root.as_deref() else {
            return cloned;
        };
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            cloned.insert(node.elem.clone());
            if let Some(sibling) = node.sibling.as_deref() {
                stack.push(sibling);
            }
            if let Some(child) = node.child.as_deref() {
                stack.push(child);
            }
        }
        cloned
    }
}

impl<T: fmt::Debug> fmt::Debug for PairingHeap<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        if let Some(root) = self.root.as_deref() {
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                list.entry(&node.elem);
                if let Some(sibling) = node.sibling.as_deref() {
                    stack.push(sibling);
                }
                if let Some(child) = node.child.as_deref() {
                    stack.push(child);
                }
            }
        }
        list.finish()
    }
}

impl<T: Ord> FromIterator<T> for PairingHeap<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut heap = Self::new();
        heap.extend(iter);
        heap
    }
}

impl<T: Ord> Extend<T> for PairingHeap<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(item);
        }
    }
}

/// Iterador que consome a [`PairingHeap`] produzindo elementos em ordem crescente.
pub struct IntoIter<T: Ord> {
    heap: PairingHeap<T>,
}

impl<T: Ord> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.heap.delete_min()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.heap.len(), Some(self.heap.len()))
    }
}

impl<T: Ord> ExactSizeIterator for IntoIter<T> {}
impl<T: Ord> FusedIterator for IntoIter<T> {}

impl<T: Ord> IntoIterator for PairingHeap<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { heap: self }
    }
}

#[cfg(test)]
#[path = "pairing_heap_tests.rs"]
mod tests;
