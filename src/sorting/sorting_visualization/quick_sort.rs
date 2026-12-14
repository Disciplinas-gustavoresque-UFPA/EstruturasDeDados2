pub fn quick_sort<T: Ord>(elements: &mut [T]) {
    if elements.len() <= 1 {
        return;
    }

    let pivot_index = partition(elements, 0, elements.len() - 1);

    if pivot_index > 0 {
        quick_sort(&mut elements[..pivot_index]);
    }

    if pivot_index + 1 < elements.len() {
        quick_sort(&mut elements[pivot_index + 1..]);
    }
}

// Particionamento de Lomuto: utiliza o último elemento
// do intervalo como pivô.
fn partition<T: Ord>(
    elements: &mut [T],
    low: usize,
    high: usize,
) -> usize {
    let mut pivot_position = low;

    for current in low..high {
        if elements[current] <= elements[high] {
            elements.swap(pivot_position, current);
            pivot_position += 1;
        }
    }

    elements.swap(pivot_position, high);

    pivot_position
}

#[cfg(test)]
mod tests {
    use super::quick_sort;

    #[test]
    fn test_empty() {
        let mut values: [i32; 0] = [];
        quick_sort(&mut values);
        assert_eq!(values, []);
    }

    #[test]
    fn test_single_element() {
        let mut values = [42];
        quick_sort(&mut values);
        assert_eq!(values, [42]);
    }

    #[test]
    fn test_two_sorted_elements() {
        let mut values = [1, 2];
        quick_sort(&mut values);
        assert_eq!(values, [1, 2]);
    }

    #[test]
    fn test_two_reverse_sorted_elements() {
        let mut values = [2, 1];
        quick_sort(&mut values);
        assert_eq!(values, [1, 2]);
    }

    #[test]
    fn test_already_sorted() {
        let mut values = [1, 2, 3, 4, 5];
        quick_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse_sorted() {
        let mut values = [5, 4, 3, 2, 1];
        quick_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_unsorted_mixed_values() {
        let mut values = [9, 1, 5, 3, 7, 2, 8, 4, 6];
        quick_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn test_negative_numbers() {
        let mut values = [-3, 0, -10, 7, -1, 2];
        quick_sort(&mut values);
        assert_eq!(values, [-10, -3, -1, 0, 2, 7]);
    }

    #[test]
    fn test_duplicate_values() {
        let mut values = [4, 2, 2, 1, 3, 4, 1];
        quick_sort(&mut values);
        assert_eq!(values, [1, 1, 2, 2, 3, 4, 4]);
    }

    #[test]
    fn test_all_equal_values() {
        let mut values = [7, 7, 7, 7, 7];
        quick_sort(&mut values);
        assert_eq!(values, [7, 7, 7, 7, 7]);
    }

    #[test]
    fn test_integer_boundaries() {
        let mut values = [i32::MAX, i32::MIN, 0, -1, 1];
        quick_sort(&mut values);
        assert_eq!(values, [i32::MIN, -1, 0, 1, i32::MAX]);
    }

    #[test]
    fn test_characters() {
        let mut values = ['d', 'a', 'c', 'b'];
        quick_sort(&mut values);
        assert_eq!(values, ['a', 'b', 'c', 'd']);
    }

    #[test]
    fn test_trace_35_elements_sorted_reverse_and_equal() {
        let mut steps = Vec::new();

        let mut sorted: Vec<i32> = (1..=35).collect();
        assert!(super::quick_sort_with_trace(&mut sorted, &mut steps, 0).is_ok());
        assert_eq!(sorted, (1..=35).collect::<Vec<i32>>());

        let mut reverse: Vec<i32> = (1..=35).rev().collect();
        assert!(super::quick_sort_with_trace(&mut reverse, &mut steps, 0).is_ok());
        assert_eq!(reverse, (1..=35).collect::<Vec<i32>>());

        let mut equal = vec![7; 35];
        assert!(super::quick_sort_with_trace(&mut equal, &mut steps, 0).is_ok());
        assert_eq!(equal, vec![7; 35]);

        assert!(steps.iter().any(|s| s.pivot.is_some() && s.active_range.is_some()));
    }
}

// Versão instrumentada para a visualização.
// O vetor completo é mantido em todas as etapas.
pub(super) fn quick_sort_with_trace(
    elements: &mut [i32],
    steps: &mut Vec<super::SortStep>,
    depth: usize,
) -> Result<(), String> {
    if elements.len() <= 1 {
        return Ok(());
    }

    quick_sort_range_with_trace(
        elements,
        0,
        elements.len() - 1,
        steps,
        depth,
    )
}

fn select_median_of_three_pivot(elements: &mut [i32], low: usize, high: usize) {
    let mid = low + (high - low) / 2;

    if elements[low] > elements[mid] {
        elements.swap(low, mid);
    }
    if elements[low] > elements[high] {
        elements.swap(low, high);
    }
    if elements[mid] > elements[high] {
        elements.swap(mid, high);
    }

    // Move a mediana para `high` para particionamento de Lomuto.
    elements.swap(mid, high);
}

fn quick_sort_range_with_trace(
    elements: &mut [i32],
    mut low: usize,
    mut high: usize,
    steps: &mut Vec<super::SortStep>,
    depth: usize,
) -> Result<(), String> {
    while low < high {
        if depth >= 64 {
            super::record_quick(
                elements,
                &[],
                &[],
                None,
                Some([low, high]),
                "Limite de recursão atingido; demonstração interrompida",
                steps,
            );

            return Err(
                "O Quick Sort atingiu o limite de recursão da demonstração."
                    .to_string(),
            );
        }

        select_median_of_three_pivot(elements, low, high);
        let pivot_index = partition_with_trace(elements, low, high, steps);

        let left_len = pivot_index.saturating_sub(low);
        let right_len = high.saturating_sub(pivot_index);

        // Faz recursão apenas na menor partição para manter profundidade O(log n).
        if left_len < right_len {
            if pivot_index > low {
                quick_sort_range_with_trace(
                    elements,
                    low,
                    pivot_index - 1,
                    steps,
                    depth + 1,
                )?;
            }

            if pivot_index < high {
                low = pivot_index + 1;
            } else {
                break;
            }
        } else {
            if pivot_index < high {
                quick_sort_range_with_trace(
                    elements,
                    pivot_index + 1,
                    high,
                    steps,
                    depth + 1,
                )?;
            }

            if pivot_index > low {
                high = pivot_index - 1;
            } else {
                break;
            }
        }
    }

    Ok(())
}

// Particionamento de Lomuto com registro das etapas.
// low e high são índices do vetor completo.
fn partition_with_trace(
    elements: &mut [i32],
    low: usize,
    high: usize,
    steps: &mut Vec<super::SortStep>,
) -> usize {
    let mut pivot_position = low;

    // Mostra o vetor completo, o intervalo ativo e destaca o pivô em `high`.
    super::record_quick(
        elements,
        &[high],
        &[],
        Some(high),
        Some([low, high]),
        "Selecionando o pivô do intervalo",
        steps,
    );

    for current in low..high {
        super::record_quick(
            elements,
            &[current, high],
            &[],
            Some(high),
            Some([low, high]),
            "Comparando elemento com o pivô",
            steps,
        );

        if elements[current] <= elements[high] {
            elements.swap(pivot_position, current);

            super::record_quick(
                elements,
                &[],
                &[pivot_position, current],
                Some(high),
                Some([low, high]),
                "Troca realizada",
                steps,
            );

            pivot_position += 1;
        }
    }

    // Coloca o pivô na posição definitiva.
    elements.swap(pivot_position, high);

    super::record_quick(
        elements,
        &[],
        &[pivot_position, high],
        Some(pivot_position),
        Some([low, high]),
        "Pivô colocado em sua posição definitiva",
        steps,
    );

    pivot_position
}