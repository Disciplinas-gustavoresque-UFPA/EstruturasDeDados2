//! Lista ligada desenrolada (*Unrolled Linked List*) com blocos contíguos em arena.

use std::collections::VecDeque;
use std::fmt;
use std::iter::FusedIterator;

/// Capacidade padrão de elementos por nó.
pub const DEFAULT_NODE_CAPACITY: usize = 16;

#[derive(Clone)]
struct Node<T> {
    elements: VecDeque<T>,
    prev: Option<usize>,
    next: Option<usize>,
}

/// Lista ligada desenrolada (*Unrolled Linked List*) com blocos contíguos em arena.
///
/// Cada nó armazena até `B = node_capacity` elementos em um `VecDeque<T>`, garantindo
/// operações `O(1)` amortizadas nas extremidades (`push_front`, `push_back`, `pop_front`,
/// `pop_back`) e localidade de cache durante a iteração.
///
/// Inserções nas extremidades criam um novo nó quando o bloco da ponta está cheio,
/// evitando divisões prematuras e mantendo ocupação máxima em construções sequenciais.
/// Inserções no meio dividem blocos cheios ao meio, e remoções mantêm todos os nós
/// internos com ao menos `floor(B / 2)` elementos por empréstimo ou fusão.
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
    /// Cria uma lista vazia com a capacidade padrão por nó ([`DEFAULT_NODE_CAPACITY`]).
    ///
    /// Complexidade: `O(1)`.
    pub fn new() -> Self {
        Self::with_node_capacity(DEFAULT_NODE_CAPACITY)
    }

    /// Cria uma lista vazia com capacidade explícita `node_capacity >= 2` por nó.
    ///
    /// # Panics
    /// Entra em pânico se `node_capacity < 2`.
    ///
    /// Complexidade: `O(1)`.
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

    /// Retorna a capacidade máxima `B` de elementos por nó.
    ///
    /// Complexidade: `O(1)`.
    pub fn node_capacity(&self) -> usize {
        self.node_capacity
    }

    /// Retorna a quantidade de nós ativos atualmente na lista.
    ///
    /// Complexidade: `O(1)`.
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// Retorna o número total de elementos armazenados na lista.
    ///
    /// Complexidade: `O(1)`.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a lista não contiver elementos.
    ///
    /// Complexidade: `O(1)`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Remove todos os elementos e nós da lista, preservando a capacidade configurada por nó.
    ///
    /// Complexidade: `O(n)`.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.free_slots.clear();
        self.head = None;
        self.tail = None;
        self.node_count = 0;
        self.len = 0;
    }

    /// Retorna uma referência ao primeiro elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)`.
    pub fn front(&self) -> Option<&T> {
        let head = self.head?;
        self.node(head).elements.front()
    }

    /// Retorna uma referência mutável ao primeiro elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)`.
    pub fn front_mut(&mut self) -> Option<&mut T> {
        let head = self.head?;
        self.node_mut(head).elements.front_mut()
    }

    /// Retorna uma referência ao último elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)`.
    pub fn back(&self) -> Option<&T> {
        let tail = self.tail?;
        self.node(tail).elements.back()
    }

    /// Retorna uma referência mutável ao último elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)`.
    pub fn back_mut(&mut self) -> Option<&mut T> {
        let tail = self.tail?;
        self.node_mut(tail).elements.back_mut()
    }

    /// Retorna uma referência ao elemento na posição `index`, ou `None` se fora dos limites.
    ///
    /// Complexidade: `O(n / B)`.
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        let (node_id, offset) = self.locate(index);
        self.node(node_id).elements.get(offset)
    }

    /// Retorna uma referência mutável ao elemento na posição `index`, ou `None` se fora dos limites.
    ///
    /// Complexidade: `O(n / B)`.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        let (node_id, offset) = self.locate(index);
        self.node_mut(node_id).elements.get_mut(offset)
    }

    /// Insere `value` no início da lista.
    ///
    /// Quando o primeiro nó está cheio, aloca um novo nó na cabeça em vez de dividir
    /// o bloco existente, mantendo ocupação ótima em inserções sequenciais pela frente.
    ///
    /// Complexidade: `O(1)` amortizado.
    pub fn push_front(&mut self, value: T) {
        match self.head {
            None => self.init_single_node(value),
            Some(head_id) => {
                if self.node(head_id).elements.len() == self.node_capacity {
                    let mut elements = VecDeque::with_capacity(self.node_capacity);
                    elements.push_front(value);
                    let new_head = self.alloc_node(elements, None, Some(head_id));
                    self.node_mut(head_id).prev = Some(new_head);
                    self.head = Some(new_head);
                } else {
                    self.node_mut(head_id).elements.push_front(value);
                }
                self.len += 1;
            }
        }
    }

    /// Insere `value` no final da lista.
    ///
    /// Quando o último nó está cheio, aloca um novo nó na cauda em vez de dividir
    /// o bloco existente, garantindo ocupação cheia nos blocos anteriores.
    ///
    /// Complexidade: `O(1)` amortizado.
    pub fn push_back(&mut self, value: T) {
        match self.tail {
            None => self.init_single_node(value),
            Some(tail_id) => {
                if self.node(tail_id).elements.len() == self.node_capacity {
                    let mut elements = VecDeque::with_capacity(self.node_capacity);
                    elements.push_back(value);
                    let new_tail = self.alloc_node(elements, Some(tail_id), None);
                    self.node_mut(tail_id).next = Some(new_tail);
                    self.tail = Some(new_tail);
                } else {
                    self.node_mut(tail_id).elements.push_back(value);
                }
                self.len += 1;
            }
        }
    }

    /// Insere `value` na posição `index`, dividindo o nó intermediário caso esteja cheio.
    ///
    /// # Panics
    /// Entra em pânico se `index > self.len()`.
    ///
    /// Complexidade: `O(1)` amortizado nas extremidades (`0` ou `len`), `O(n / B + B)` no meio.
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
            let mid = self.min_load();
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

    /// Remove e retorna o primeiro elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)` amortizado (pode fundir blocos com custo `O(B)` no pior caso).
    pub fn pop_front(&mut self) -> Option<T> {
        let head_id = self.head?;
        let value = self
            .node_mut(head_id)
            .elements
            .pop_front()
            .expect("nó ativo não pode estar vazio");
        self.len -= 1;
        self.rebalance_after_remove(head_id);
        Some(value)
    }

    /// Remove e retorna o último elemento da lista, ou `None` se estiver vazia.
    ///
    /// Complexidade: `O(1)` amortizado (pode fundir blocos com custo `O(B)` no pior caso).
    pub fn pop_back(&mut self) -> Option<T> {
        let tail_id = self.tail?;
        let value = self
            .node_mut(tail_id)
            .elements
            .pop_back()
            .expect("nó ativo não pode estar vazio");
        self.len -= 1;
        self.rebalance_after_remove(tail_id);
        Some(value)
    }

    /// Remove e retorna o elemento na posição `index`, ou `None` se fora dos limites.
    ///
    /// Complexidade: `O(1)` amortizado nas extremidades, `O(n / B + B)` no meio.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.len {
            return None;
        }
        if index == 0 {
            return self.pop_front();
        }
        if index + 1 == self.len {
            return self.pop_back();
        }

        let (node_id, offset) = self.locate(index);
        let value = self
            .node_mut(node_id)
            .elements
            .remove(offset)
            .expect("offset válido deve existir no nó");
        self.len -= 1;
        self.rebalance_after_remove(node_id);
        Some(value)
    }

    /// Retorna um iterador bidirecional sobre referências dos elementos em ordem.
    ///
    /// Complexidade: `O(1)` na criação e `O(n)` na travessia completa.
    pub fn iter(&self) -> Iter<'_, T> {
        let back_idx = self.tail.map_or(0, |id| self.node(id).elements.len());
        Iter {
            nodes: &self.nodes,
            front_node: self.head,
            front_idx: 0,
            back_node: self.tail,
            back_idx,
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
        let mut elements = VecDeque::with_capacity(self.node_capacity);
        elements.push_back(value);
        let id = self.alloc_node(elements, None, None);
        self.head = Some(id);
        self.tail = Some(id);
        self.len = 1;
    }

    fn alloc_node(
        &mut self,
        elements: VecDeque<T>,
        prev: Option<usize>,
        next: Option<usize>,
    ) -> usize {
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
        let mut right_elements = VecDeque::with_capacity(self.node_capacity);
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

    // Prioriza empréstimo O(1) de um vizinho acima da carga mínima antes de recorrer à fusão.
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
            let borrowed = self
                .node_mut(next_id)
                .elements
                .pop_front()
                .expect("vizinho seguinte deve ter elemento excedente");
            self.node_mut(node_id).elements.push_back(borrowed);
            return;
        }

        if let Some(prev_id) = prev_id
            && self.node(prev_id).elements.len() > min_load
        {
            let borrowed = self
                .node_mut(prev_id)
                .elements
                .pop_back()
                .expect("vizinho anterior deve ter elemento excedente");
            self.node_mut(node_id).elements.push_front(borrowed);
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

/// Iterador bidirecional sobre referências dos elementos de [`UnrolledLinkedList`] em ordem.
pub struct Iter<'a, T> {
    nodes: &'a [Option<Node<T>>],
    front_node: Option<usize>,
    front_idx: usize,
    back_node: Option<usize>,
    back_idx: usize,
    remaining: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some(node_id) = self.front_node {
            let node = self.nodes[node_id]
                .as_ref()
                .expect("nó ativo deve existir na arena");
            if self.front_idx < node.elements.len() {
                let item = &node.elements[self.front_idx];
                self.front_idx += 1;
                self.remaining -= 1;
                return Some(item);
            }
            self.front_node = node.next;
            self.front_idx = 0;
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<'a, T> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some(node_id) = self.back_node {
            let node = self.nodes[node_id]
                .as_ref()
                .expect("nó ativo deve existir na arena");
            if self.back_idx > 0 {
                self.back_idx -= 1;
                self.remaining -= 1;
                return Some(&node.elements[self.back_idx]);
            }
            self.back_node = node.prev;
            self.back_idx = self.back_node.map_or(0, |prev_id| {
                self.nodes[prev_id]
                    .as_ref()
                    .expect("nó ativo deve existir na arena")
                    .elements
                    .len()
            });
        }
        None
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

/// Iterador bidirecional por valor que consome uma [`UnrolledLinkedList`].
pub struct IntoIter<T> {
    nodes: Vec<Option<Node<T>>>,
    head: Option<usize>,
    tail: Option<usize>,
    remaining: usize,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some(node_id) = self.head {
            if let Some(item) = self.nodes[node_id]
                .as_mut()
                .expect("nó ativo deve existir na arena")
                .elements
                .pop_front()
            {
                self.remaining -= 1;
                return Some(item);
            }
            self.head = self.nodes[node_id].take().and_then(|n| n.next);
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        while let Some(node_id) = self.tail {
            if let Some(item) = self.nodes[node_id]
                .as_mut()
                .expect("nó ativo deve existir na arena")
                .elements
                .pop_back()
            {
                self.remaining -= 1;
                return Some(item);
            }
            self.tail = self.nodes[node_id].take().and_then(|n| n.prev);
        }
        None
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> FusedIterator for IntoIter<T> {}

impl<T> IntoIterator for UnrolledLinkedList<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            nodes: self.nodes,
            head: self.head,
            tail: self.tail,
            remaining: self.len,
        }
    }
}

#[cfg(test)]
#[path = "unrolled_linked_list_tests.rs"]
mod tests;
