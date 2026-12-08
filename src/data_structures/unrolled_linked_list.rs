use std::fmt;
use std::iter::FusedIterator;

/// Capacidade padrão de elementos por nó.
pub const DEFAULT_NODE_CAPACITY: usize = 16;

#[derive(Clone)]
struct Node<T> {
    elements: Vec<T>,
    prev: Option<usize>,
    next: Option<usize>,
}

/// Lista ligada desenrolada (*Unrolled Linked List*) com blocos contíguos em arena.
#[derive(Clone)]
pub struct UnrolledLinkedList<T> {
    nodes: Vec<Option<Node<T>>>,
    // Índices de nós liberados para reutilização sem crescer a arena indefinidamente.
    free_slots: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
    node_capacity: usize,
    node_count: usize,
    len: usize,
}

impl<T> Default for UnrolledLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> UnrolledLinkedList<T> {
    pub fn new() -> Self {
        Self::with_node_capacity(DEFAULT_NODE_CAPACITY)
    }

    /// Cria uma lista vazia com capacidade explícita `node_capacity >= 2` por nó.
    pub fn with_node_capacity(node_capacity: usize) -> Self {
        assert!(
            node_capacity >= 2,
            "a capacidade por nó deve ser pelo menos 2"
        );

        Self {
            nodes: Vec::new(),
            free_slots: Vec::new(),
            head: None,
            tail: None,
            node_capacity,
            node_count: 0,
            len: 0,
        }
    }

    pub fn node_capacity(&self) -> usize {
        self.node_capacity
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.free_slots.clear();
        self.head = None;
        self.tail = None;
        self.node_count = 0;
        self.len = 0;
    }

    pub fn front(&self) -> Option<&T> {
        let head = self.head?;
        self.node(head).elements.first()
    }

    pub fn front_mut(&mut self) -> Option<&mut T> {
        let head = self.head?;
        self.node_mut(head).elements.first_mut()
    }

    pub fn back(&self) -> Option<&T> {
        let tail = self.tail?;
        self.node(tail).elements.last()
    }

    pub fn back_mut(&mut self) -> Option<&mut T> {
        let tail = self.tail?;
        self.node_mut(tail).elements.last_mut()
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        let (node_id, offset) = self.locate(index);
        Some(&self.node(node_id).elements[offset])
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        let (node_id, offset) = self.locate(index);
        Some(&mut self.node_mut(node_id).elements[offset])
    }

    pub fn push_front(&mut self, value: T) {
        match self.head {
            None => self.init_single_node(value),
            Some(head_id) => {
                if self.node(head_id).elements.len() == self.node_capacity {
                    self.split_node(head_id);
                }
                self.node_mut(head_id).elements.insert(0, value);
                self.len += 1;
            }
        }
    }

    pub fn push_back(&mut self, value: T) {
        match self.tail {
            None => self.init_single_node(value),
            Some(tail_id) => {
                let target_id = if self.node(tail_id).elements.len() == self.node_capacity {
                    self.split_node(tail_id)
                } else {
                    tail_id
                };
                self.node_mut(target_id).elements.push(value);
                self.len += 1;
            }
        }
    }

    /// Insere `value` na posição `index`, dividindo o nó caso esteja cheio.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(
            index <= self.len,
            "índice {index} fora dos limites para tamanho {}",
            self.len
        );

        if index == 0 {
            self.push_front(value);
            return;
        }
        if index == self.len {
            self.push_back(value);
            return;
        }

        let (node_id, offset) = self.locate(index);
        if self.node(node_id).elements.len() == self.node_capacity {
            let mid = self.node_capacity / 2;
            let right_id = self.split_node(node_id);
            if offset <= mid {
                self.node_mut(node_id).elements.insert(offset, value);
            } else {
                self.node_mut(right_id).elements.insert(offset - mid, value);
            }
        } else {
            self.node_mut(node_id).elements.insert(offset, value);
        }
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let head_id = self.head?;
        let value = self.node_mut(head_id).elements.remove(0);
        self.len -= 1;
        self.rebalance_after_remove(head_id);
        Some(value)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        let tail_id = self.tail?;
        let value = self
            .node_mut(tail_id)
            .elements
            .pop()
            .expect("nó ativo não pode estar vazio");
        self.len -= 1;
        self.rebalance_after_remove(tail_id);
        Some(value)
    }

    /// Remove e retorna o elemento na posição `index`, ou `None` se fora dos limites.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.len {
            return None;
        }

        let (node_id, offset) = self.locate(index);
        let value = self.node_mut(node_id).elements.remove(offset);
        self.len -= 1;
        self.rebalance_after_remove(node_id);
        Some(value)
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            nodes: &self.nodes,
            current_node: self.head,
            current_idx: 0,
            remaining: self.len,
        }
    }

    #[inline]
    fn min_load(&self) -> usize {
        self.node_capacity / 2
    }

    #[inline]
    fn node(&self, id: usize) -> &Node<T> {
        self.nodes[id].as_ref().expect("índice de nó inválido")
    }

    #[inline]
    fn node_mut(&mut self, id: usize) -> &mut Node<T> {
        self.nodes[id].as_mut().expect("índice de nó inválido")
    }

    fn init_single_node(&mut self, value: T) {
        let mut elements = Vec::with_capacity(self.node_capacity);
        elements.push(value);
        let id = self.alloc_node(elements, None, None);
        self.head = Some(id);
        self.tail = Some(id);
        self.len = 1;
    }

    fn alloc_node(&mut self, elements: Vec<T>, prev: Option<usize>, next: Option<usize>) -> usize {
        let node = Node {
            elements,
            prev,
            next,
        };
        self.node_count += 1;
        if let Some(slot) = self.free_slots.pop() {
            self.nodes[slot] = Some(node);
            slot
        } else {
            let slot = self.nodes.len();
            self.nodes.push(Some(node));
            slot
        }
    }

    fn unlink_and_free(&mut self, node_id: usize) -> Node<T> {
        self.node_count -= 1;
        self.free_slots.push(node_id);
        let node = self.nodes[node_id]
            .take()
            .expect("nó a liberar deve existir");

        match node.prev {
            Some(prev_id) => self.node_mut(prev_id).next = node.next,
            None => self.head = node.next,
        }
        match node.next {
            Some(next_id) => self.node_mut(next_id).prev = node.prev,
            None => self.tail = node.prev,
        }
        node
    }

    // Percorre a partir de `head` ou `tail` conforme a metade onde `index` se encontra.
    fn locate(&self, index: usize) -> (usize, usize) {
        debug_assert!(index < self.len);

        if index < self.len / 2 {
            let mut remaining = index;
            let mut current = self.head.expect("lista não vazia deve ter head");
            loop {
                let node = self.node(current);
                if remaining < node.elements.len() {
                    return (current, remaining);
                }
                remaining -= node.elements.len();
                current = node.next.expect("índice válido deve encontrar nó");
            }
        } else {
            let mut from_end = self.len - index;
            let mut current = self.tail.expect("lista não vazia deve ter tail");
            loop {
                let node = self.node(current);
                let node_len = node.elements.len();
                if from_end <= node_len {
                    return (current, node_len - from_end);
                }
                from_end -= node_len;
                current = node.prev.expect("índice válido deve encontrar nó");
            }
        }
    }

    fn split_node(&mut self, node_id: usize) -> usize {
        let mid = self.min_load();
        let old_next = self.node(node_id).next;
        let mut right_elements = Vec::with_capacity(self.node_capacity);
        right_elements.extend(self.node_mut(node_id).elements.drain(mid..));

        let right_id = self.alloc_node(right_elements, Some(node_id), old_next);
        self.node_mut(node_id).next = Some(right_id);
        if let Some(next_id) = old_next {
            self.node_mut(next_id).prev = Some(right_id);
        } else {
            self.tail = Some(right_id);
        }
        right_id
    }

    // Prioriza empréstimo de um vizinho acima da carga mínima antes de recorrer à fusão.
    fn rebalance_after_remove(&mut self, node_id: usize) {
        let node_len = self.node(node_id).elements.len();
        if node_len == 0 {
            self.unlink_and_free(node_id);
            return;
        }

        let min_load = self.min_load();
        if node_len >= min_load {
            return;
        }

        let prev_id = self.node(node_id).prev;
        let next_id = self.node(node_id).next;

        if let Some(next_id) = next_id
            && self.node(next_id).elements.len() > min_load
        {
            let borrowed = self.node_mut(next_id).elements.remove(0);
            self.node_mut(node_id).elements.push(borrowed);
            return;
        }

        if let Some(prev_id) = prev_id
            && self.node(prev_id).elements.len() > min_load
        {
            let borrowed = self
                .node_mut(prev_id)
                .elements
                .pop()
                .expect("vizinho anterior deve ter elemento excedente");
            self.node_mut(node_id).elements.insert(0, borrowed);
            return;
        }

        if let Some(next_id) = next_id {
            let mut next_node = self.unlink_and_free(next_id);
            self.node_mut(node_id)
                .elements
                .append(&mut next_node.elements);
        } else if let Some(prev_id) = prev_id {
            let mut current_node = self.unlink_and_free(node_id);
            self.node_mut(prev_id)
                .elements
                .append(&mut current_node.elements);
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for UnrolledLinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq> PartialEq for UnrolledLinkedList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for UnrolledLinkedList<T> {}

impl<T> FromIterator<T> for UnrolledLinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = Self::new();
        list.extend(iter);
        list
    }
}

impl<T> Extend<T> for UnrolledLinkedList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.push_back(item);
        }
    }
}

/// Iterador sobre referências dos elementos de `UnrolledLinkedList` em ordem.
pub struct Iter<'a, T> {
    nodes: &'a [Option<Node<T>>],
    current_node: Option<usize>,
    current_idx: usize,
    remaining: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(node_id) = self.current_node {
            let node = self.nodes[node_id]
                .as_ref()
                .expect("nó ativo deve existir na arena");
            if self.current_idx < node.elements.len() {
                let item = &node.elements[self.current_idx];
                self.current_idx += 1;
                self.remaining -= 1;
                return Some(item);
            }
            self.current_node = node.next;
            self.current_idx = 0;
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<T> FusedIterator for Iter<'_, T> {}

impl<'a, T> IntoIterator for &'a UnrolledLinkedList<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
#[path = "unrolled_linked_list_tests.rs"]
mod tests;
