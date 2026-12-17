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
        let mut prefix_left = Vec::with_capacity(seq.len() + 1);
        prefix_left.push(0);

        let mut left_seq = Vec::new();
        let mut right_seq = Vec::new();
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
            .map(|val| {
                alphabet
                    .binary_search(val)
                    .expect("todo elemento do slice pertence ao alfabeto")
            })
            .collect();

        let sigma = alphabet.len();
        let root = Node::build(&compressed, 0, sigma - 1);

        Self {
            alphabet,
            root,
            len,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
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
}