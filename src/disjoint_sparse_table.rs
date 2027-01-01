//! Consultas estáticas em O(1) combinações para qualquer operação associativa.
//!
//! Diferentemente da Sparse Table com blocos sobrepostos, não exige
//! idempotência nem comutatividade. A ordem dos operandos é preservada.
//! Construção e espaço: O(n log n), supondo Clone e combinação O(1).
//! A tabela possui os valores e não suporta atualizações.
//!
//! ```
//! use estruturas_de_dados2::disjoint_sparse_table::DisjointSparseTable;
//! let table = DisjointSparseTable::new(&[2i64, 3, 5, 7], |a, b| a + b);
//! assert_eq!(table.query(1, 4), Some(15));
//! assert_eq!(table.query(2, 2), None);
//! ```

/// Tabela de prefixos e sufixos disjuntos, com intervalos `[left, right)`.
pub struct DisjointSparseTable<T, F> {
    values: Vec<T>,
    levels: Vec<Vec<T>>,
    combine: F,
}

impl<T: Clone, F: Fn(&T, &T) -> T> DisjointSparseTable<T, F> {
    /// Copia os valores e constrói os níveis. A operação deve ser associativa
    /// e produzir os mesmos resultados para os mesmos operandos; essa
    /// propriedade matemática não é verificada pelo construtor.
    pub fn new(values: &[T], combine: F) -> Self {
        let n = values.len();
        let count = if n <= 1 {
            0
        } else {
            (usize::BITS - (n - 1).leading_zeros()) as usize
        };
        let mut levels = Vec::with_capacity(count);
        for level in 0..count {
            let half = 1usize << level;
            let width = half.saturating_mul(2);
            let mut row = values.to_vec();
            for start in (0..n).step_by(width) {
                let middle = start.saturating_add(half).min(n);
                let end = start.saturating_add(width).min(n);
                for i in (start..middle.saturating_sub(1)).rev() {
                    row[i] = combine(&values[i], &row[i + 1]);
                }
                for i in middle + usize::from(middle < end)..end {
                    row[i] = combine(&row[i - 1], &values[i]);
                }
            }
            levels.push(row);
        }
        Self {
            values: values.to_vec(),
            levels,
            combine,
        }
    }
    /// Número de elementos, em O(1).
    pub fn len(&self) -> usize {
        self.values.len()
    }
    /// Informa se a tabela é vazia, em O(1).
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    /// Combina `[left, right)` em O(1) combinações. Retorna None para
    /// intervalo vazio, invertido ou fora da tabela. Não exige elemento neutro.
    /// O custo de Clone/combinação de T é adicional (por exemplo, String).
    pub fn query(&self, left: usize, right: usize) -> Option<T> {
        if left >= right || right > self.len() {
            return None;
        }
        let last = right - 1;
        if left == last {
            return Some(self.values[left].clone());
        }
        let level = (usize::BITS - 1 - (left ^ last).leading_zeros()) as usize;
        Some((self.combine)(
            &self.levels[level][left],
            &self.levels[level][last],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::DisjointSparseTable;

    #[test]
    fn empty_singleton_and_invalid_ranges() {
        let empty = DisjointSparseTable::new(&[] as &[i64], |a, b| a + b);
        assert!(empty.is_empty());
        assert_eq!(empty.query(0, 0), None);
        let one = DisjointSparseTable::new(&[42], |a, b| a + b);
        assert_eq!(one.query(0, 1), Some(42));
        assert_eq!(one.query(1, 1), None);
        assert_eq!(one.query(1, 0), None);
        assert_eq!(one.query(0, usize::MAX), None);
    }

    #[test]
    fn exhaustive_sums_against_direct_scan() {
        for n in 0..=7 {
            for mut code in 0..3usize.pow(n as u32) {
                let mut values = vec![0i64; n];
                for v in &mut values {
                    *v = (code % 3) as i64 - 1;
                    code /= 3;
                }
                let table = DisjointSparseTable::new(&values, |a, b| a + b);
                for left in 0..n {
                    for right in left + 1..=n {
                        assert_eq!(
                            table.query(left, right),
                            Some(values[left..right].iter().sum())
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn noncommutative_owned_values_and_power_boundaries() {
        for n in 1..=67 {
            let values: Vec<_> = (0..n).map(|i| format!("{i};")).collect();
            let table = DisjointSparseTable::new(&values, |a, b| format!("{a}{b}"));
            for left in 0..n {
                for right in left + 1..=n {
                    assert_eq!(table.query(left, right), Some(values[left..right].concat()));
                }
            }
        }
    }

    #[test]
    fn noncommutative_matrix_product() {
        type Matrix = [[u64; 2]; 2];
        fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
            let mut out = [[0; 2]; 2];
            for i in 0..2 {
                for j in 0..2 {
                    for (k, row) in b.iter().enumerate() {
                        out[i][j] = (out[i][j] + a[i][k] * row[j]) % 1009;
                    }
                }
            }
            out
        }
        let values: Vec<_> = (0..79).map(|i| [[i, 1], [2, i + 3]]).collect();
        let table = DisjointSparseTable::new(&values, multiply);
        for left in 0..values.len() {
            let mut expected = [[1, 0], [0, 1]];
            for (i, value) in values.iter().enumerate().skip(left) {
                expected = multiply(&expected, value);
                assert_eq!(table.query(left, i + 1), Some(expected));
            }
        }
    }
}
