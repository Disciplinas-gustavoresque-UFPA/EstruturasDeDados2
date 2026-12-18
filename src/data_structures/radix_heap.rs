/// Fila de prioridade baseada em chaves inteiras monotônicas.
#[derive(Debug)]
pub struct RadixHeap<T> {
    buckets: Vec<Vec<(u64, T)>>,
    last: u64,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PushError<T> {
    pub key: u64,
    pub last_key: u64,
    pub value: T,
}

impl<T> RadixHeap<T> {
    pub fn new() -> Self {
        Self {
            buckets: (0..65).map(|_| Vec::new()).collect(),
            last: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn bucket_index(key: u64, last: u64) -> usize {
        if key == last {
            0
        } else {
            (u64::BITS - (key ^ last).leading_zeros()) as usize
        }
    }

    pub fn push(&mut self, key: u64, value: T) -> Result<(), PushError<T>> {
        if key < self.last {
            return Err(PushError {
                key,
                last_key: self.last,
                value,
            });
        }

        let index = Self::bucket_index(key, self.last);
        self.buckets[index].push((key, value));
        self.len += 1;

        Ok(())
    }

    pub fn pop_min(&mut self) -> Option<(u64, T)> {
        if self.is_empty() {
            return None;
        }

        if self.buckets[0].is_empty() {
            let index = (1..65)
                .find(|&i| !self.buckets[i].is_empty())
                .expect("heap não vazia");

            self.last = self.buckets[index]
                .iter()
                .map(|(key, _)| *key)
                .min()
                .unwrap();

            let elements = std::mem::take(&mut self.buckets[index]);

            for (key, value) in elements {
                let new_index = Self::bucket_index(key, self.last);
                self.buckets[new_index].push((key, value));
            }
        }

        self.len -= 1;
        self.buckets[0].pop()
    }

    pub fn peek_min(&self) -> Option<(u64, &T)> {
        if let Some((key, value)) = self.buckets[0].first() {
            return Some((*key, value));
        }

        let bucket = self
            .buckets
            .iter()
            .skip(1)
            .find(|bucket| !bucket.is_empty())?;

        let (key, value) = bucket.iter().min_by_key(|(key, _)| key)?;

        Some((*key, value))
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
    }

    #[test]
    fn insert_elements() {
        let mut heap = RadixHeap::new();

        heap.push(2, "dois").unwrap();
        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        assert_eq!(heap.len(), 3);
    }

    #[test]
    fn reject_key_smaller_than_last() {
        let mut heap = RadixHeap::new();

        heap.push(10, "dez").unwrap();
        heap.pop_min();

        let result = heap.push(5, "cinco");

        assert_eq!(
            result,
            Err(PushError {
                key: 5,
                last_key: 10,
                value: "cinco",
            })
        );
    }

    #[test]
    fn bucket_index_calculation() {
        assert_eq!(RadixHeap::<i32>::bucket_index(5, 5), 0);
        assert_eq!(RadixHeap::<i32>::bucket_index(1, 0), 1);
        assert_eq!(RadixHeap::<i32>::bucket_index(2, 0), 2);
        assert_eq!(RadixHeap::<i32>::bucket_index(3, 0), 2);
        assert_eq!(RadixHeap::<i32>::bucket_index(u64::MAX, 0), 64);
    }

    #[test]
    fn pop_from_empty_heap() {
        let mut heap: RadixHeap<i32> = RadixHeap::new();

        assert_eq!(heap.pop_min(), None);
    }

    #[test]
    fn pop_returns_elements_in_sorted_order() {
        let mut heap = RadixHeap::new();

        for key in [20, 5, 15, 3, 10, 8, 1] {
            heap.push(key, key).unwrap();
        }

        let mut result = Vec::new();

        while let Some((key, value)) = heap.pop_min() {
            assert_eq!(key, value);
            result.push(key);
        }

        assert_eq!(result, vec![1, 3, 5, 8, 10, 15, 20]);
        assert!(heap.is_empty());
    }

    #[test]
    fn pop_handles_equal_keys() {
        let mut heap = RadixHeap::new();

        heap.push(5, "A").unwrap();
        heap.push(5, "B").unwrap();
        heap.push(5, "C").unwrap();

        for _ in 0..3 {
            assert_eq!(heap.pop_min().unwrap().0, 5);
        }

        assert!(heap.is_empty());
    }

    #[test]
    fn pop_handles_maximum_key() {
        let mut heap = RadixHeap::new();

        heap.push(u64::MAX, "maximo").unwrap();

        assert_eq!(heap.pop_min(), Some((u64::MAX, "maximo")));
    }

    #[test]
    fn insert_after_pop() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        assert_eq!(heap.pop_min(), Some((5, "cinco")));

        heap.push(7, "sete").unwrap();

        assert_eq!(heap.pop_min(), Some((7, "sete")));
        assert_eq!(heap.pop_min(), Some((10, "dez")));
    }

    #[test]
    fn peek_returns_smallest_element() {
        let mut heap = RadixHeap::new();

        heap.push(15, "quinze").unwrap();
        heap.push(3, "tres").unwrap();
        heap.push(8, "oito").unwrap();

        assert_eq!(heap.peek_min(), Some((3, &"tres")));
    }

    #[test]
    fn peek_does_not_remove_element() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();

        assert_eq!(heap.peek_min(), Some((5, &"cinco")));
        assert_eq!(heap.len(), 2);
        assert_eq!(heap.peek_min(), Some((5, &"cinco")));
    }

    #[test]
    fn peek_after_pop() {
        let mut heap = RadixHeap::new();

        heap.push(5, "cinco").unwrap();
        heap.push(10, "dez").unwrap();
        heap.push(15, "quinze").unwrap();

        heap.pop_min();

        assert_eq!(heap.peek_min(), Some((10, &"dez")));
    }
}
