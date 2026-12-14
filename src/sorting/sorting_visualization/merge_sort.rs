pub fn merge_sort<T: Ord + Clone>(elements: &mut [T]) {
    if elements.len() <= 1 {
        return;
    }

    let middle = elements.len() / 2;

    merge_sort(&mut elements[..middle]);
    merge_sort(&mut elements[middle..]);

    let left = elements[..middle].to_vec();
    let right = elements[middle..].to_vec();

    let mut left_index = 0;
    let mut right_index = 0;
    let mut elements_index = 0;

    while left_index < left.len() && right_index < right.len() {
        if left[left_index] <= right[right_index] {
            elements[elements_index] = left[left_index].clone();
            left_index += 1;
        } else {
            elements[elements_index] = right[right_index].clone();
            right_index += 1;
        }

        elements_index += 1;
    }

    while left_index < left.len() {
        elements[elements_index] = left[left_index].clone();
        left_index += 1;
        elements_index += 1;
    }

    while right_index < right.len() {
        elements[elements_index] = right[right_index].clone();
        right_index += 1;
        elements_index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::merge_sort;

    #[test]
    fn test_empty() {
        let mut values: [i32; 0] = [];
        merge_sort(&mut values);
        assert_eq!(values, []);
    }

    #[test]
    fn test_single_element() {
        let mut values = [42];
        merge_sort(&mut values);
        assert_eq!(values, [42]);
    }

    #[test]
    fn test_already_sorted() {
        let mut values = [1, 2, 3, 4, 5];
        merge_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse_sorted() {
        let mut values = [5, 4, 3, 2, 1];
        merge_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_unsorted_mixed_values() {
        let mut values = [9, 1, 5, 3, 7, 2, 8, 4, 6];
        merge_sort(&mut values);
        assert_eq!(values, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn test_negative_numbers() {
        let mut values = [-3, 0, -10, 7, -1, 2];
        merge_sort(&mut values);
        assert_eq!(values, [-10, -3, -1, 0, 2, 7]);
    }

    #[test]
    fn test_duplicate_values() {
        let mut values = [4, 2, 2, 1, 3, 4, 1];
        merge_sort(&mut values);
        assert_eq!(values, [1, 1, 2, 2, 3, 4, 4]);
    }

    #[test]
    fn test_all_equal_values() {
        let mut values = [7, 7, 7, 7, 7];
        merge_sort(&mut values);
        assert_eq!(values, [7, 7, 7, 7, 7]);
    }

    #[test]
    fn test_integer_boundaries() {
        let mut values = [i32::MAX, i32::MIN, 0, -1, 1];
        merge_sort(&mut values);
        assert_eq!(values, [i32::MIN, -1, 0, 1, i32::MAX]);
    }

    #[test]
    fn test_characters() {
        let mut values = ['d', 'a', 'c', 'b'];
        merge_sort(&mut values);
        assert_eq!(values, ['a', 'b', 'c', 'd']);
    }
}

// Versão instrumentada para a visualização.
// Todas as etapas registram o vetor completo.
pub(super) fn merge_sort_with_trace(
    elements: &mut [i32],
    steps: &mut Vec<super::SortStep>,
) {
    if elements.len() <= 1 {
        return;
    }

    merge_sort_range_with_trace(
        elements,
        0,
        elements.len() - 1,
        steps,
    );
}

fn merge_sort_range_with_trace(
    elements: &mut [i32],
    low: usize,
    high: usize,
    steps: &mut Vec<super::SortStep>,
) {
    if low >= high {
        return;
    }

    let middle = low + (high - low) / 2;

    merge_sort_range_with_trace(
        elements,
        low,
        middle,
        steps,
    );

    merge_sort_range_with_trace(
        elements,
        middle + 1,
        high,
        steps,
    );

    merge_with_trace(elements, low, middle, high, steps);
}

fn find_unconsumed_index(
    elements: &[i32],
    start: usize,
    end: usize,
    target_val: i32,
    used: &[bool],
) -> Option<usize> {
    (start..=end).find(|&idx| !used[idx] && elements[idx] == target_val)
}

fn merge_with_trace(
    elements: &mut [i32],
    low: usize,
    middle: usize,
    high: usize,
    steps: &mut Vec<super::SortStep>,
) {
    let left_vals: Vec<i32> = elements[low..=middle].to_vec();
    let right_vals: Vec<i32> = elements[middle + 1..=high].to_vec();

    // Marca posições no intervalo [low..=high] já consumidas durante a intercalação.
    let mut used = vec![false; high + 1];

    let mut left_index = 0;
    let mut right_index = 0;
    let mut target_index = low;

    while left_index < left_vals.len() && right_index < right_vals.len() {
        let left_val = left_vals[left_index];
        let right_val = right_vals[right_index];

        let left_pos = find_unconsumed_index(elements, low, high, left_val, &used);
        let right_pos = find_unconsumed_index(elements, low, high, right_val, &used);

        let compared_indices: Vec<usize> = match (left_pos, right_pos) {
            (Some(l), Some(r)) if l != r => vec![l, r],
            (Some(l), _) => vec![l],
            (_, Some(r)) => vec![r],
            _ => vec![],
        };

        super::record(
            elements,
            &compared_indices,
            &[],
            "Comparando elementos das duas metades",
            steps,
        );

        let chosen_val = if left_val <= right_val {
            if let Some(src_pos) = left_pos {
                used[src_pos] = true;
            }
            left_index += 1;
            left_val
        } else {
            if let Some(src_pos) = right_pos {
                used[src_pos] = true;
            }
            right_index += 1;
            right_val
        };

        elements[target_index] = chosen_val;

        super::record(
            elements,
            &[],
            &[target_index],
            "Escrevendo elemento na posição correta",
            steps,
        );

        target_index += 1;
    }

    while left_index < left_vals.len() {
        let left_val = left_vals[left_index];
        if let Some(src_pos) = find_unconsumed_index(elements, low, high, left_val, &used) {
            used[src_pos] = true;
        }
        elements[target_index] = left_val;

        super::record(
            elements,
            &[],
            &[target_index],
            "Copiando elemento restante da metade esquerda",
            steps,
        );

        left_index += 1;
        target_index += 1;
    }

    while right_index < right_vals.len() {
        let right_val = right_vals[right_index];
        if let Some(src_pos) = find_unconsumed_index(elements, low, high, right_val, &used) {
            used[src_pos] = true;
        }
        elements[target_index] = right_val;

        super::record(
            elements,
            &[],
            &[target_index],
            "Copiando elemento restante da metade direita",
            steps,
        );

        right_index += 1;
        target_index += 1;
    }
}