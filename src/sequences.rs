//! Algoritmos sobre subsequências que preservam a ordem da entrada.

/// Retorna os índices originais de uma maior subsequência estritamente crescente.
///
/// Os índices estão em ordem crescente. Uma fatia vazia produz um vetor vazio.
/// A função compara os elementos por referência. Em caso de terminações iguais
/// para um mesmo comprimento, o índice mais recente substitui o anterior.
/// Os predecessores já registrados continuam apontando para os índices originais.
///
/// Para `n` elementos e uma resposta de comprimento `k`, a busca faz
/// O(n log(k + 1)) comparações. A memória auxiliar é O(n) e a reconstrução
/// leva O(k).
///
/// ```
/// use estruturas_de_dados_2::sequences::longest_increasing_subsequence;
///
/// let indices = longest_increasing_subsequence(&[2, 5, 1, 7, 4]);
/// assert_eq!(indices, [0, 1, 3]);
/// ```
pub fn longest_increasing_subsequence<T: Ord>(values: &[T]) -> Vec<usize> {
    let mut tails: Vec<usize> = Vec::new();
    let mut predecessors = Vec::with_capacity(values.len());

    for (index, value) in values.iter().enumerate() {
        let (mut low, mut high) = (0, tails.len());
        while low < high {
            let mid = low + (high - low) / 2;
            if values[tails[mid]] < *value {
                low = mid + 1;
            } else {
                high = mid;
            }
        }

        // Capture a terminação anterior enquanto ela ainda pertence ao prefixo.
        predecessors.push(low.checked_sub(1).map(|slot| tails[slot]));
        if low == tails.len() {
            tails.push(index);
        } else {
            tails[low] = index;
        }
    }

    let mut current = tails.last().copied();
    let mut indices = Vec::with_capacity(tails.len());
    while let Some(index) = current {
        indices.push(index);
        current = predecessors[index];
    }
    indices.reverse();
    indices
}

#[cfg(test)]
mod tests {
    use super::longest_increasing_subsequence;

    fn assert_valid<T: Ord>(values: &[T], indices: &[usize]) {
        assert!(indices.iter().all(|&index| index < values.len()));
        for pair in indices.windows(2) {
            assert!(pair[0] < pair[1]);
            assert!(values[pair[0]] < values[pair[1]]);
        }
    }

    // Comprimento ótimo terminando em cada posição, por inspeção de todo o prefixo.
    fn quadratic_length(values: &[i32]) -> usize {
        let mut lengths = vec![1; values.len()];
        for i in 0..values.len() {
            for j in 0..i {
                if values[j] < values[i] {
                    lengths[i] = lengths[i].max(lengths[j] + 1);
                }
            }
        }
        lengths.into_iter().max().unwrap_or(0)
    }

    fn compare_with_oracle(values: &[i32]) {
        let indices = longest_increasing_subsequence(values);
        assert_valid(values, &indices);
        assert_eq!(indices.len(), quadratic_length(values), "{values:?}");
    }

    #[test]
    fn boundary_cases_and_ties() {
        for (values, expected) in [
            (&[][..], &[][..]),
            (&[7], &[0]),
            (&[-3, -1, 2, 4], &[0, 1, 2, 3]),
            (&[4, 2, -1, -3], &[3]),
            (&[7, 7, 7], &[2]),
            (&[1, 2, 2, 3], &[0, 2, 3]),
            (&[1, 3, 2, 4], &[0, 2, 3]),
        ] {
            let indices = longest_increasing_subsequence(values);
            assert_valid(values, &indices);
            assert_eq!(indices, expected);
        }
    }

    #[test]
    fn reconstructs_using_historical_tails_without_copying_elements() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
        struct Key(i32);

        let values = [2, 5, 1, 7, 4].map(Key);
        let indices = longest_increasing_subsequence(&values);
        assert_valid(&values, &indices);
        // As terminações finais estão nos índices [2, 4, 3].
        assert_eq!(indices, [0, 1, 3]);
        assert_eq!(values, [2, 5, 1, 7, 4].map(Key));
    }

    #[test]
    fn exhaustive_small_inputs_match_quadratic_oracle() {
        for len in 0..=8 {
            for mut code in 0..3usize.pow(len) {
                let mut values = Vec::new();
                for _ in 0..len {
                    values.push((code % 3) as i32 - 1);
                    code /= 3;
                }
                compare_with_oracle(&values);
            }
        }
    }

    #[test]
    fn seeded_inputs_match_quadratic_oracle() {
        let mut state = 0xC05A_2026_u32;
        for len in 64..192 {
            let values: Vec<_> = (0..len)
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    ((state >> 16) % 61) as i32 - 30
                })
                .collect();
            compare_with_oracle(&values);
        }
    }

    #[test]
    fn large_descending_pairs_have_one_choice_per_pair() {
        let pairs = 50_000;
        let values: Vec<_> = (0..pairs).flat_map(|i| [2 * i + 1, 2 * i]).collect();
        let indices = longest_increasing_subsequence(&values);
        assert_valid(&values, &indices);
        assert_eq!(indices.len(), pairs);
    }
}
