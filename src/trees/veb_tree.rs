
//! Implementação didática de uma árvore de van Emde Boas (vEB Tree) em Rust.

/// Árvore de van Emde Boas para chaves em `0..universe`.
#[derive(Debug, Clone)]
pub struct VEBTree {
    universe: usize,
    min: Option<usize>,
    max: Option<usize>,
    summary: Option<Box<VEBTree>>,
    clusters: Vec<Option<Box<VEBTree>>>,
}

impl VEBTree {
    /// Cria uma árvore vEB para o universo `[0, universe)`.
    /// O universo é arredondado para a próxima potência de dois.
    pub fn new(universe: usize) -> Self {
        let u = universe.max(2).next_power_of_two();
        let num_clusters = if u <= 2 { 0 } else { Self::high_shift(u) };

        Self {
            universe: u,
            min: None,
            max: None,
            summary: None,
            clusters: vec![None; num_clusters],
        }
    }

    fn lower_sqrt(u: usize) -> usize {
        let k = u.trailing_zeros() as usize;
        1usize << (k / 2)
    }

    fn high_shift(u: usize) -> usize {
        let k = u.trailing_zeros() as usize;
        1usize << k.div_ceil(2)
    }

    fn high(&self, x: usize) -> usize {
        x / Self::lower_sqrt(self.universe)
    }

    fn low(&self, x: usize) -> usize {
        x % Self::lower_sqrt(self.universe)
    }

    fn index(&self, high: usize, low: usize) -> usize {
        high * Self::lower_sqrt(self.universe) + low
    }

    /// Retorna o menor elemento armazenado, se houver.
    pub fn min(&self) -> Option<usize> {
        self.min
    }

    /// Retorna o maior elemento armazenado, se houver.
    pub fn max(&self) -> Option<usize> {
        self.max
    }

    /// Verifica se `x` está presente na estrutura.
    pub fn contains(&self, x: usize) -> bool {
        if x >= self.universe {
            return false;
        }

        if self.min == Some(x) || self.max == Some(x) {
            return true;
        }

        if self.universe <= 2 {
            return false;
        }

        let h = self.high(x);

        self.clusters[h]
            .as_ref()
            .is_some_and(|c| c.contains(self.low(x)))
    }

    /// Insere `x` no universo da árvore.
    pub fn insert(&mut self, mut x: usize) {
        if x >= self.universe || self.contains(x) {
            return;
        }

        if self.min.is_none() {
            self.min = Some(x);
            self.max = Some(x);
            return;
        }

        if let Some(min_val) = self.min
            && x < min_val
        {
            std::mem::swap(&mut x, self.min.as_mut().unwrap());
        }

        if self.universe > 2 {
            let h = self.high(x);
            let l = self.low(x);
            let cluster_u = Self::lower_sqrt(self.universe);
            let summary_u = self.clusters.len();

            let cluster = self.clusters[h]
                .get_or_insert_with(|| Box::new(VEBTree::new(cluster_u)));

            if cluster.min().is_none() {
                let summary = self
                    .summary
                    .get_or_insert_with(|| Box::new(VEBTree::new(summary_u)));

                summary.insert(h);
                cluster.min = Some(l);
                cluster.max = Some(l);
            } else {
                cluster.insert(l);
            }
        }

        if self.max.is_none_or(|m| x > m) {
            self.max = Some(x);
        }
    }

    /// Retorna o menor elemento estritamente maior que `x`.
    pub fn successor(&self, x: usize) -> Option<usize> {
        if x >= self.universe {
            return None;
        }

        if self.universe <= 2 {
            if x == 0 && self.max == Some(1) {
                return Some(1);
            }
            return None;
        }

        if let Some(min_val) = self.min
            && x < min_val
        {
            return Some(min_val);
        }

        let h = self.high(x);
        let l = self.low(x);

        if let Some(max_low) = self.clusters[h].as_ref().and_then(|c| c.max())
            && l < max_low
        {
            let offset = self.clusters[h].as_ref()?.successor(l)?;
            return Some(self.index(h, offset));
        }

        let next_cluster = self.summary.as_ref()?.successor(h)?;
        let offset = self.clusters[next_cluster].as_ref()?.min()?;

        Some(self.index(next_cluster, offset))
    }

    /// Retorna o maior elemento estritamente menor que `x`.
    pub fn predecessor(&self, x: usize) -> Option<usize> {
        if x >= self.universe {
            return self.max;
        }

        if self.universe <= 2 {
            if x == 1 && self.min == Some(0) {
                return Some(0);
            }
            return None;
        }

        if let Some(max_val) = self.max
            && x > max_val
        {
            return Some(max_val);
        }

        let h = self.high(x);
        let l = self.low(x);

        if let Some(min_low) = self.clusters[h].as_ref().and_then(|c| c.min())
            && l > min_low
        {
            let offset = self.clusters[h].as_ref()?.predecessor(l)?;
            return Some(self.index(h, offset));
        }

        if let Some(prev_cluster) = self.summary.as_ref().and_then(|s| s.predecessor(h)) {
            let offset = self.clusters[prev_cluster].as_ref()?.max()?;
            return Some(self.index(prev_cluster, offset));
        }

        if let Some(min_val) = self.min
            && min_val < x
        {
            return Some(min_val);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_veb_basic_operations() {
        let mut veb = VEBTree::new(16);

        assert_eq!(veb.min(), None);
        assert_eq!(veb.max(), None);

        for x in [1, 4, 5, 7, 14] {
            veb.insert(x);
        }

        assert_eq!(veb.min(), Some(1));
        assert_eq!(veb.max(), Some(14));
        assert!(veb.contains(4));
        assert!(!veb.contains(6));

        assert_eq!(veb.successor(1), Some(4));
        assert_eq!(veb.successor(5), Some(7));
        assert_eq!(veb.successor(14), None);

        assert_eq!(veb.predecessor(7), Some(5));
        assert_eq!(veb.predecessor(4), Some(1));
        assert_eq!(veb.predecessor(1), None);
    }

    #[test]
    fn test_veb_duplicate_and_out_of_range() {
        let mut veb = VEBTree::new(16);

        veb.insert(5);
        veb.insert(5);
        veb.insert(20);

        assert_eq!(veb.min(), Some(5));
        assert_eq!(veb.max(), Some(5));
        assert!(veb.contains(5));
        assert!(!veb.contains(20));
    }

    #[test]
    fn test_veb_empty_and_out_of_range_queries() {
        let veb = VEBTree::new(16);

        assert_eq!(veb.successor(16), None);
        assert_eq!(veb.predecessor(16), None);
        assert_eq!(veb.successor(100), None);
        assert_eq!(veb.predecessor(100), None);
    }

    #[test]
    fn test_veb_universe_two() {
        let mut veb = VEBTree::new(2);

        veb.insert(0);
        veb.insert(1);

        assert_eq!(veb.min(), Some(0));
        assert_eq!(veb.max(), Some(1));
        assert_eq!(veb.successor(0), Some(1));
        assert_eq!(veb.successor(1), None);
        assert_eq!(veb.predecessor(1), Some(0));
        assert_eq!(veb.predecessor(0), None);
    }
}
