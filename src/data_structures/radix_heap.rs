/// Radix Heap: fila de prioridade baseada em chaves inteiras.
///
/// OBS:a As chaves inseridas devem ser maiores ou iguais à última chave removida.
/// Os elementos são distribuídos em 65 buckets de acordo com a diferença
/// binária entre a chave e a última chave removida.
#[derive(Debug)]
pub struct RadixHeap<T> {
    buckets: Vec<Vec<(u64, T)>>,
    last: u64,
    len: usize,
}

/// Erro retornado quando uma chave viola a propriedade monotônica.
#[derive(Debug, PartialEq, Eq)]
pub struct PushError<T> {
    pub key: u64,
    pub last_key: u64,
    pub value: T,
}

impl<T> RadixHeap<T> {
    /// Cria uma Radix Heap vazia.
    pub fn new() -> Self {
        Self {
            buckets: (0..65).map(|_| Vec::new()).collect(),
            last: 0,
            len: 0,
        }
    }

    /// Retorna a quantidade de elementos.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Verifica se a heap está vazia.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna a última chave removida.
    pub fn last_key(&self) -> u64 {
        self.last
    }

    /// Calcula o bucket correspondente a uma chave.
    fn bucket_index(key: u64, last: u64) -> usize {
        if key == last {
            0
        } else {
            (u64::BITS - (key ^ last).leading_zeros()) as usize
        }
    }

    /// Insere um elemento associado a uma chave.
    ///
    /// A chave deve ser maior ou igual à última chave removida.
    pub fn push(&mut self, key: u64, value: T) -> Result<(), PushError<T>> {
        if key < self.last {
            return Err(PushError {
                key,
                last_key: self.last,
                value,
            });
        }

        let bucket = Self::bucket_index(key, self.last);

        self.buckets[bucket].push((key, value));
        self.len += 1;

        Ok(())
    }

    /// Remove e retorna o elemento de menor chaveE
    ///
    /// Se o bucket zero estiver vazio, encontra a menor chave
    /// no primeiro bucket não vazio e redistribui seus elementos.
    ///
    /// Retorna `None` caso a heap esteja vazia.
    pub fn pop_min(&mut self) -> Option<(u64, T)> {
        if self.is_empty() {
            return None;
        }

        // Se não houver elementos no bucket zero,
        // precisamos redistribuir o primeiro bucket não vazio.
        if self.buckets[0].is_empty() {
            let bucket_index = (1..self.buckets.len())
                .find(|&index| !self.buckets[index].is_empty())
                .expect("heap não vazia deve possuir algum bucket preenchido");

            // Encontra a menor chave do bucket.
            let new_last = self.buckets[bucket_index]
                .iter()
                .map(|(key, _)| *key)
                .min()
                .expect("bucket selecionado não deve estar vazio");

            self.last = new_last;

            // Retira todos os elementos do bucket selecionado.
            let elements = std::mem::take(&mut self.buckets[bucket_index]);

            // Redistribui os elementos de acordo com a nova última chave.
            for (key, value) in elements {
                let new_bucket = Self::bucket_index(key, self.last);

                self.buckets[new_bucket].push((key, value));
            }
        }

        // Todos os elementos do bucket zero possuem chave igual a last.
        let element = self.buckets[0].pop();

        if element.is_some() {
            self.len -= 1;
        }

        element
    }

    /// Consulta o elemento de menor chave sem removê-lo.
    ///
    /// Retorna uma tupla contendo a chave e uma referência ao valor.
    /// Retorna `None` caso a heap esteja vazia.
    pub fn peek_min(&self) -> Option<(u64, &T)> {
        // Se o bucket zero estiver preenchido,
        // todos os elementos possuem a chave mínima.
        if let Some((key, value)) = self.buckets[0].first() {
            return Some((*key, value));
        }

        // Procura o primeiro bucket não vazio.
        let bucket = self
            .buckets
            .iter()
            .skip(1)
            .find(|bucket| !bucket.is_empty())?;

        // Descobre a menor chave desse bucket.
        let min_key = bucket.iter().map(|(key, _)| *key).min()?;

        // Retorna uma referência ao valor correspondente..
        let (_, value) = bucket.iter().find(|(key, _)| *key == min_key)?;

        Some((min_key, value))
    }
}

impl<T> Default for RadixHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_heap_is_empty() {
        let heap: RadixHeap<i32> = RadixHeap::new();

        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.last_key(), 0);
    }

    #[test]
    fn default_creates_empty_heap() {
        let heap: RadixHeap<i32> = RadixHeap::default();

        assert!(heap.is_empty());
    }

    #[test]
    fn insert_element() {
        let mut heap = RadixHeap::new();

        assert!(heap.push(5, "cinco").is_ok());
        assert_eq!(heap.len(), 1);
        assert!(!heap.is_empty());
    }

    #[test]
    fn insert_multiple_elements() {
        let mut heap = RadixHeap::new();

        heap.push(2, "dois").unwrap();
        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        assert_eq!(heap.len(), 3);
    }

    #[test]
    fn insert_equal_keys() {
        let mut heap = RadixHeap::new();

        heap.push(5, "A").unwrap();
        heap.push(5, "B").unwrap();
        heap.push(5, "C").unwrap();

        assert_eq!(heap.len(), 3);
    }

    #[test]
    fn reject_key_smaller_than_last() {
        let mut heap = RadixHeap::new();

        heap.last = 10;

        let result = heap.push(5, "valor");

        assert_eq!(
            result,
            Err(PushError {
                key: 5,
                last_key: 10,
                value: "valor",
            })
        );

        assert_eq!(heap.len(), 0);
    }

    #[test]
    fn bucket_index_for_equal_keys() {
        assert_eq!(RadixHeap::<i32>::bucket_index(5, 5), 0);
    }

    #[test]
    fn bucket_index_for_different_keys() {
        assert_eq!(RadixHeap::<i32>::bucket_index(1, 0), 1);
        assert_eq!(RadixHeap::<i32>::bucket_index(2, 0), 2);
        assert_eq!(RadixHeap::<i32>::bucket_index(3, 0), 2);
        assert_eq!(RadixHeap::<i32>::bucket_index(8, 0), 4);
    }

    #[test]
    fn bucket_index_for_maximum_key() {
        assert_eq!(RadixHeap::<i32>::bucket_index(u64::MAX, 0), 64);
    }

    #[test]
    fn inserted_elements_are_stored_in_correct_buckets() {
        let mut heap = RadixHeap::new();

        heap.push(0, "zero").unwrap();
        heap.push(1, "one").unwrap();
        heap.push(2, "two").unwrap();
        heap.push(3, "three").unwrap();

        assert_eq!(heap.buckets[0].len(), 1);
        assert_eq!(heap.buckets[1].len(), 1);
        assert_eq!(heap.buckets[2].len(), 2);
    }

    #[test]
    fn pop_min_from_empty_heap() {
        let mut heap: RadixHeap<i32> = RadixHeap::new();

        assert_eq!(heap.pop_min(), None);
    }

    #[test]
    fn pop_min_from_single_element() {
        let mut heap = RadixHeap::new();

        heap.push(10, "dez").unwrap();

        assert_eq!(heap.pop_min(), Some((10, "dez")));
        assert!(heap.is_empty());
    }

    #[test]
    fn pop_min_returns_smallest_key() {
        let mut heap = RadixHeap::new();

        heap.push(15, "quinze").unwrap();
        heap.push(3, "tres").unwrap();
        heap.push(8, "oito").unwrap();

        assert_eq!(heap.pop_min(), Some((3, "tres")));
        assert_eq!(heap.pop_min(), Some((8, "oito")));
        assert_eq!(heap.pop_min(), Some((15, "quinze")));
    }

    #[test]
    fn pop_min_updates_last_key() {
        let mut heap = RadixHeap::new();

        heap.push(4, "quatro").unwrap();
        heap.push(10, "dez").unwrap();

        heap.pop_min();

        assert_eq!(heap.last_key(), 4);
    }

    #[test]
    fn pop_min_handles_equal_keys() {
        let mut heap = RadixHeap::new();

        heap.push(5, "A").unwrap();
        heap.push(5, "B").unwrap();
        heap.push(5, "C").unwrap();

        for _ in 0..3 {
            let result = heap.pop_min().unwrap();
            assert_eq!(result.0, 5);
        }

        assert!(heap.is_empty());
    }

    #[test]
    fn pop_min_decreases_length() {
        let mut heap = RadixHeap::new();

        heap.push(1, "A").unwrap();
        heap.push(2, "B").unwrap();

        assert_eq!(heap.len(), 2);

        heap.pop_min();

        assert_eq!(heap.len(), 1);
    }

    #[test]
    fn pop_min_all_elements_in_sorted_order() {
        let mut heap = RadixHeap::new();

        let values = [20, 5, 15, 3, 10, 8, 1];

        for value in values {
            heap.push(value, value).unwrap();
        }

        let mut extracted = Vec::new();

        while let Some((key, value)) = heap.pop_min() {
            assert_eq!(key, value);
            extracted.push(key);
        }

        assert_eq!(extracted, vec![1, 3, 5, 8, 10, 15, 20]);
    }

    #[test]
    fn pop_min_handles_maximum_key() {
        let mut heap = RadixHeap::new();

        heap.push(u64::MAX, "maximo").unwrap();

        assert_eq!(heap.pop_min(), Some((u64::MAX, "maximo")));

        assert!(heap.is_empty());
    }

    #[test]
    fn insert_after_pop_min() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        assert_eq!(heap.pop_min(), Some((5, "cinco")));

        assert!(heap.push(7, "sete").is_ok());
        assert_eq!(heap.pop_min(), Some((7, "sete")));
        assert_eq!(heap.pop_min(), Some((10, "dez")));
    }

    #[test]
    fn peek_min_from_empty_heap() {
        let heap: RadixHeap<i32> = RadixHeap::new();

        assert_eq!(heap.peek_min(), None);
    }

    #[test]
    fn peek_min_returns_smallest_key() {
        let mut heap = RadixHeap::new();

        heap.push(15, "quinze").unwrap();
        heap.push(3, "tres").unwrap();
        heap.push(8, "oito").unwrap();

        assert_eq!(heap.peek_min(), Some((3, &"tres")));
    }

    #[test]
    fn peek_min_does_not_remove_element() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        let len_before = heap.len();

        assert_eq!(heap.peek_min(), Some((5, &"cinco")));
        assert_eq!(heap.len(), len_before);
        assert_eq!(heap.peek_min(), Some((5, &"cinco")));
    }

    #[test]
    fn peek_min_does_not_update_last_key() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        let last_before = heap.last_key();

        heap.peek_min();

        assert_eq!(heap.last_key(), last_before);
    }

    #[test]
    fn peek_min_after_pop_min() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();
        heap.push(15, "quinze").unwrap();

        assert_eq!(heap.pop_min(), Some((5, "cinco")));
        assert_eq!(heap.peek_min(), Some((10, &"dez")));
    }

    #[test]
    fn peek_min_after_insertions_and_removals() {
        let mut heap = RadixHeap::new();

        heap.push(4, "quatro").unwrap();
        heap.push(12, "doze").unwrap();
        heap.push(8, "oito").unwrap();

        assert_eq!(heap.peek_min(), Some((4, &"quatro")));

        heap.pop_min();

        assert_eq!(heap.peek_min(), Some((8, &"oito")));

        heap.push(9, "nove").unwrap();

        assert_eq!(heap.peek_min(), Some((8, &"oito")));
    }
}
