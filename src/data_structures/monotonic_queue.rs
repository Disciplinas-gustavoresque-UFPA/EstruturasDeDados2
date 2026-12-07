use std::collections::VecDeque;

/// Direção mantida pela fila monotônica.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonotonicOrder {
    Min,
    Max,
}

#[derive(Clone, Debug)]
struct Entry<T> {
    value: T,
    // Quantidade de elementos anteriores descartados antes desta entrada.
    discarded: usize,
}

/// Fila monotônica para acompanhamento de mínimo ou máximo em janela deslizante.
#[derive(Clone, Debug)]
pub struct MonotonicQueue<T: Ord> {
    deque: VecDeque<Entry<T>>,
    order: MonotonicOrder,
    len: usize,
}

impl<T: Ord> MonotonicQueue<T> {
    pub fn new(order: MonotonicOrder) -> Self {
        Self {
            deque: VecDeque::new(),
            order,
            len: 0,
        }
    }

    pub fn new_min() -> Self {
        Self::new(MonotonicOrder::Min)
    }

    pub fn new_max() -> Self {
        Self::new(MonotonicOrder::Max)
    }

    pub fn with_capacity(order: MonotonicOrder, capacity: usize) -> Self {
        Self {
            deque: VecDeque::with_capacity(capacity),
            order,
            len: 0,
        }
    }

    pub fn order(&self) -> MonotonicOrder {
        self.order
    }

    /// Retorna a quantidade lógica de elementos presentes na fila.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.deque.clear();
        self.len = 0;
    }

    /// Retorna referência ao menor (ou maior) elemento atual.
    pub fn peek(&self) -> Option<&T> {
        self.deque.front().map(|entry| &entry.value)
    }

    /// Alias de `peek` para consultar o extremo atual.
    pub fn extremum(&self) -> Option<&T> {
        self.peek()
    }

    /// Insere um elemento e descarta entradas anteriores dominadas por ele.
    pub fn push(&mut self, value: T) {
        let mut discarded = 0usize;
        while let Some(back) = self.deque.back() {
            if self.dominates(&value, &back.value) {
                discarded += back.discarded + 1;
                self.deque.pop_back();
            } else {
                break;
            }
        }
        self.deque.push_back(Entry { value, discarded });
        self.len += 1;
    }

    /// Remove o elemento mais antigo da fila. Retorna `false` se estiver vazia.
    pub fn pop(&mut self) -> bool {
        let Some(front) = self.deque.front_mut() else {
            return false;
        };
        if front.discarded > 0 {
            front.discarded -= 1;
        } else {
            self.deque.pop_front();
        }
        self.len -= 1;
        true
    }

    #[inline]
    fn dominates(&self, incoming: &T, existing: &T) -> bool {
        match self.order {
            MonotonicOrder::Min => incoming <= existing,
            MonotonicOrder::Max => incoming >= existing,
        }
    }
}

impl<T: Ord> Extend<T> for MonotonicQueue<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.push(item);
        }
    }
}

#[cfg(test)]
#[path = "monotonic_queue_tests.rs"]
mod tests;
