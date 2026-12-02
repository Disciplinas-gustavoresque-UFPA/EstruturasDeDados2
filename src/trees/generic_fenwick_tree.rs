//! Fenwick Tree (Binary Indexed Tree) genérica para somas de prefixo e de intervalo.

use std::ops::{AddAssign, Sub, SubAssign};

/// Estrutura de dados para consultas de soma de prefixo/intervalo e atualizações pontuais.
///
/// # Contrato do tipo `T`
/// - `T::default()` deve representar o **elemento neutro da adição** (zero aditivo).
/// - As operações de adição e subtração devem ser associativas e consistentes entre si.
pub struct GenericFenwickTree<T> {
    tree: Vec<T>,
}

impl<T> GenericFenwickTree<T>
where
    T: Default + Copy + PartialOrd + AddAssign + Sub<Output = T> + SubAssign,
{
    /// Cria uma árvore vazia com `len` elementos inicializados com `T::default()`.
    ///
    /// # Complexidade
    /// - Tempo: O(n)
    /// - Espaço: O(n)
    pub fn new(len: usize) -> Self {
        Self {
            tree: vec![T::default(); len + 1],
        }
    }

    /// Retorna a quantidade de elementos armazenados na estrutura.
    ///
    /// # Complexidade
    /// - Tempo: O(1)
    pub fn len(&self) -> usize {
        self.tree.len() - 1
    }

    /// Retorna `true` se a árvore não contiver elementos.
    ///
    /// # Complexidade
    /// - Tempo: O(1)
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lsb(i: usize) -> usize {
        i.isolate_lowest_one()
    }

    /// Constrói a Fenwick Tree a partir de um slice em tempo linear.
    ///
    /// # Complexidade
    /// - Tempo: $O(n)$
    /// - Espaço: $O(n)$
    pub fn from_slice(slice: &[T]) -> Self {
        let len = slice.len();
        let mut bit = Self::new(len);
        bit.tree[1..].copy_from_slice(slice);

        for i in 1..=len {
            let parent = i + Self::lsb(i);
            if parent <= len {
                let val = bit.tree[i];
                bit.tree[parent] += val;
            }
        }
        bit
    }

    /// Soma `delta` ao elemento no índice `idx` (*0-based*).
    ///
    /// # Panics
    /// Causa panic se `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: O(log n)
    pub fn add(&mut self, idx: usize, delta: T) {
        let len = self.len();
        assert!(idx < len, "índice fora dos limites");

        let mut i = idx + 1;
        while i <= len {
            self.tree[i] += delta;
            i += Self::lsb(i);
        }
    }

    /// Retorna a soma acumulativa do intervalo `[0, idx]` (inclusivo).
    ///
    /// # Panics
    /// Causa panic se `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: O(\log n)
    pub fn prefix_sum(&self, idx: usize) -> T {
        let len = self.len();
        assert!(idx < len, "índice fora dos limites");

        let mut sum = T::default();
        let mut i = idx + 1;

        while i > 0 {
            sum += self.tree[i];
            i -= Self::lsb(i);
        }

        sum
    }

    /// Retorna a soma do intervalo `[left, right]` (inclusivo em ambos os extremos).
    ///
    /// # Panics
    /// Causa panic se `left > right` ou `right >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: O(\log n)
    pub fn range_sum(&self, left: usize, right: usize) -> T {
        let len = self.len();
        assert!(left <= right && right < len, "intervalo fora dos limites");

        if left == 0 {
            self.prefix_sum(right)
        } else {
            self.prefix_sum(right) - self.prefix_sum(left - 1)
        }
    }

    /// Retorna o valor atual do elemento no índice `idx`.
    ///
    /// # Panics
    /// Causa panic se `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: O(\log n)
    pub fn get(&self, idx: usize) -> T {
        self.range_sum(idx, idx)
    }

    /// Substitui o valor do elemento no índice `idx` por `value`.
    ///
    /// Evita subtrações com resultado negativo comparando `value` e o valor atual,
    /// garantindo compatibilidade com tipos inteiros sem sinal (`u32`, `u64`, `usize`).
    ///
    /// # Panics
    /// Causa panic se `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: O(\log n)
    pub fn set(&mut self, idx: usize, value: T) {
        let current = self.get(idx);
        let len = self.len();
        let mut i = idx + 1;

        if value >= current {
            let diff = value - current;
            while i <= len {
                self.tree[i] += diff;
                i += Self::lsb(i);
            }
        } else {
            let diff = current - value;
            while i <= len {
                self.tree[i] -= diff;
                i += Self::lsb(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_and_empty() {
        let empty: GenericFenwickTree<i32> = GenericFenwickTree::new(0);
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());

        let tree: GenericFenwickTree<i32> = GenericFenwickTree::new(5);
        assert_eq!(tree.len(), 5);
        assert!(!tree.is_empty());
        for i in 0..5 {
            assert_eq!(tree.get(i), 0);
        }
    }

    #[test]
    fn test_from_slice_and_queries() {
        let data = [3, 2, -1, 6, 5, 4, -3, 3, 7, 2];
        let tree = GenericFenwickTree::from_slice(&data);

        assert_eq!(tree.len(), data.len());

        let mut expected_prefix = 0;
        for (i, &val) in data.iter().enumerate() {
            expected_prefix += val;
            assert_eq!(tree.prefix_sum(i), expected_prefix);
            assert_eq!(tree.get(i), val);
        }

        assert_eq!(tree.range_sum(0, 0), 3);
        assert_eq!(tree.range_sum(0, 3), 10);
        assert_eq!(tree.range_sum(2, 6), 11);
        assert_eq!(tree.range_sum(7, 9), 12);
    }

    #[test]
    fn test_add_and_set() {
        let mut tree = GenericFenwickTree::from_slice(&[10, 20, 30, 40, 50]);

        tree.add(2, 5);
        assert_eq!(tree.get(2), 35);
        assert_eq!(tree.prefix_sum(2), 65);
        assert_eq!(tree.range_sum(1, 3), 95);

        tree.add(0, -6);
        assert_eq!(tree.get(0), 4);
        assert_eq!(tree.prefix_sum(4), 149);

        tree.set(3, 100);
        assert_eq!(tree.get(3), 100);
        assert_eq!(tree.range_sum(3, 4), 150);
    }

    #[test]
    fn test_unsigned_set_decrease() {
        // Regressão: reduzir valores em tipos sem sinal não deve causar underflow em debug
        let mut tree = GenericFenwickTree::from_slice(&[10_u64, 20, 30]);
        tree.set(0, 5);
        assert_eq!(tree.get(0), 5);
        assert_eq!(tree.prefix_sum(1), 25);
        assert_eq!(tree.range_sum(0, 2), 55);

        tree.set(2, 30); // valor igual (diff = 0)
        assert_eq!(tree.get(2), 30);

        tree.set(1, 50); // aumento em tipo sem sinal
        assert_eq!(tree.get(1), 50);
        assert_eq!(tree.range_sum(0, 2), 85);
    }

    #[test]
    fn test_float_type() {
        let mut tree = GenericFenwickTree::from_slice(&[1.5, 2.5, 3.0]);
        tree.add(1, 0.5);
        assert!((tree.prefix_sum(2) - 7.5_f64).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_add_out_of_bounds() {
        let mut tree = GenericFenwickTree::new(3);
        tree.add(3, 10);
    }

    #[test]
    #[should_panic]
    fn test_prefix_sum_out_of_bounds() {
        let tree = GenericFenwickTree::from_slice(&[1, 2, 3]);
        tree.prefix_sum(3);
    }

    #[test]
    #[should_panic]
    fn test_range_sum_invalid_bounds() {
        let tree = GenericFenwickTree::from_slice(&[1, 2, 3]);
        tree.range_sum(2, 1);
    }
}
