/// Radix Heap: fila de prioridade baseada em chaves inteiras.
///  AAA As chaves inseridas devem ser maiores ou iguais à última chave removida.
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
    ///
    /// O bucket 0 contém chaves iguais a `last`.
    /// Os demais buckets são definidos pelo bit mais significativo
    /// da diferença entre a chave e `last`.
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
    ///
    /// Retorna `PushError` caso a propriedade monotônica seja violada.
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

        let result = heap.push(5, "cinco");

        assert!(result.is_ok());

        // Simula uma última chave já avançada.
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

        assert_eq!(heap.len(), 1);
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
}
