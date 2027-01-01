/// Conta os pares de índices `i < j` para os quais `values[i] > values[j]`.
///
/// A entrada é apenas emprestada. Valores iguais não contribuem para a
/// contagem. Por exemplo, `count_inversions(&[2, 2, 1])` devolve `2`.
///
/// Usa O(n) índices auxiliares e O(log n) quadros de pilha. Com comparações
/// de custo constante, leva Θ(n) em entrada ordenada e O(n log n) no pior caso.
pub fn count_inversions<T: Ord>(values: &[T]) -> u128 {
    if values.len() < 2 {
        return 0;
    }
    let mut order: Vec<usize> = (0..values.len()).collect();
    let mut scratch = vec![0; values.len()];
    sort_and_count(values, &mut order, &mut scratch)
}

fn sort_and_count<T: Ord>(values: &[T], order: &mut [usize], scratch: &mut [usize]) -> u128 {
    if order.len() < 2 {
        return 0;
    }
    let mid = order.len() / 2;
    let (left, right) = order.split_at_mut(mid);
    let (left_scratch, right_scratch) = scratch.split_at_mut(mid);
    let mut count =
        sort_and_count(values, left, left_scratch) + sort_and_count(values, right, right_scratch);

    if values[left[mid - 1]] <= values[right[0]] {
        return count;
    }

    let (mut i, mut j) = (0, 0);
    for dest in scratch.iter_mut() {
        if j < right.len() && (i == left.len() || values[right[j]] < values[left[i]]) {
            *dest = right[j];
            // A direita precede todos os índices restantes da esquerda em valor.
            count += (left.len() - i) as u128;
            j += 1;
        } else {
            *dest = left[i];
            i += 1;
        }
    }
    order.copy_from_slice(scratch);
    count
}

#[cfg(test)]
mod tests {
    use super::count_inversions;

    fn quadratic(values: &[i32]) -> u128 {
        let mut count = 0;
        for (i, value) in values.iter().enumerate() {
            for later in &values[i + 1..] {
                if value > later {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn covers_boundaries_ties_and_cross_inversions() {
        for (values, expected) in [
            (&[][..], 0),
            (&[42], 0),
            (&[-3, -1, 0, 4], 0),
            (&[7, 7, 7, 7], 0),
            (&[3, 4, 1, 2], 4),
            (&[2, -1, 2, -1, 0], 5),
        ] {
            assert_eq!(count_inversions(values), expected, "{values:?}");
        }
    }

    #[test]
    fn preserves_non_clone_elements_in_their_original_order() {
        #[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
        struct Key(i32);

        let keys = [Key(4), Key(1), Key(4), Key(-2)];
        assert_eq!(count_inversions(&keys), 4);
        assert_eq!(keys, [Key(4), Key(1), Key(4), Key(-2)]);
    }

    #[test]
    fn exhaustive_ternary_inputs_match_quadratic_count() {
        for len in 0..=7 {
            let mut values = vec![0; len];
            for mut code in 0..3_usize.pow(len as u32) {
                for v in &mut values {
                    *v = (code % 3) as i32 - 1;
                    code /= 3;
                }
                assert_eq!(count_inversions(&values), quadratic(&values), "{values:?}");
            }
        }
    }

    #[test]
    fn seeded_inputs_match_quadratic_count() {
        let mut state = 0x53ae_17c9_u32;
        for len in [31, 32, 33, 63, 64, 65, 127, 128, 129] {
            for _ in 0..8 {
                let values: Vec<_> = (0..len)
                    .map(|_| {
                        state ^= state << 13;
                        state ^= state >> 17;
                        state ^= state << 5;
                        (state % 41) as i32 - 20
                    })
                    .collect();
                assert_eq!(count_inversions(&values), quadratic(&values), "{values:?}");
            }
        }
    }

    #[test]
    fn descending_count_exceeds_u32() {
        let values: Vec<_> = (0..100_000).rev().collect();
        let n = values.len() as u128;
        let expected = n * (n - 1) / 2;
        assert!(expected > u128::from(u32::MAX));
        assert_eq!(count_inversions(&values), expected);
    }
}
