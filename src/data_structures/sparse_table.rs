//! Consultas estáticas de mínimo em intervalos semiabertos.

/// Pré-calcula o índice da primeira ocorrência do mínimo em blocos de tamanho
/// potência de dois. A ordenação relativa dos elementos deve permanecer estável.
pub struct SparseTable<T> {
    values: Vec<T>,
    levels: Vec<Vec<usize>>,
}

impl<T> SparseTable<T> {
    /// Quantidade de elementos do vetor original, em tempo constante.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Indica em tempo constante se o vetor original está vazio.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

impl<T: Ord> SparseTable<T> {
    /// Consome o vetor, inclusive vazio, e constrói a tabela sem clonar elementos.
    /// Para n ≥ 2, usa O(n log n) índices e comparações.
    pub fn new(values: Vec<T>) -> Self {
        let n = values.len();
        let mut levels = Vec::new();
        if n > 0 {
            levels.push((0..n).collect::<Vec<_>>());
            for k in 1..=n.ilog2() as usize {
                let width = 1usize << k;
                let previous = &levels[k - 1];
                let row = (0..=n - width)
                    .map(|i| Self::min_index(&values, previous[i], previous[i + width / 2]))
                    .collect();
                levels.push(row);
            }
        }
        Self { values, levels }
    }

    // A ordem lexicográfica resolve empates pelo índice original.
    fn min_index(values: &[T], a: usize, b: usize) -> usize {
        std::cmp::min((&values[a], a), (&values[b], b)).1
    }

    /// Retorna o menor índice cujo valor é mínimo em `[start, end)`.
    /// Intervalos vazios, invertidos ou fora do vetor retornam `None`.
    /// Uma consulta válida compara dois candidatos, independentemente da largura.
    pub fn argmin(&self, start: usize, end: usize) -> Option<usize> {
        if start >= end || end > self.len() {
            return None;
        }
        let k = (end - start).ilog2() as usize;
        let row = &self.levels[k];
        let right_start = end - (1usize << k);
        Some(Self::min_index(&self.values, row[start], row[right_start]))
    }

    /// Empresta a primeira ocorrência do mínimo em `[start, end)` em O(1)
    /// comparações. Retorna `None` para os mesmos limites inválidos de [Self::argmin].
    pub fn query(&self, start: usize, end: usize) -> Option<&T> {
        self.argmin(start, end).map(|i| &self.values[i])
    }
}

#[cfg(test)]
mod tests {
    use super::SparseTable;

    #[test]
    fn empty_singleton_and_invalid_bounds() {
        let empty = SparseTable::<i32>::new(vec![]);
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        let single = SparseTable::new(vec![-7]);
        assert!(!single.is_empty());
        assert_eq!(single.len(), 1);
        assert_eq!(single.query(0, 1), Some(&-7));
        assert_eq!(single.argmin(0, 1), Some(0));
        for table in [&empty, &single] {
            for (start, end) in [
                (0, 0),
                (1, 1),
                (1, 0),
                (0, 2),
                (0, usize::MAX),
                (usize::MAX, 0),
                (usize::MAX, usize::MAX),
            ] {
                assert_eq!(table.query(start, end), None);
                assert_eq!(table.argmin(start, end), None);
            }
        }
        assert_eq!(empty.query(0, 1), None);
        assert_eq!(empty.argmin(0, 1), None);
    }

    #[test]
    fn returns_the_original_leftmost_non_clone_element() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct Key(String);

        let keys = Vec::from(["z", "a", "x", "a", "b"].map(|s| Key(s.into())));
        let table = SparseTable::new(keys);
        assert_eq!(table.argmin(0, 5), Some(1));
        assert_eq!(table.argmin(2, 5), Some(3));
        assert!(std::ptr::eq(
            table.query(0, 5).unwrap(),
            table.query(1, 2).unwrap()
        ));
        assert_eq!(table.query(2, 5).unwrap().0, "a");
    }

    fn check_all_ranges(input: &[i32]) {
        let table = SparseTable::new(input.to_vec());
        assert_eq!(table.len(), input.len());
        for start in 0..input.len() {
            let mut first = start;
            for end in start + 1..=input.len() {
                if input[end - 1] < input[first] {
                    first = end - 1;
                }
                assert_eq!(
                    table.argmin(start, end),
                    Some(first),
                    "{input:?} [{start}, {end})"
                );
                assert_eq!(
                    table.query(start, end),
                    Some(&input[first]),
                    "{input:?} [{start}, {end})"
                );
            }
        }
    }

    #[test]
    fn all_short_ternary_inputs_match_linear_scan() {
        for len in 0..=7 {
            for mut encoding in 0..3usize.pow(len) {
                let input: Vec<_> = (0..len)
                    .map(|_| {
                        let value = (encoding % 3) as i32 - 1;
                        encoding /= 3;
                        value
                    })
                    .collect();
                check_all_ranges(&input);
            }
        }
    }

    #[test]
    fn monotone_and_tied_inputs_across_power_of_two_boundaries() {
        for len in [31, 32, 33, 64, 65] {
            check_all_ranges(&(0..len).collect::<Vec<_>>());
            check_all_ranges(&(0..len).rev().collect::<Vec<_>>());
            check_all_ranges(&vec![-2; len as usize]);
        }
    }
}
