//! Wavelet Tree genérica para consultas de acesso, frequência e estatísticas de ordem em intervalos.

struct Node {
    /// `prefix_left[i]` armazena quantos elementos nos primeiros `i` itens deste nó
    /// pertencem à metade esquerda do alfabeto (`<= mid`).
    prefix_left: Vec<usize>,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Node {
    fn build(seq: &[usize], lo: usize, hi: usize) -> Option<Box<Self>> {
        if seq.is_empty() || lo == hi {
            return None;
        }

        let mid = lo + (hi - lo) / 2;
        let left_len = seq.iter().filter(|&&sym| sym <= mid).count();
        let mut prefix_left = Vec::with_capacity(seq.len() + 1);
        prefix_left.push(0);

        let mut left_seq = Vec::with_capacity(left_len);
        let mut right_seq = Vec::with_capacity(seq.len() - left_len);
        let mut count = 0;

        for &sym in seq {
            if sym <= mid {
                count += 1;
                left_seq.push(sym);
            } else {
                right_seq.push(sym);
            }
            prefix_left.push(count);
        }

        Some(Box::new(Self {
            prefix_left,
            left: Self::build(&left_seq, lo, mid),
            right: Self::build(&right_seq, mid + 1, hi),
        }))
    }
}

/// Wavelet Tree estática sobre um alfabeto comprimido de tamanho $\sigma$.
pub struct WaveletTree<T> {
    alphabet: Vec<T>,
    root: Option<Box<Node>>,
    len: usize,
}

impl<T: Ord + Clone> WaveletTree<T> {
    /// Constrói a Wavelet Tree a partir de um slice em tempo $O(n \log \sigma)$.
    pub fn from_slice(slice: &[T]) -> Self {
        let len = slice.len();
        if len == 0 {
            return Self {
                alphabet: Vec::new(),
                root: None,
                len: 0,
            };
        }

        let mut alphabet = slice.to_vec();
        alphabet.sort();
        alphabet.dedup();

        let compressed: Vec<usize> = slice
            .iter()
            .filter_map(|val| alphabet.binary_search(val).ok())
            .collect();

        let sigma = alphabet.len();
        let root = Node::build(&compressed, 0, sigma - 1);

        Self {
            alphabet,
            root,
            len,
        }
    }

    /// Retorna a quantidade de elementos armazenados na sequência.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore estiver vazia.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna uma referência ao elemento na posição original `idx` (*0-based*).
    ///
    /// # Panics
    /// Entra em *panic* se `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: $O(\log \sigma)$
    pub fn access(&self, mut idx: usize) -> &T {
        assert!(
            idx < self.len,
            "índice {idx} fora dos limites para tamanho {}",
            self.len
        );

        let mut curr = self.root.as_deref();
        let mut lo = 0;
        let mut hi = self.alphabet.len() - 1;

        while lo < hi {
            let Some(node) = curr else {
                break;
            };
            let mid = lo + (hi - lo) / 2;
            let left_before = node.prefix_left[idx];

            if node.prefix_left[idx + 1] > left_before {
                idx = left_before;
                hi = mid;
                curr = node.left.as_deref();
            } else {
                idx -= left_before;
                lo = mid + 1;
                curr = node.right.as_deref();
            }
        }

        &self.alphabet[lo]
    }

    /// Conta quantas vezes `val` ocorre no prefixo inclusivo `[0, idx]`.
    ///
    /// Retorna `0` se a árvore estiver vazia ou se `val` não pertencer ao alfabeto.
    ///
    /// # Panics
    /// Entra em *panic* se a árvore não estiver vazia e `idx >= self.len()`.
    ///
    /// # Complexidade
    /// - Tempo: $O(\log \sigma)$
    pub fn rank(&self, val: &T, idx: usize) -> usize {
        if self.is_empty() {
            return 0;
        }
        assert!(
            idx < self.len,
            "índice {idx} fora dos limites para tamanho {}",
            self.len
        );

        let Ok(sym) = self.alphabet.binary_search(val) else {
            return 0;
        };

        let mut count = idx + 1;
        let mut curr = self.root.as_deref();
        let mut lo = 0;
        let mut hi = self.alphabet.len() - 1;

        while lo < hi && count > 0 {
            let Some(node) = curr else {
                break;
            };
            let mid = lo + (hi - lo) / 2;

            if sym <= mid {
                count = node.prefix_left[count];
                hi = mid;
                curr = node.left.as_deref();
            } else {
                count -= node.prefix_left[count];
                lo = mid + 1;
                curr = node.right.as_deref();
            }
        }

        count
    }

    /// Retorna o `k`-ésimo menor elemento (*1-based*) no intervalo inclusivo `[left, right]`.
    ///
    /// # Panics
    /// Entra em *panic* se `left > right`, `right >= self.len()`, `k == 0` ou `k > right - left + 1`.
    ///
    /// # Complexidade
    /// - Tempo: $O(\log \sigma)$
    pub fn kth_smallest(&self, mut left: usize, mut right: usize, mut k: usize) -> &T {
        assert!(
            !self.is_empty() && left <= right && right < self.len,
            "intervalo [{left}, {right}] inválido para tamanho {}",
            self.len
        );
        let range_len = right - left + 1;
        assert!(
            k >= 1 && k <= range_len,
            "k = {k} fora dos limites [1, {range_len}]"
        );

        let mut curr = self.root.as_deref();
        let mut lo = 0;
        let mut hi = self.alphabet.len() - 1;

        while lo < hi {
            let Some(node) = curr else {
                break;
            };
            let mid = lo + (hi - lo) / 2;
            let left_before = node.prefix_left[left];
            let left_until = node.prefix_left[right + 1];
            let in_left = left_until - left_before;

            if k <= in_left {
                left = left_before;
                right = left_until - 1;
                hi = mid;
                curr = node.left.as_deref();
            } else {
                k -= in_left;
                left -= left_before;
                right = (right + 1 - left_until) - 1;
                lo = mid + 1;
                curr = node.right.as_deref();
            }
        }

        &self.alphabet[lo]
    }

    /// Conta quantos elementos no intervalo de índices inclusivo `[left, right]`
    /// possuem valor dentro de `[min_val, max_val]`.
    ///
    /// # Complexidade
    /// - Tempo: $O(\log \sigma)$
    pub fn range_count(&self, left: usize, right: usize, min_val: &T, max_val: &T) -> usize {
        if self.is_empty() || left > right || right >= self.len || min_val > max_val {
            return 0;
        }

        // Primeiro símbolo >= min_val
        let q_lo = self.alphabet.partition_point(|x| x < min_val);
        // Primeiro símbolo > max_val (exclusivo)
        let q_hi_excl = self.alphabet.partition_point(|x| x <= max_val);

        if q_lo >= q_hi_excl {
            return 0;
        }

        let q_hi = q_hi_excl - 1;
        let sigma = self.alphabet.len();
        Self::range_count_rec(
            self.root.as_deref(),
            left,
            right + 1,
            0,
            sigma - 1,
            q_lo,
            q_hi,
        )
    }

    fn range_count_rec(
        node: Option<&Node>,
        l: usize,
        r_excl: usize,
        lo: usize,
        hi: usize,
        q_lo: usize,
        q_hi: usize,
    ) -> usize {
        if l >= r_excl || hi < q_lo || lo > q_hi {
            return 0;
        }
        if q_lo <= lo && hi <= q_hi {
            return r_excl - l;
        }

        let Some(n) = node else {
            return 0;
        };
        let mid = lo + (hi - lo) / 2;
        let left_l = n.prefix_left[l];
        let left_r = n.prefix_left[r_excl];

        let left_count =
            Self::range_count_rec(n.left.as_deref(), left_l, left_r, lo, mid, q_lo, q_hi);
        let right_count = Self::range_count_rec(
            n.right.as_deref(),
            l - left_l,
            r_excl - left_r,
            mid + 1,
            hi,
            q_lo,
            q_hi,
        );

        left_count + right_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_and_empty() {
        let empty: WaveletTree<i32> = WaveletTree::from_slice(&[]);
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());

        let wt = WaveletTree::from_slice(&[5, 1, 5, 3, 2]);
        assert_eq!(wt.len(), 5);
        assert!(!wt.is_empty());
        assert_eq!(wt.alphabet, vec![1, 2, 3, 5]);
    }

    #[test]
    fn test_access_and_rank() {
        let data = vec![5, 1, 5, 3, 2, 5, 1];
        let wt = WaveletTree::from_slice(&data);

        for (i, expected) in data.iter().enumerate() {
            assert_eq!(wt.access(i), expected);
        }

        assert_eq!(wt.rank(&5, 0), 1);
        assert_eq!(wt.rank(&5, 2), 2);
        assert_eq!(wt.rank(&5, 6), 3);
        assert_eq!(wt.rank(&1, 6), 2);
        assert_eq!(wt.rank(&3, 2), 0);
        assert_eq!(wt.rank(&3, 3), 1);
        assert_eq!(wt.rank(&99, 6), 0);
    }

    #[test]
    fn test_kth_smallest_and_range_count() {
        let data = vec![5, 1, 5, 3, 2, 5, 1];
        let wt = WaveletTree::from_slice(&data);

        // [5, 1, 5, 3] -> ordenado: [1, 3, 5, 5]
        assert_eq!(wt.kth_smallest(0, 3, 1), &1);
        assert_eq!(wt.kth_smallest(0, 3, 2), &3);
        assert_eq!(wt.kth_smallest(0, 3, 3), &5);
        assert_eq!(wt.kth_smallest(0, 3, 4), &5);

        // range_count
        assert_eq!(wt.range_count(0, 6, &1, &5), 7);
        assert_eq!(wt.range_count(0, 6, &2, &4), 2); // 3 e 2
        assert_eq!(wt.range_count(1, 5, &1, &2), 2); // 1 e 2
        assert_eq!(wt.range_count(0, 6, &6, &10), 0);
        assert_eq!(wt.range_count(4, 2, &1, &5), 0); // invertido
        assert_eq!(wt.range_count(0, 6, &4, &2), 0); // min > max
    }

    #[test]
    fn test_single_alphabet() {
        let wt = WaveletTree::from_slice(&[7, 7, 7, 7]);
        assert_eq!(wt.access(2), &7);
        assert_eq!(wt.rank(&7, 3), 4);
        assert_eq!(wt.kth_smallest(1, 3, 2), &7);
        assert_eq!(wt.range_count(0, 3, &7, &7), 4);
        assert_eq!(wt.range_count(0, 3, &1, &6), 0);
    }
}
