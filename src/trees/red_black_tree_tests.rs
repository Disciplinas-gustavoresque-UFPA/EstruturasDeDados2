use super::*;
use std::collections::BTreeSet;
use std::fmt::Debug;

// Valida ordem BST, raiz preta, ausência de vermelho-vermelho, altura negra e contagem de nós.
fn assert_rb_invariants<T: Ord + Debug>(tree: &RedBlackTree<T>) {
    if let Some(root) = tree.root.as_deref() {
        assert_eq!(root.color, Color::Black, "a raiz deve ser sempre preta");
    }

    let (count, _black_height, max_height) = validate_node(&tree.root, None, None);
    assert_eq!(
        count,
        tree.len(),
        "len() deve corresponder ao número real de nós"
    );

    if count > 0 {
        let max_allowed_height = 2 * ((count + 1).ilog2() as usize);
        assert!(
            max_height <= max_allowed_height,
            "altura {max_height} excedeu o limite teórico {max_allowed_height} para {count} nós"
        );
    }
}

fn validate_node<'a, T: Ord + Debug>(
    node: &'a Option<Box<Node<T>>>,
    min: Option<&'a T>,
    max: Option<&'a T>,
) -> (usize, usize, usize) {
    let Some(n) = node.as_deref() else {
        return (0, 1, 0);
    };

    if let Some(min_val) = min {
        assert!(
            &n.value > min_val,
            "violação BST: {:?} deveria ser maior que {:?}",
            n.value,
            min_val
        );
    }
    if let Some(max_val) = max {
        assert!(
            &n.value < max_val,
            "violação BST: {:?} deveria ser menor que {:?}",
            n.value,
            max_val
        );
    }

    if n.color == Color::Red {
        assert!(
            !RedBlackTree::is_red(&n.left),
            "violação vermelho-vermelho à esquerda de {:?}",
            n.value
        );
        assert!(
            !RedBlackTree::is_red(&n.right),
            "violação vermelho-vermelho à direita de {:?}",
            n.value
        );
    }

    let (left_count, left_bh, left_h) = validate_node(&n.left, min, Some(&n.value));
    let (right_count, right_bh, right_h) = validate_node(&n.right, Some(&n.value), max);

    assert_eq!(
        left_bh, right_bh,
        "altura negra divergente no nó {:?}: esquerda={left_bh}, direita={right_bh}",
        n.value
    );

    let black_height = left_bh + usize::from(n.color == Color::Black);
    let height = 1 + left_h.max(right_h);
    (1 + left_count + right_count, black_height, height)
}

#[test]
fn empty_tree() {
    let tree: RedBlackTree<i32> = RedBlackTree::new();
    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert!(!tree.contains(&42));
    assert_eq!(format!("{tree}"), "");
    assert_rb_invariants(&tree);

    let default_tree: RedBlackTree<i32> = RedBlackTree::default();
    assert!(default_tree.is_empty());
    assert_eq!(default_tree.len(), 0);
}

#[test]
fn single_element() {
    let mut tree = RedBlackTree::new();
    tree.insert(10);

    assert!(!tree.is_empty());
    assert_eq!(tree.len(), 1);
    assert!(tree.contains(&10));
    assert!(!tree.contains(&5));
    assert_eq!(format!("{tree}"), "10(B)\n");
    assert_rb_invariants(&tree);
}

#[test]
fn duplicate_insertions_are_ignored() {
    let mut tree = RedBlackTree::new();
    for v in [10, 5, 15, 10, 5, 15, 10] {
        tree.insert(v);
        assert_rb_invariants(&tree);
    }

    assert_eq!(tree.len(), 3);
    assert!(tree.contains(&5));
    assert!(tree.contains(&10));
    assert!(tree.contains(&15));
}

#[test]
fn sample_sequence_and_display() {
    let mut tree = RedBlackTree::new();
    let values = [7, 2, 11, 1, 5, 8, 14, 4, 15];

    for v in values {
        tree.insert(v);
        assert_rb_invariants(&tree);
    }

    assert_eq!(tree.len(), values.len());
    for v in values {
        assert!(tree.contains(&v));
    }
    assert!(!tree.contains(&0));
    assert!(!tree.contains(&99));

    let formatted = format!("{tree}");
    for v in values {
        assert!(
            formatted.contains(&format!("{v}(B)")) || formatted.contains(&format!("{v}(R)")),
            "saída Display deveria conter o valor {v}: {formatted}"
        );
    }
    assert!(!format!("{tree:?}").is_empty());
}

#[test]
fn ascending_insertions_worst_case() {
    let mut tree = RedBlackTree::new();
    for v in 0..1_000 {
        tree.insert(v);
        if v < 200 {
            assert_rb_invariants(&tree);
        }
    }

    assert_rb_invariants(&tree);
    assert_eq!(tree.len(), 1_000);
    for v in 0..1_000 {
        assert!(tree.contains(&v));
    }
    assert!(!tree.contains(&-1));
    assert!(!tree.contains(&1_000));
}

#[test]
fn descending_insertions_worst_case() {
    let mut tree = RedBlackTree::new();
    for (i, v) in (0..1_000).rev().enumerate() {
        tree.insert(v);
        if i < 200 {
            assert_rb_invariants(&tree);
        }
    }

    assert_rb_invariants(&tree);
    assert_eq!(tree.len(), 1_000);
    for v in 0..1_000 {
        assert!(tree.contains(&v));
    }
    assert!(!tree.contains(&-1));
    assert!(!tree.contains(&1_000));
}

#[test]
fn works_with_non_display_type() {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct NonDisplayKey(i32);

    let mut tree = RedBlackTree::new();
    for v in [30, 10, 20, 40, 25] {
        tree.insert(NonDisplayKey(v));
    }

    assert_eq!(tree.len(), 5);
    assert!(tree.contains(&NonDisplayKey(25)));
    assert!(!tree.contains(&NonDisplayKey(99)));
    assert_rb_invariants(&tree);
}

#[test]
fn stress_pseudo_random_insertions() {
    let mut tree = RedBlackTree::new();
    let mut expected = BTreeSet::new();

    // Gerador xorshift64 determinístico.
    let mut state: u64 = 0x5EED_CAFE_1234_5678;
    for step in 0..10_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let value = (state % 5_000) as i32;

        tree.insert(value);
        expected.insert(value);

        if step < 300 || step % 1_000 == 0 {
            assert_rb_invariants(&tree);
        }
    }

    assert_rb_invariants(&tree);
    assert_eq!(tree.len(), expected.len());
    for v in 0..5_000 {
        assert_eq!(tree.contains(&v), expected.contains(&v));
    }
}
