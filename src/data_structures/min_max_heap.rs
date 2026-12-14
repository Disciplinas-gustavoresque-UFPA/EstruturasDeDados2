use std::slice;

/// Fila de prioridade de dupla extremidade (acesso ao menor e ao maior elemento).
#[derive(Clone, Debug)]
pub struct MinMaxHeap<T: Ord> {
    data: Vec<T>,
}

impl<T: Ord> Default for MinMaxHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> MinMaxHeap<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.data.capacity()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// Retorna referência ao menor elemento.
    pub fn peek_min(&self) -> Option<&T> {
        self.data.first()
    }

    /// Retorna referência ao maior elemento.
    pub fn peek_max(&self) -> Option<&T> {
        self.max_index().map(|idx| &self.data[idx])
    }

    /// Insere um elemento mantendo a propriedade min-max.
    pub fn push(&mut self, value: T) {
        let idx = self.data.len();
        self.data.push(value);
        self.push_up(idx);
    }

    /// Remove e retorna o menor elemento.
    pub fn pop_min(&mut self) -> Option<T> {
        if self.data.is_empty() {
            return None;
        }
        let min = self.data.swap_remove(0);
        if !self.data.is_empty() {
            self.trickle_down_min(0);
        }
        Some(min)
    }

    /// Remove e retorna o maior elemento.
    pub fn pop_max(&mut self) -> Option<T> {
        let max_idx = self.max_index()?;
        let max = self.data.swap_remove(max_idx);
        // O elemento movido da última posição já é >= data[0], então basta descer.
        if max_idx < self.data.len() {
            self.trickle_down_max(max_idx);
        }
        Some(max)
    }

    /// Consome a heap e retorna o vetor interno.
    pub fn into_vec(self) -> Vec<T> {
        self.data
    }

    /// Consome a heap e retorna os elementos em ordem crescente.
    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut sorted = Vec::with_capacity(self.data.len());
        while let Some(min) = self.pop_min() {
            sorted.push(min);
        }
        sorted
    }

    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.data.iter()
    }

    #[inline]
    fn max_index(&self) -> Option<usize> {
        match self.data.len() {
            0 => None,
            1 => Some(0),
            2 => Some(1),
            _ => {
                if self.data[1] >= self.data[2] {
                    Some(1)
                } else {
                    Some(2)
                }
            }
        }
    }

    /// Níveis pares são min; níveis ímpares são max.
    #[inline]
    fn is_min_level(idx: usize) -> bool {
        ((idx + 1).ilog2() & 1) == 0
    }

    #[inline]
    fn parent(idx: usize) -> usize {
        (idx - 1) / 2
    }

    #[inline]
    fn grandparent(idx: usize) -> usize {
        (idx - 3) / 4
    }

    /// Reorganiza o vetor in-place de baixo para cima (Floyd).
    fn build(&mut self) {
        let len = self.data.len();
        if len <= 1 {
            return;
        }
        for i in (0..len / 2).rev() {
            self.trickle_down(i);
        }
    }

    fn push_up(&mut self, idx: usize) {
        if idx == 0 {
            return;
        }
        let parent = Self::parent(idx);
        if Self::is_min_level(idx) {
            if self.data[idx] > self.data[parent] {
                self.data.swap(idx, parent);
                self.push_up_max(parent);
            } else {
                self.push_up_min(idx);
            }
        } else if self.data[idx] < self.data[parent] {
            self.data.swap(idx, parent);
            self.push_up_min(parent);
        } else {
            self.push_up_max(idx);
        }
    }

    fn push_up_min(&mut self, mut idx: usize) {
        while idx >= 3 {
            let gp = Self::grandparent(idx);
            if self.data[idx] < self.data[gp] {
                self.data.swap(idx, gp);
                idx = gp;
            } else {
                break;
            }
        }
    }

    fn push_up_max(&mut self, mut idx: usize) {
        while idx >= 3 {
            let gp = Self::grandparent(idx);
            if self.data[idx] > self.data[gp] {
                self.data.swap(idx, gp);
                idx = gp;
            } else {
                break;
            }
        }
    }

    fn trickle_down(&mut self, idx: usize) {
        if Self::is_min_level(idx) {
            self.trickle_down_min(idx);
        } else {
            self.trickle_down_max(idx);
        }
    }

    /// Desce um nó em nível min comparando filhos e netos.
    fn trickle_down_min(&mut self, mut idx: usize) {
        let len = self.data.len();
        loop {
            let left = 2 * idx + 1;
            if left >= len {
                break;
            }

            let mut smallest = left;
            let right = left + 1;
            if right < len && self.data[right] < self.data[smallest] {
                smallest = right;
            }

            let first_gc = 2 * left + 1;
            let last_gc = len.min(first_gc.saturating_add(4));
            for gc in first_gc..last_gc {
                if self.data[gc] < self.data[smallest] {
                    smallest = gc;
                }
            }

            let is_grandchild = smallest > right;
            if is_grandchild {
                if self.data[smallest] < self.data[idx] {
                    self.data.swap(smallest, idx);
                    let parent = Self::parent(smallest);
                    if self.data[smallest] > self.data[parent] {
                        self.data.swap(smallest, parent);
                    }
                    idx = smallest;
                } else {
                    break;
                }
            } else {
                if self.data[smallest] < self.data[idx] {
                    self.data.swap(smallest, idx);
                }
                break;
            }
        }
    }

    /// Desce um nó em nível max comparando filhos e netos.
    fn trickle_down_max(&mut self, mut idx: usize) {
        let len = self.data.len();
        loop {
            let left = 2 * idx + 1;
            if left >= len {
                break;
            }

            let mut largest = left;
            let right = left + 1;
            if right < len && self.data[right] > self.data[largest] {
                largest = right;
            }

            let first_gc = 2 * left + 1;
            let last_gc = len.min(first_gc.saturating_add(4));
            for gc in first_gc..last_gc {
                if self.data[gc] > self.data[largest] {
                    largest = gc;
                }
            }

            let is_grandchild = largest > right;
            if is_grandchild {
                if self.data[largest] > self.data[idx] {
                    self.data.swap(largest, idx);
                    let parent = Self::parent(largest);
                    if self.data[largest] < self.data[parent] {
                        self.data.swap(largest, parent);
                    }
                    idx = largest;
                } else {
                    break;
                }
            } else {
                if self.data[largest] > self.data[idx] {
                    self.data.swap(largest, idx);
                }
                break;
            }
        }
    }
}

impl<T: Ord> From<Vec<T>> for MinMaxHeap<T> {
    fn from(data: Vec<T>) -> Self {
        let mut heap = Self { data };
        heap.build();
        heap
    }
}

impl<T: Ord> FromIterator<T> for MinMaxHeap<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<T>>())
    }
}

impl<T: Ord> Extend<T> for MinMaxHeap<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        if self.is_empty() {
            self.data.extend(iter);
            self.build();
        } else {
            let iter = iter.into_iter();
            let (lower, _) = iter.size_hint();
            self.data.reserve(lower);
            for item in iter {
                self.push(item);
            }
        }
    }
}

#[cfg(test)]
#[path = "min_max_heap_tests.rs"]
mod tests;
