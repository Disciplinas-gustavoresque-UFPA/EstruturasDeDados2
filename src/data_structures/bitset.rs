//! Conjunto de inteiros no intervalo 0..capacity.
//! Cada bloco de 64 bits guarda a presença de até 64 valores.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitSet {
    blocks: Vec<u64>,
    capacity: usize,
    len: usize,
}

impl BitSet {
    /// Cria um conjunto vazio. O limite superior é exclusivo.
    pub fn new(capacity: usize) -> Self {
        Self {
            blocks: vec![0; capacity.div_ceil(64)],
            capacity,
            len: 0,
        }
    }

    /// Número de elementos presentes.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    // O último bloco pode ter bits sobrando. Eles nunca devem ser usados.
    fn position(&self, value: usize) -> Option<(usize, u64)> {
        if value >= self.capacity {
            return None;
        }
        Some((value / 64, 1u64 << (value % 64)))
    }

    /// Retorna false para valores fora do intervalo.
    pub fn contains(&self, value: usize) -> bool {
        let Some((index, mask)) = self.position(value) else {
            return false;
        };
        self.blocks[index] & mask != 0
    }

    /// Retorna true somente se um novo elemento foi inserido.
    pub fn insert(&mut self, value: usize) -> bool {
        let Some((index, mask)) = self.position(value) else {
            return false;
        };
        if self.blocks[index] & mask != 0 {
            return false;
        }
        self.blocks[index] |= mask;
        self.len += 1;
        true
    }

    /// Retorna true somente se o elemento estava presente.
    pub fn remove(&mut self, value: usize) -> bool {
        let Some((index, mask)) = self.position(value) else {
            return false;
        };
        if self.blocks[index] & mask == 0 {
            return false;
        }
        self.blocks[index] &= !mask;
        self.len -= 1;
        true
    }

    /// Esvazia o conjunto mantendo a capacidade.
    pub fn clear(&mut self) {
        self.blocks.fill(0);
        self.len = 0;
    }

    // As operações percorrem os blocos uma única vez.
    fn combine(&self, other: &Self, op: impl Fn(u64, u64) -> u64) -> Option<Self> {
        if self.capacity != other.capacity {
            return None;
        }
        let mut result = Self::new(self.capacity);
        for i in 0..self.blocks.len() {
            let block = op(self.blocks[i], other.blocks[i]);
            result.blocks[i] = block;
            result.len += block.count_ones() as usize;
        }
        Some(result)
    }

    /// União. Retorna None se os limites forem diferentes.
    pub fn union(&self, other: &Self) -> Option<Self> {
        self.combine(other, |a, b| a | b)
    }

    /// Interseção. Retorna None se os limites forem diferentes.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        self.combine(other, |a, b| a & b)
    }

    /// Elementos de self ausentes em other. Requer limites iguais.
    pub fn difference(&self, other: &Self) -> Option<Self> {
        self.combine(other, |a, b| a & !b)
    }
}

#[cfg(test)]
mod tests {
    use super::BitSet;

    #[test]
    fn empty_universe() {
        let mut set = BitSet::new(0);
        assert!(!set.insert(0));
        assert!(!set.contains(0));
        assert!(!set.remove(0));
        set.clear();
        assert!(set.is_empty());
    }

    #[test]
    fn repeated_operations() {
        let mut set = BitSet::new(10);
        assert!(set.insert(5));
        assert!(!set.insert(5));
        assert_eq!(set.len(), 1);
        assert!(set.remove(5));
        assert!(!set.remove(5));
        assert!(set.is_empty());
    }

    #[test]
    fn block_boundaries() {
        let mut set = BitSet::new(129);
        for value in [0, 63, 64, 65, 127, 128] {
            assert!(set.insert(value));
        }
        for value in [129, 191, usize::MAX] {
            assert!(!set.insert(value));
            assert!(!set.contains(value));
            assert!(!set.remove(value));
        }
        assert!(set.remove(64));
        assert!(!set.contains(64));
        assert!(set.contains(63) && set.contains(65));
        assert_eq!(set.len(), 5);
    }

    #[test]
    fn fill_clear_and_reuse() {
        let mut set = BitSet::new(128);
        for i in 0..128 {
            assert!(set.insert(i));
        }
        assert_eq!(set.len(), 128);
        assert!(!set.insert(128));
        set.clear();
        assert!(set.is_empty());
        assert!((0..128).all(|i| !set.contains(i)));
        assert!(set.insert(127));
    }

    #[test]
    fn different_limits_in_the_same_block() {
        let a = BitSet::new(5);
        let b = BitSet::new(8);
        assert_eq!(a.union(&b), None);
        assert_eq!(a.intersection(&b), None);
        assert_eq!(a.difference(&b), None);
    }

    #[test]
    fn compare_with_btree_set() {
        use std::collections::BTreeSet;

        for limit in [0, 1, 63, 64, 65, 129, 1024] {
            let mut a = BitSet::new(limit);
            let mut b = BitSet::new(limit);
            let mut left = BTreeSet::new();
            let mut right = BTreeSet::new();
            for i in 0..limit {
                if i % 2 == 0 {
                    assert_eq!(a.insert(i), left.insert(i));
                }
                if i % 3 == 0 {
                    assert_eq!(b.insert(i), right.insert(i));
                }
            }
            for (actual, expected) in [
                (a.union(&b).unwrap(), &left | &right),
                (a.intersection(&b).unwrap(), &left & &right),
                (a.difference(&b).unwrap(), &left - &right),
                (b.difference(&a).unwrap(), &right - &left),
            ] {
                assert_eq!(actual.len(), expected.len());
                for i in 0..limit {
                    assert_eq!(actual.contains(i), expected.contains(&i));
                }
            }
        }
    }
}
