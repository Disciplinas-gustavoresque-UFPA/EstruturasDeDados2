#![doc = include_str!("../../docs/trees/cartesian_tree.md")]

#[derive(Clone, Copy, Default)]
struct Links {
    left: Option<usize>,
    right: Option<usize>,
    parent: Option<usize>,
}

/// Árvore cartesiana mínima estática. Cada índice original identifica um nó.
///
/// O menor índice prevalece entre valores iguais. A ordenação relativa dos
/// valores deve permanecer estável, inclusive em tipos com mutabilidade interior.
pub struct CartesianTree<T> {
    values: Box<[T]>,
    links: Vec<Links>,
    root: Option<usize>,
}

impl<T: Ord> CartesianTree<T> {
    /// Consome os valores e constrói a árvore em tempo linear para comparações
    /// de custo constante. Um vetor vazio produz uma árvore sem raiz.
    pub fn new(values: Vec<T>) -> Self {
        let mut links = vec![Links::default(); values.len()];
        let mut root = None;
        let mut spine: Vec<usize> = Vec::new();

        for index in 0..values.len() {
            // O último nó removido é a raiz de todo o trecho deslocado.
            let mut displaced = None;
            while let Some(&top) = spine.last() {
                if values[top] <= values[index] {
                    break;
                }
                displaced = spine.pop();
            }
            if let Some(left) = displaced {
                links[index].left = Some(left);
                links[left].parent = Some(index);
            }
            if let Some(&parent) = spine.last() {
                links[parent].right = Some(index);
                links[index].parent = Some(parent);
            } else {
                root = Some(index);
            }
            spine.push(index);
        }
        Self {
            values: values.into_boxed_slice(),
            links,
            root,
        }
    }
}

impl<T> CartesianTree<T> {
    /// Número de nós, igual ao comprimento da sequência.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Indica se a sequência está vazia.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Índice do primeiro mínimo global, ou `None` para a árvore vazia.
    pub fn root(&self) -> Option<usize> {
        self.root
    }

    /// Valor na posição original, ou `None` para um índice fora dos limites.
    pub fn value(&self, index: usize) -> Option<&T> {
        self.values.get(index)
    }

    /// Filho esquerdo, ou `None` para um índice inválido ou sem esse filho.
    pub fn left_child(&self, index: usize) -> Option<usize> {
        self.links.get(index)?.left
    }

    /// Filho direito, ou `None` para um índice inválido ou sem esse filho.
    pub fn right_child(&self, index: usize) -> Option<usize> {
        self.links.get(index)?.right
    }

    /// Pai do nó, ou `None` para a raiz ou um índice inválido.
    pub fn parent(&self, index: usize) -> Option<usize> {
        self.links.get(index)?.parent
    }

    /// Visita os índices em ordem (esquerda, nó, direita) usando uma pilha
    /// de até O(h) índices, onde h é a altura em nós. Vazio se não houver raiz.
    pub fn inorder_indices(&self) -> impl Iterator<Item = usize> + '_ {
        let mut next = self.root;
        let mut stack = Vec::new();
        std::iter::from_fn(move || {
            while let Some(index) = next {
                stack.push(index);
                next = self.links[index].left;
            }
            let index = stack.pop()?;
            next = self.links[index].right;
            Some(index)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_structure<T: Ord>(tree: &CartesianTree<T>) {
        let mut seen = vec![false; tree.len()];
        let mut pending = Vec::new();
        if let Some(root) = tree.root() {
            assert_eq!(tree.parent(root), None);
            pending.push(root);
        }
        while let Some(i) = pending.pop() {
            assert!(!seen[i], "segunda visita ao nó {i}");
            seen[i] = true;
            for child in [tree.left_child(i), tree.right_child(i)]
                .into_iter()
                .flatten()
            {
                assert_eq!(tree.parent(child), Some(i));
                assert!((tree.value(i).unwrap(), i) < (tree.value(child).unwrap(), child));
                pending.push(child);
            }
        }
        assert!(seen.into_iter().all(|visited| visited));
        assert!(tree.inorder_indices().eq(0..tree.len()));
    }

    #[test]
    fn empty_singleton_and_invalid_indices() {
        for values in [vec![], vec![42]] {
            let n = values.len();
            let tree = CartesianTree::new(values);
            assert_eq!(tree.len(), n);
            assert_eq!(tree.is_empty(), n == 0);
            assert_eq!(tree.root(), (n == 1).then_some(0));
            assert_eq!(tree.value(0), (n == 1).then_some(&42));
            for i in [0, n, usize::MAX] {
                assert_eq!(tree.left_child(i), None);
                assert_eq!(tree.right_child(i), None);
                assert_eq!(tree.parent(i), None);
            }
            assert_eq!(tree.value(n), None);
            assert_eq!(tree.value(usize::MAX), None);
            check_structure(&tree);
        }
    }

    #[test]
    fn equal_minima_and_displaced_subtree() {
        let tree = CartesianTree::new(vec![-2, 4, 6, 5, -2]);
        assert_eq!(tree.root(), Some(0));
        assert_eq!(tree.right_child(0), Some(4));
        assert_eq!(tree.left_child(4), Some(1));
        assert_eq!(tree.right_child(1), Some(3));
        assert_eq!(tree.left_child(3), Some(2));
        check_structure(&tree);

        let equal = CartesianTree::new(vec![7; 8]);
        for i in 0..equal.len() {
            assert_eq!(equal.left_child(i), None);
            assert_eq!(equal.parent(i), i.checked_sub(1));
        }
        check_structure(&equal);
    }

    #[test]
    fn owns_non_clone_keys() {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        struct Key(String);
        let tree = CartesianTree::new(["b", "a", "c"].map(|s| Key(s.to_owned())).into());
        assert_eq!(tree.root(), Some(1));
        assert_eq!(
            (tree.left_child(1), tree.right_child(1)),
            (Some(0), Some(2))
        );
        assert_eq!(tree.value(0).unwrap().0, "b");
        check_structure(&tree);
    }

    // Cada chamada escolhe a raiz do intervalo por varredura independente.
    fn oracle(
        values: &[i32],
        lo: usize,
        hi: usize,
        parent: Option<usize>,
        links: &mut [Links],
    ) -> Option<usize> {
        let root = (lo..hi).min_by_key(|&i| (values[i], i))?;
        links[root] = Links {
            parent,
            left: oracle(values, lo, root, Some(root), links),
            right: oracle(values, root + 1, hi, Some(root), links),
        };
        Some(root)
    }

    fn compare_with_oracle(values: Vec<i32>) {
        let mut expected = vec![Links::default(); values.len()];
        let root = oracle(&values, 0, values.len(), None, &mut expected);
        let tree = CartesianTree::new(values.clone());
        assert_eq!(tree.root(), root, "{values:?}");
        assert_eq!(tree.len(), values.len());
        for (i, node) in expected.iter().enumerate() {
            assert_eq!(tree.value(i), Some(&values[i]));
            assert_eq!(
                (tree.parent(i), tree.left_child(i), tree.right_child(i)),
                (node.parent, node.left, node.right),
                "{values:?}, índice {i}"
            );
        }
        check_structure(&tree);
    }

    #[test]
    fn topology_matches_interval_minima() {
        let mut cases = 0;
        for len in 0..=7 {
            for mut code in 0..3_usize.pow(len) {
                let values = (0..len)
                    .map(|_| {
                        let digit = (code % 3) as i32 - 1;
                        code /= 3;
                        digit
                    })
                    .collect();
                compare_with_oracle(values);
                cases += 1;
            }
        }
        let mut state = 0xC07A_2026_u32;
        for len in 8..=135 {
            let values = (0..len)
                .map(|_| {
                    state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                    ((state >> 16) % 31) as i32 - 15
                })
                .collect();
            compare_with_oracle(values);
            cases += 1;
        }
        assert_eq!(cases, 3408);
    }

    #[test]
    fn traverses_both_linear_height_trees() {
        const N: usize = 100_000;
        for descending in [false, true] {
            let values = (0..N)
                .map(|i| if descending { N - 1 - i } else { i })
                .collect();
            let tree = CartesianTree::new(values);
            assert_eq!(tree.len(), N);
            assert_eq!(tree.root(), Some(if descending { N - 1 } else { 0 }));
            for i in 0..N {
                let before = i.checked_sub(1);
                let after = (i + 1 < N).then_some(i + 1);
                let children = if descending {
                    (before, None)
                } else {
                    (None, after)
                };
                assert_eq!((tree.left_child(i), tree.right_child(i)), children);
            }
            check_structure(&tree);
        }
    }
}
