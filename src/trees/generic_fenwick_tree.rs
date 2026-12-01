use std::ops::{AddAssign, Sub};

pub struct GenericFenwickTree<T> {
    tree: Vec<T>,
}

impl<T> GenericFenwickTree<T> 
where T: Default + Copy + AddAssign + Sub<Output = T>,
{
    pub fn new(len: usize) -> Self {
        Self {
            tree: vec![T::default(); len + 1],
        }
    }

    pub fn len(&self) -> usize {
        self.tree.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lsb(i: usize) -> usize {
        i & i.wrapping_neg()
    }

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

    pub fn add(&mut self, idx: usize, delta: T) {
        let len = self.len();
        assert!(idx < len, "índice fora dos limites");
        
        let mut i = idx + 1;
        while i <= len {
            self.tree[i] += delta;
            i += Self::lsb(i)
        }
    }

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

    pub fn range_sum(&self, left: usize, right: usize) -> T {
        let len = self.len();
        assert!(left <= right && right < len, "intervalo fora dos limites");
    
        if left == 0 {
            self.prefix_sum(right)
        } else {
            self.prefix_sum(right) - self.prefix_sum(left - 1)
        }
    }

    pub fn get(&self, idx: usize) -> T {
        self.range_sum(idx, idx)
    }

    pub fn set(&mut self, idx: usize, value: T) {
        let current = self.get(idx);
        self.add(idx, value - current);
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