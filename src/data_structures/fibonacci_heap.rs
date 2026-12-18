use std::fmt;

/// Identificador estável de um nó da Fibonacci Heap.
///
/// Um handle deixa de ser válido quando seu nó é removido ou quando a heap
/// é limpa. O campo de geração impede que um handle antigo identifique um
/// nó que reutilizou a mesma posição da arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeHandle {
    index: usize,
    generation: u64,
}

/// Erros possíveis ao diminuir a chave de um nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecreaseKeyError {
    InvalidHandle,
    NewKeyGreaterThanCurrent,
}

/// Nó interno da Fibonacci Heap.
struct Node<T> {
    key: T,
    degree: usize,
    mark: bool,
    parent: Option<usize>,
    child: Option<usize>,
    left: usize,
    right: usize,
}

/// Slot da arena, com geração para validar os identificadores.
struct Slot<T> {
    generation: u64,
    node: Option<Node<T>>,
}

/// Fibonacci Heap: fila de prioridade mínima baseada em árvores enraizadas.
///
/// `insert` e `find_min` têm custo O(1). `extract_min` e `delete` têm custo
/// O(log n) amortizado. `decrease_key` tem custo O(1) amortizado.
pub struct FibonacciHeap<T: Ord> {
    nodes: Vec<Slot<T>>,
    free_slots: Vec<usize>,
    min: Option<usize>,
    len: usize,
}

impl<T: Ord> Default for FibonacciHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> FibonacciHeap<T> {
    /// Cria uma Fibonacci Heap vazia.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free_slots: Vec::new(),
            min: None,
            len: 0,
        }
    }

    /// Cria uma Fibonacci Heap vazia com capacidade inicial.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(capacity),
            free_slots: Vec::new(),
            min: None,
            len: 0,
        }
    }

    /// Retorna a quantidade de elementos armazenados.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Verifica se a heap está vazia.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna a capacidade atual da arena.
    pub fn capacity(&self) -> usize {
        self.nodes.capacity()
    }

    /// Insere uma chave e retorna um identificador para o novo nó.
    ///
    /// Complexidade: O(1) amortizada.
    pub fn insert(&mut self, key: T) -> NodeHandle {
        let index = if let Some(index) = self.free_slots.pop() {
            let slot = &mut self.nodes[index];
            slot.node = Some(Node {
                key,
                degree: 0,
                mark: false,
                parent: None,
                child: None,
                left: index,
                right: index,
            });
            index
        } else {
            let index = self.nodes.len();
            self.nodes.push(Slot {
                generation: 0,
                node: Some(Node {
                    key,
                    degree: 0,
                    mark: false,
                    parent: None,
                    child: None,
                    left: index,
                    right: index,
                }),
            });
            index
        };

        let generation = self.nodes[index].generation;
        self.add_to_root_list(index);
        self.len += 1;
        NodeHandle { index, generation }
    }

    /// Retorna uma referência à menor chave, se a heap não estiver vazia.
    ///
    /// Complexidade: O(1).
    pub fn find_min(&self) -> Option<&T> {
        let index = self.min?;
        self.nodes[index].node.as_ref().map(|node| &node.key)
    }

    /// Alias para [`find_min`](Self::find_min).
    pub fn peek_min(&self) -> Option<&T> {
        self.find_min()
    }

    /// Retorna uma referência à chave identificada pelo handle.
    pub fn get(&self, handle: NodeHandle) -> Option<&T> {
        let slot = self.nodes.get(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        slot.node.as_ref().map(|node| &node.key)
    }

    /// Verifica se o handle identifica um nó ativo.
    pub fn contains(&self, handle: NodeHandle) -> bool {
        self.get(handle).is_some()
    }

    /// Remove e retorna a menor chave.
    ///
    /// Promove os filhos da raiz mínima para a lista de raízes e consolida
    /// árvores de mesmo grau. Complexidade: O(log n) amortizada.
    pub fn extract_min(&mut self) -> Option<T> {
        let min_index = self.min?;

        // Os filhos são coletados antes de alterar a lista circular.
        let child_start = self.nodes[min_index].node.as_ref()?.child;
        let children = self.collect_list(child_start);

        for child in children {
            // Isola o filho da lista de irmãos antes de promovê-lo.
            {
                let node = self.nodes[child].node.as_mut().expect("filho ativo");
                node.left = child;
                node.right = child;
                node.parent = None;
                node.mark = false;
            }
            self.add_to_root_list(child);
        }

        {
            let min_node = self.nodes[min_index].node.as_mut().expect("mínimo ativo");
            min_node.child = None;
            min_node.degree = 0;
        }

        let next_root = self.nodes[min_index].node.as_ref()?.right;
        if next_root == min_index {
            self.min = None;
        } else {
            self.remove_from_list(min_index);
            self.min = Some(next_root);
        }

        let removed_node = self.release_slot(min_index);

        if !self.is_empty() {
            self.consolidate();
        }

        Some(removed_node.key)
    }

    /// Diminui a chave de um nó identificado por `handle`.
    ///
    /// Retorna erro se o handle for inválido ou se `new_key` for maior que a
    /// chave atual. Complexidade: O(1) amortizada.
    pub fn decrease_key(&mut self, handle: NodeHandle, new_key: T) -> Result<(), DecreaseKeyError> {
        let Some(slot) = self.nodes.get(handle.index) else {
            return Err(DecreaseKeyError::InvalidHandle);
        };
        if slot.generation != handle.generation || slot.node.is_none() {
            return Err(DecreaseKeyError::InvalidHandle);
        }

        let index = handle.index;
        let is_greater = {
            let current = &self.nodes[index].node.as_ref().unwrap().key;
            new_key > *current
        };
        if is_greater {
            return Err(DecreaseKeyError::NewKeyGreaterThanCurrent);
        }

        self.nodes[index].node.as_mut().unwrap().key = new_key;
        let parent = self.nodes[index].node.as_ref().unwrap().parent;

        if let Some(parent_index) = parent {
            let violates_heap_order = {
                let key = &self.nodes[index].node.as_ref().unwrap().key;
                let parent_key = &self.nodes[parent_index].node.as_ref().unwrap().key;
                key < parent_key
            };
            if violates_heap_order {
                self.cut(index, parent_index);
                self.cascading_cut(parent_index);
            }
        }

        if let Some(min_index) = self.min {
            let is_new_min = self.nodes[index].node.as_ref().unwrap().key
                < self.nodes[min_index].node.as_ref().unwrap().key;
            if is_new_min {
                self.min = Some(index);
            }
        } else {
            self.min = Some(index);
        }

        Ok(())
    }

    /// Remove um nó específico e retorna sua chave.
    ///
    /// O nó é promovido à lista de raízes quando necessário e removido por
    /// meio de `extract_min`. Complexidade: O(log n) amortizada.
    pub fn delete(&mut self, handle: NodeHandle) -> Option<T> {
        if !self.contains(handle) {
            return None;
        }

        let index = handle.index;
        if let Some(parent) = self.nodes[index].node.as_ref().unwrap().parent {
            self.cut(index, parent);
            self.cascading_cut(parent);
        }

        // A raiz escolhida passa a ser o mínimo temporariamente, permitindo
        // removê-la sem exigir um valor sentinela para T.
        self.min = Some(index);
        self.extract_min()
    }

    /// Remove todos os elementos e invalida os handles ativos.
    pub fn clear(&mut self) {
        self.min = None;
        self.len = 0;
        self.free_slots.clear();

        for (index, slot) in self.nodes.iter_mut().enumerate() {
            if slot.node.take().is_some() {
                slot.generation = slot.generation.wrapping_add(1);
            }
            self.free_slots.push(index);
        }
    }

    /// Insere um nó isolado na lista circular de raízes e atualiza o mínimo.
    fn add_to_root_list(&mut self, index: usize) {
        let Some(min_index) = self.min else {
            let node = self.nodes[index].node.as_mut().expect("nó ativo");
            node.left = index;
            node.right = index;
            node.parent = None;
            self.min = Some(index);
            return;
        };

        let right = self.nodes[min_index]
            .node
            .as_ref()
            .expect("mínimo ativo")
            .right;
        {
            let node = self.nodes[index].node.as_mut().expect("nó ativo");
            node.left = min_index;
            node.right = right;
            node.parent = None;
        }
        self.nodes[min_index]
            .node
            .as_mut()
            .expect("mínimo ativo")
            .right = index;
        self.nodes[right].node.as_mut().expect("vizinho ativo").left = index;

        if self.nodes[index].node.as_ref().unwrap().key
            < self.nodes[min_index].node.as_ref().unwrap().key
        {
            self.min = Some(index);
        }
    }

    /// Desconecta um nó de sua lista circular, deixando-o isolado.
    fn remove_from_list(&mut self, index: usize) {
        let (left, right) = {
            let node = self.nodes[index].node.as_ref().expect("nó ativo");
            (node.left, node.right)
        };

        if left != index {
            self.nodes[left].node.as_mut().expect("vizinho ativo").right = right;
            self.nodes[right].node.as_mut().expect("vizinho ativo").left = left;
        }

        let node = self.nodes[index].node.as_mut().expect("nó ativo");
        node.left = index;
        node.right = index;
    }

    /// Coleta os índices de uma lista circular.
    fn collect_list(&self, start: Option<usize>) -> Vec<usize> {
        let Some(start) = start else {
            return Vec::new();
        };

        let mut result = Vec::new();
        let mut current = start;
        loop {
            result.push(current);
            current = self.nodes[current]
                .node
                .as_ref()
                .expect("nó da lista ativo")
                .right;
            if current == start {
                break;
            }
        }
        result
    }

    /// Torna `child` filho de `parent` durante a consolidação.
    fn link(&mut self, child: usize, parent: usize) {
        self.remove_from_list(child);
        {
            let node = self.nodes[child].node.as_mut().expect("filho ativo");
            node.parent = Some(parent);
            node.mark = false;
        }

        let first_child = self.nodes[parent].node.as_ref().unwrap().child;
        if let Some(first_child) = first_child {
            let right = self.nodes[first_child].node.as_ref().unwrap().right;
            self.nodes[child].node.as_mut().unwrap().left = first_child;
            self.nodes[child].node.as_mut().unwrap().right = right;
            self.nodes[first_child].node.as_mut().unwrap().right = child;
            self.nodes[right].node.as_mut().unwrap().left = child;
        } else {
            self.nodes[child].node.as_mut().unwrap().left = child;
            self.nodes[child].node.as_mut().unwrap().right = child;
            self.nodes[parent].node.as_mut().unwrap().child = Some(child);
        }
        self.nodes[parent].node.as_mut().unwrap().degree += 1;
    }

    /// Consolida raízes de mesmo grau.
    fn consolidate(&mut self) {
        let roots = self.collect_list(self.min);
        for &root in &roots {
            let node = self.nodes[root].node.as_mut().expect("raiz ativa");
            node.left = root;
            node.right = root;
        }
        self.min = None;

        let mut degree_table: Vec<Option<usize>> = vec![None; self.len.max(1)];

        for root in roots {
            // Uma raiz pode ter sido ligada a outra durante esta consolidação.
            if self.nodes[root].node.as_ref().unwrap().parent.is_some() {
                continue;
            }

            let mut x = root;
            let mut degree = self.nodes[x].node.as_ref().unwrap().degree;

            loop {
                if degree >= degree_table.len() {
                    degree_table.resize(degree + 1, None);
                }
                let Some(mut y) = degree_table[degree].take() else {
                    break;
                };

                let y_is_smaller = self.nodes[y].node.as_ref().unwrap().key
                    < self.nodes[x].node.as_ref().unwrap().key;
                if y_is_smaller {
                    std::mem::swap(&mut x, &mut y);
                }

                self.link(y, x);
                degree = self.nodes[x].node.as_ref().unwrap().degree;
            }

            degree_table[degree] = Some(x);
        }

        for root in degree_table.into_iter().flatten() {
            self.add_to_root_list(root);
        }
    }

    /// Corta `node` da lista de filhos de `parent` e o promove a raiz.
    fn cut(&mut self, node_index: usize, parent_index: usize) {
        let (left, right) = {
            let node = self.nodes[node_index].node.as_ref().unwrap();
            (node.left, node.right)
        };

        if right == node_index {
            self.nodes[parent_index].node.as_mut().unwrap().child = None;
        } else {
            self.nodes[left].node.as_mut().unwrap().right = right;
            self.nodes[right].node.as_mut().unwrap().left = left;

            if self.nodes[parent_index].node.as_ref().unwrap().child == Some(node_index) {
                self.nodes[parent_index].node.as_mut().unwrap().child = Some(right);
            }
        }

        self.nodes[parent_index].node.as_mut().unwrap().degree -= 1;
        {
            let node = self.nodes[node_index].node.as_mut().unwrap();
            node.left = node_index;
            node.right = node_index;
            node.parent = None;
            node.mark = false;
        }
        self.add_to_root_list(node_index);
    }

    /// Executa cortes em cascata a partir de um nó que perdeu um filho.
    fn cascading_cut(&mut self, node_index: usize) {
        let Some(parent_index) = self.nodes[node_index].node.as_ref().unwrap().parent else {
            return;
        };

        let marked = self.nodes[node_index].node.as_ref().unwrap().mark;
        if !marked {
            self.nodes[node_index].node.as_mut().unwrap().mark = true;
        } else {
            self.cut(node_index, parent_index);
            self.cascading_cut(parent_index);
        }
    }

    /// Libera um slot, invalida seu handle e retorna o nó removido.
    fn release_slot(&mut self, index: usize) -> Node<T> {
        let slot = &mut self.nodes[index];
        let node = slot.node.take().expect("nó removido deve existir");
        slot.generation = slot.generation.wrapping_add(1);
        self.free_slots.push(index);
        self.len -= 1;
        node
    }
}

impl<T: Ord + fmt::Debug> fmt::Debug for FibonacciHeap<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FibonacciHeap")
            .field("len", &self.len)
            .field("min", &self.find_min())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_heap_is_empty() {
        let heap = FibonacciHeap::<i32>::new();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.find_min(), None);
    }

    #[test]
    fn insert_and_find_min() {
        let mut heap = FibonacciHeap::new();
        heap.insert(10);
        heap.insert(5);
        heap.insert(20);
        assert_eq!(heap.len(), 3);
        assert_eq!(heap.find_min(), Some(&5));
        assert_eq!(heap.peek_min(), Some(&5));
    }

    #[test]
    fn handles_access_inserted_values() {
        let mut heap = FibonacciHeap::new();
        let handle = heap.insert(42);
        assert_eq!(heap.get(handle), Some(&42));
        assert!(heap.contains(handle));
    }

    #[test]
    fn clear_invalidates_handles() {
        let mut heap = FibonacciHeap::new();
        let first = heap.insert(42);
        let second = heap.insert(7);
        heap.clear();
        assert_eq!(heap.get(first), None);
        assert_eq!(heap.get(second), None);
        assert!(heap.is_empty());
    }

    #[test]
    fn reused_slot_has_different_generation() {
        let mut heap = FibonacciHeap::new();
        let old_handle = heap.insert(10);
        heap.clear();
        let new_handle = heap.insert(20);
        assert_ne!(old_handle, new_handle);
        assert_eq!(heap.get(old_handle), None);
        assert_eq!(heap.get(new_handle), Some(&20));
    }

    #[test]
    fn with_capacity_creates_empty_heap() {
        let heap = FibonacciHeap::<i32>::with_capacity(100);
        assert!(heap.is_empty());
        assert!(heap.capacity() >= 100);
    }

    #[test]
    fn extract_min_returns_smallest_element() {
        let mut heap = FibonacciHeap::new();
        heap.insert(10);
        heap.insert(5);
        heap.insert(20);
        assert_eq!(heap.extract_min(), Some(5));
        assert_eq!(heap.find_min(), Some(&10));
        assert_eq!(heap.len(), 2);
    }

    #[test]
    fn extract_min_from_single_element() {
        let mut heap = FibonacciHeap::new();
        heap.insert(42);
        assert_eq!(heap.extract_min(), Some(42));
        assert!(heap.is_empty());
        assert_eq!(heap.find_min(), None);
    }

    #[test]
    fn extract_min_from_empty_heap() {
        let mut heap = FibonacciHeap::<i32>::new();
        assert_eq!(heap.extract_min(), None);
    }

    #[test]
    fn extract_min_invalidates_removed_handle() {
        let mut heap = FibonacciHeap::new();
        let handle = heap.insert(5);
        heap.insert(10);
        assert_eq!(heap.extract_min(), Some(5));
        assert_eq!(heap.get(handle), None);
    }

    #[test]
    fn extract_all_elements_in_sorted_order() {
        let mut heap = FibonacciHeap::new();
        for value in [15, 3, 8, 1, 20, 7, 2, 12, 5] {
            heap.insert(value);
        }
        let mut extracted = Vec::new();
        while let Some(value) = heap.extract_min() {
            extracted.push(value);
        }
        assert_eq!(extracted, vec![1, 2, 3, 5, 7, 8, 12, 15, 20]);
        assert!(heap.is_empty());
    }

    #[test]
    fn extract_many_elements_in_sorted_order() {
        let mut heap = FibonacciHeap::new();
        let mut expected = Vec::new();
        let mut seed: u64 = 12345;
        for _ in 0..1000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let value = (seed % 10000) as i32;
            heap.insert(value);
            expected.push(value);
        }
        expected.sort_unstable();
        let mut extracted = Vec::new();
        while let Some(value) = heap.extract_min() {
            extracted.push(value);
        }
        assert_eq!(extracted, expected);
        assert!(heap.is_empty());
    }

    #[test]
    fn decrease_key_updates_minimum() {
        let mut heap = FibonacciHeap::new();
        let a = heap.insert(10);
        heap.insert(20);
        heap.decrease_key(a, 3).unwrap();
        assert_eq!(heap.find_min(), Some(&3));
        assert_eq!(heap.get(a), Some(&3));
    }

    #[test]
    fn decrease_key_rejects_larger_key() {
        let mut heap = FibonacciHeap::new();
        let handle = heap.insert(10);
        assert_eq!(
            heap.decrease_key(handle, 11),
            Err(DecreaseKeyError::NewKeyGreaterThanCurrent)
        );
        assert_eq!(heap.get(handle), Some(&10));
    }

    #[test]
    fn decrease_key_rejects_invalid_handle() {
        let mut heap = FibonacciHeap::new();
        let handle = heap.insert(10);
        heap.extract_min();
        assert_eq!(
            heap.decrease_key(handle, 1),
            Err(DecreaseKeyError::InvalidHandle)
        );
    }

    #[test]
    fn decrease_key_on_child_preserves_sorted_extraction() {
        let mut heap = FibonacciHeap::new();
        let mut handles = Vec::new();
        for value in 0..64 {
            handles.push(heap.insert(value));
        }
        heap.extract_min(); // força consolidação e cria nós não-raiz
        let target = handles[40];
        heap.decrease_key(target, -10).unwrap();
        assert_eq!(heap.find_min(), Some(&-10));
        let mut result = Vec::new();
        while let Some(value) = heap.extract_min() {
            result.push(value);
        }
        assert!(result.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(result.len(), 63);
        assert_eq!(result[0], -10);
    }

    #[test]
    fn delete_removes_requested_value() {
        let mut heap = FibonacciHeap::new();
        let a = heap.insert(10);
        heap.insert(3);
        heap.insert(20);
        assert_eq!(heap.delete(a), Some(10));
        assert_eq!(heap.get(a), None);
        assert_eq!(heap.len(), 2);
        assert_eq!(heap.find_min(), Some(&3));
    }

    #[test]
    fn delete_invalid_handle_returns_none() {
        let mut heap = FibonacciHeap::new();
        let handle = heap.insert(10);
        heap.extract_min();
        assert_eq!(heap.delete(handle), None);
    }

    #[test]
    fn mixed_operations_match_sorted_vector() {
        let mut heap = FibonacciHeap::new();
        let mut values = Vec::new();
        let mut handles = Vec::new();
        let mut seed = 987654321_u64;

        for _ in 0..500 {
            seed = seed
                .wrapping_mul(2862933555777941757)
                .wrapping_add(3037000493);
            let value = (seed % 10000) as i32;
            handles.push(heap.insert(value));
            values.push(value);
        }

        // Diminui algumas chaves e espelha a alteração no vetor de referência.
        for (position, handle) in handles.iter().copied().enumerate().step_by(7) {
            let old = values[position];
            let new = old - 20000;
            heap.decrease_key(handle, new).unwrap();
            values[position] = new;
        }

        values.sort_unstable();
        let mut extracted = Vec::new();
        while let Some(value) = heap.extract_min() {
            extracted.push(value);
        }
        assert_eq!(extracted, values);
    }
}
