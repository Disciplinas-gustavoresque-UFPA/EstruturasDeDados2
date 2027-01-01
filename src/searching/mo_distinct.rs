//! Consultas offline de quantidade de valores distintos, pelo algoritmo de Mo.
//!
//! Intervalos são `[left, right)`, inclusive vazios. Todas as consultas são
//! validadas antes de processar. A entrada não é modificada; as respostas
//! voltam na ordem original das consultas, inclusive consultas repetidas.
//!
//! Compressão por HashMap: O(n) esperado. Ordenação: O(q log(q+1)).
//! Movimentos da janela: O((n+q) sqrt(n+1)); espaço: O(n+q).
//! Esses limites assumem Eq/Hash e aritmética de índices com custo constante.
//!
//! ```
//! use estruturas_de_dados2::searching::mo_distinct::distinct_counts;
//! assert_eq!(distinct_counts(&[4, 4, 7, 9], &[(0, 4), (1, 3), (2, 2)]),
//!            Ok(vec![3, 2, 0]));
//! ```

use std::collections::HashMap;
use std::hash::Hash;

/// Identifica a primeira consulta inválida na ordem de entrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidQuery {
    pub query_index: usize,
    pub left: usize,
    pub right: usize,
    pub len: usize,
}
impl std::fmt::Display for InvalidQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "consulta {} inválida: [{}, {}) para {} elementos",
            self.query_index, self.left, self.right, self.len
        )
    }
}
impl std::error::Error for InvalidQuery {}

/// Conta valores distintos em cada intervalo. Não exige Clone ou Ord de T.
///
/// # Errors
/// Retorna a primeira consulta com `left > right` ou `right > values.len()`.
pub fn distinct_counts<T: Eq + Hash>(
    values: &[T],
    queries: &[(usize, usize)],
) -> Result<Vec<usize>, InvalidQuery> {
    for (query_index, &(left, right)) in queries.iter().enumerate() {
        if left > right || right > values.len() {
            return Err(InvalidQuery {
                query_index,
                left,
                right,
                len: values.len(),
            });
        }
    }
    if queries.is_empty() {
        return Ok(Vec::new());
    }
    let mut ids = HashMap::new();
    let mut encoded = Vec::with_capacity(values.len());
    for value in values {
        let next = ids.len();
        encoded.push(*ids.entry(value).or_insert(next));
    }
    let width = values.len().isqrt().max(1);
    let mut order: Vec<_> = (0..queries.len()).collect();
    order.sort_unstable_by_key(|&i| {
        let (left, right) = queries[i];
        let block = left / width;
        (
            block,
            if block.is_multiple_of(2) {
                right
            } else {
                usize::MAX - right
            },
        )
    });
    let mut frequency = vec![0usize; ids.len()];
    let mut answers = vec![0; queries.len()];
    let (mut left, mut right, mut distinct) = (0, 0, 0);
    for i in order {
        let (target_left, target_right) = queries[i];
        // Expande antes de contrair para nunca remover um índice ausente.
        while left > target_left {
            left -= 1;
            add(encoded[left], &mut frequency, &mut distinct);
        }
        while right < target_right {
            add(encoded[right], &mut frequency, &mut distinct);
            right += 1;
        }
        while left < target_left {
            remove(encoded[left], &mut frequency, &mut distinct);
            left += 1;
        }
        while right > target_right {
            right -= 1;
            remove(encoded[right], &mut frequency, &mut distinct);
        }
        answers[i] = distinct;
    }
    Ok(answers)
}
fn add(id: usize, frequency: &mut [usize], distinct: &mut usize) {
    if frequency[id] == 0 {
        *distinct += 1;
    }
    frequency[id] += 1;
}
fn remove(id: usize, frequency: &mut [usize], distinct: &mut usize) {
    frequency[id] -= 1;
    if frequency[id] == 0 {
        *distinct -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::distinct_counts;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    #[test]
    fn empty_and_invalid_queries() {
        assert_eq!(distinct_counts(&[] as &[u8], &[]), Ok(vec![]));
        assert_eq!(
            distinct_counts(&[] as &[u8], &[(0, 0), (0, 0)]),
            Ok(vec![0, 0])
        );
        for query in [(2, 1), (0, 4), (usize::MAX, usize::MAX)] {
            let e = distinct_counts(&[1, 2, 3], &[(0, 0), query]).unwrap_err();
            assert_eq!(e.query_index, 1);
            assert_eq!((e.left, e.right), query);
        }
    }
    #[test]
    fn exhaustive_arrays_all_ranges_in_reverse_order() {
        for n in 0..=7 {
            let queries: Vec<_> = (0..=n)
                .rev()
                .flat_map(|l| (l..=n).rev().map(move |r| (l, r)))
                .collect();
            for mut code in 0..3usize.pow(n as u32) {
                let mut values = vec![0; n];
                for value in &mut values {
                    *value = (code % 3) as i64 - 1;
                    code /= 3;
                }
                let expected: Vec<_> = queries
                    .iter()
                    .map(|&(l, r)| values[l..r].iter().collect::<HashSet<_>>().len())
                    .collect();
                assert_eq!(distinct_counts(&values, &queries), Ok(expected));
            }
        }
    }
    #[derive(Eq, PartialEq)]
    struct Colliding(String);
    impl Hash for Colliding {
        fn hash<H: Hasher>(&self, state: &mut H) {
            0u8.hash(state);
        }
    }
    #[test]
    fn nonclone_colliding_unicode_keys_and_repeated_queries() {
        let values = ["🦀", "a\0b", "🦀", "中"].map(|s| Colliding(s.to_owned()));
        let queries = [(3, 4), (0, 4), (2, 2), (1, 3), (0, 4)];
        assert_eq!(distinct_counts(&values, &queries), Ok(vec![1, 3, 0, 2, 3]));
    }
    #[test]
    fn large_deterministic_windows_against_hashset() {
        let values: Vec<_> = (0..20_000).map(|i| (i * 137 + i / 13) % 257).collect();
        let mut queries = Vec::new();
        for i in 0..2000 {
            let a = (i * 7919) % (values.len() + 1);
            let b = (i * 137 + 7) % (values.len() + 1);
            queries.push((a.min(b), a.max(b)));
        }
        let expected: Vec<_> = queries
            .iter()
            .map(|&(l, r)| values[l..r].iter().collect::<HashSet<_>>().len())
            .collect();
        assert_eq!(distinct_counts(&values, &queries), Ok(expected));
    }
}
