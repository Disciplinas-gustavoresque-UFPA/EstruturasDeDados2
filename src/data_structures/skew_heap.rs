// SKEW HEAP (HEAP ASSIMETRICA AUTO-AJUSTAVEL) - ESTRUTURA NAO LINEAR

type Link<T> = Option<Box<Node<T>>>;

// No da arvore binaria alocado dinamicamente.
#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Link<T>,
    right: Link<T>,
}

impl<T> Node<T> {
    // Cria um novo no folha.
    fn new(value: T) -> Box<Self> {
        Box::new(Self {
            value,
            left: None,
            right: None,
        })
    }
}

/// Fila de prioridade minima auto-ajustavel.
///
/// Nao armazena rank, altura ou NPL nos nos.
/// Insercao, remocao e fusao possuem complexidade
/// amortizada O(log n) e pior caso individual O(n).
#[derive(Debug)]
pub struct SkewHeap<T: Ord> {
    root: Link<T>,
    size: usize,
}

impl<T: Ord> Default for SkewHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> SkewHeap<T> {
    /// Inicializa uma heap vazia.
    pub fn new() -> Self {
        Self {
            root: None,
            size: 0,
        }
    }

    /// Retorna a quantidade de elementos armazenados.
    pub fn len(&self) -> usize {
        self.size
    }

    /// Informa se a heap esta vazia.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Retorna uma referencia ao menor elemento.
    pub fn peek(&self) -> Option<&T> {
        self.root.as_deref().map(|node| &node.value)
    }

    /// Insere um elemento fundindo um novo no com a raiz.
    pub fn insert(&mut self, value: T) {
        let new_node = Some(Node::new(value));
        self.root = Self::meld_nodes(self.root.take(), new_node);
        self.size += 1;
    }

    /// Funde outra heap nesta instancia.
    pub fn merge(&mut self, mut other: Self) {
        self.root = Self::meld_nodes(self.root.take(), other.root.take());
        self.size += other.size;
    }

    /// Remove e retorna o menor elemento.
    pub fn pop(&mut self) -> Option<T> {
        let root = self.root.take()?;

        let Node { value, left, right } = *root;

        self.root = Self::meld_nodes(left, right);
        self.size -= 1;

        Some(value)
    }

    // Fusao iterativa utilizando uma pilha explicita.
    // Preserva a propriedade de min-heap e evita recursao profunda.
    fn meld_nodes(mut a: Link<T>, mut b: Link<T>) -> Link<T> {
        let mut path = Vec::new();

        // Percorre o caminho de fusao.
        let mut merged = loop {
            match (a, b) {
                (None, other) | (other, None) => break other,
                (Some(mut smaller), Some(mut larger)) => {
                    // Mantem a menor chave como raiz.
                    if larger.value < smaller.value {
                        std::mem::swap(&mut smaller, &mut larger);
                    }

                    a = smaller.right.take();
                    b = Some(larger);

                    path.push(smaller);
                }
            }
        };

        // Reconstroi a arvore realizando a troca dos filhos.
        while let Some(mut node) = path.pop() {
            node.right = node.left.take();
            node.left = merged;
            merged = Some(node);
        }

        merged
    }
}

// Descarte iterativo para evitar estouro de pilha
// durante a liberacao de arvores profundas.
impl<T: Ord> Drop for SkewHeap<T> {
    fn drop(&mut self) {
        let mut pending = Vec::new();

        if let Some(root) = self.root.take() {
            pending.push(root);
        }

        while let Some(mut node) = pending.pop() {
            if let Some(left) = node.left.take() {
                pending.push(left);
            }

            if let Some(right) = node.right.take() {
                pending.push(right);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifica iterativamente a propriedade de min-heap.
    fn check_min_heap<T: Ord>(root: &Link<T>) -> bool {
        let mut pending = Vec::new();

        if let Some(node) = root.as_deref() {
            pending.push(node);
        }

        while let Some(node) = pending.pop() {
            let children = [node.left.as_deref(), node.right.as_deref()];

            for child in children.into_iter().flatten() {
                if node.value > child.value {
                    return false;
                }

                pending.push(child);
            }
        }

        true
    }

    #[test]
    fn test_empty_heap() {
        let mut heap: SkewHeap<i32> = SkewHeap::new();

        println!("Heap inicialmente vazia: {heap:?}");

        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);

        heap.insert(10);
        heap.merge(SkewHeap::new());

        assert_eq!(heap.len(), 1);
        assert_eq!(heap.peek(), Some(&10));
        assert!(check_min_heap(&heap.root));

        println!("Heap apos fusao com heap vazia: {heap:#?}");
    }

    #[test]
    fn test_insertion_and_removal() {
        let mut heap = SkewHeap::new();

        // Insercao em ordem crescente.
        for value in 1..=20 {
            heap.insert(value);
            assert!(check_min_heap(&heap.root));
            assert_eq!(heap.peek(), Some(&1));
        }

        assert_eq!(heap.len(), 20);

        println!("Heap apos insercoes crescentes: {heap:#?}");

        let mut result = Vec::new();

        while let Some(value) = heap.pop() {
            result.push(value);
            assert!(check_min_heap(&heap.root));
        }

        assert_eq!(result, (1..=20).collect::<Vec<_>>());
        assert!(heap.is_empty());

        println!("Remocao ordenada: {result:?}");

        // Insercao decrescente com valores duplicados.
        let values = [50, 40, 40, 30, 20, 10, 10, 5, 1];
        let mut heap = SkewHeap::new();

        for value in values {
            heap.insert(value);
            assert!(check_min_heap(&heap.root));
        }

        assert_eq!(heap.len(), values.len());
        assert_eq!(heap.peek(), Some(&1));

        println!("Heap com valores duplicados: {heap:#?}");

        let mut result = Vec::new();

        while let Some(value) = heap.pop() {
            result.push(value);
            assert!(check_min_heap(&heap.root));
        }

        let mut expected = values.to_vec();
        expected.sort_unstable();

        assert_eq!(result, expected);

        println!("Resultado das remocoes: {result:?}");
    }

    #[test]
    fn test_merge() {
        let mut first = SkewHeap::new();
        let mut second = SkewHeap::new();

        for value in [20, 5, 30, 12, 5] {
            first.insert(value);
        }

        for value in [8, 2, 15, 25, 1, 8] {
            second.insert(value);
        }

        println!("Primeira heap: {first:#?}");
        println!("Segunda heap: {second:#?}");

        first.merge(second);

        assert_eq!(first.len(), 11);
        assert_eq!(first.peek(), Some(&1));
        assert!(check_min_heap(&first.root));

        println!("Resultado da fusao: {first:#?}");

        let mut result = Vec::new();

        while let Some(value) = first.pop() {
            result.push(value);
            assert!(check_min_heap(&first.root));
        }

        assert_eq!(result, vec![1, 2, 5, 5, 8, 8, 12, 15, 20, 25, 30]);

        println!("Elementos extraidos: {result:?}");
    }

    #[test]
    fn test_large_heap_drop() {
        const N: usize = 30_000;

        // Reproduz o cenario de descarte com pilha de 256 KiB.
        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut heap = SkewHeap::new();

                for value in (0..N).rev() {
                    heap.insert(value);
                }

                assert_eq!(heap.len(), N);
                assert_eq!(heap.peek(), Some(&0));
                assert!(check_min_heap(&heap.root));

                drop(heap);

                println!("Descarte de {N} elementos concluido.");
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn test_deep_merge() {
        const N: usize = 30_000;

        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                // Constroi uma cadeia profunda a direita.
                let mut root = None;

                for value in (0..N).rev() {
                    root = Some(Box::new(Node {
                        value,
                        left: None,
                        right: root,
                    }));
                }

                let mut first = SkewHeap { root, size: N };
                let mut second = SkewHeap::new();

                second.insert(N);
                first.merge(second);

                assert_eq!(first.len(), N + 1);
                assert_eq!(first.peek(), Some(&0));
                assert!(check_min_heap(&first.root));

                println!("Fusao profunda concluida.");

                for expected in 0..=N {
                    assert_eq!(first.pop(), Some(expected));
                }

                assert!(first.is_empty());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn test_differential() {
        const N: usize = 10_000;

        let mut heap = SkewHeap::new();
        let mut expected = Vec::new();
        let mut seed = 42_u32;

        // Gera valores pseudoaleatorios de forma deterministica.
        for _ in 0..N {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let value = (seed % 1000) as i32 - 500;

            heap.insert(value);
            expected.push(value);
        }

        expected.sort_unstable();

        assert_eq!(heap.len(), N);
        assert!(check_min_heap(&heap.root));

        // Compara as remocoes com um vetor ordenado.
        for value in expected {
            assert_eq!(heap.pop(), Some(value));
        }

        assert!(heap.is_empty());

        println!("Teste diferencial com {N} elementos concluido.");
    }
}
