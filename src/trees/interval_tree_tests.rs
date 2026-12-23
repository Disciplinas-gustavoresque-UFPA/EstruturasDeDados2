use super::{Interval, IntervalTree};
use std::collections::{BTreeMap, HashSet};

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn gen_range(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }

    fn gen_i32_range(&mut self, min: i32, max: i32) -> i32 {
        let span = (i64::from(max) - i64::from(min) + 1) as usize;
        min + (self.gen_range(span) as i32)
    }
}

/// Verifica todas as invariantes estruturais da Interval Tree:
/// integridade da arena, ordenação BST, balanceamento AVL e metadados `max_high`.
fn assert_invariants<K: Ord + std::fmt::Debug, V>(tree: &IntervalTree<K, V>) {
    assert_eq!(
        tree.nodes.len(),
        tree.len + tree.free_slots.len(),
        "soma de nós ativos e slots livres deve igualar o tamanho da arena"
    );

    let mut visited = HashSet::new();
    let Some(root) = tree.root else {
        assert_eq!(tree.len, 0);
        assert_eq!(tree.height(), 0);
        return;
    };

    let (count, height, _) = verify_subtree(tree, root, None, None, &mut visited);
    assert_eq!(count, tree.len, "contagem real de nós diverge de self.len");
    assert_eq!(height, tree.height(), "altura calculada diverge da raiz");
}

fn verify_subtree<'a, K: Ord + std::fmt::Debug, V>(
    tree: &'a IntervalTree<K, V>,
    idx: usize,
    lower_bound: Option<&'a Interval<K>>,
    upper_bound: Option<&'a Interval<K>>,
    visited: &mut HashSet<usize>,
) -> (usize, usize, &'a K) {
    assert!(
        visited.insert(idx),
        "ciclo ou compartilhamento detectado na arena"
    );

    let node = tree.node(idx);
    assert!(
        node.interval.low <= node.interval.high,
        "intervalo inválido armazenado no nó"
    );

    if let Some(lo) = lower_bound {
        assert!(
            &node.interval > lo,
            "intervalo {:?} viola limite inferior BST {:?}",
            node.interval,
            lo
        );
    }
    if let Some(hi) = upper_bound {
        assert!(
            &node.interval < hi,
            "intervalo {:?} viola limite superior BST {:?}",
            node.interval,
            hi
        );
    }

    let mut count = 1;
    let mut left_h = 0;
    let mut right_h = 0;
    let mut true_max_high = &node.interval.high;
    let mut left_max_node = None;
    let mut right_max_node = None;

    if let Some(left) = node.left {
        let before = visited.len();
        let (lc, lh, l_max) =
            verify_subtree(tree, left, lower_bound, Some(&node.interval), visited);
        assert_eq!(visited.len() - before, lc);
        count += lc;
        left_h = lh;
        left_max_node = Some(tree.node(left).max_high_node);
        if l_max > true_max_high {
            true_max_high = l_max;
        }
    }

    if let Some(right) = node.right {
        let before = visited.len();
        let (rc, rh, r_max) =
            verify_subtree(tree, right, Some(&node.interval), upper_bound, visited);
        assert_eq!(visited.len() - before, rc);
        count += rc;
        right_h = rh;
        right_max_node = Some(tree.node(right).max_high_node);
        if r_max > true_max_high {
            true_max_high = r_max;
        }
    }

    let expected_h = 1 + left_h.max(right_h);
    assert_eq!(
        node.height, expected_h,
        "altura armazenada no nó diverge da altura real"
    );
    assert!(
        left_h.abs_diff(right_h) <= 1,
        "fator de balanceamento AVL violado: left_h={left_h}, right_h={right_h}"
    );

    let valid_max_source = node.max_high_node == idx
        || left_max_node == Some(node.max_high_node)
        || right_max_node == Some(node.max_high_node);
    assert!(
        valid_max_source,
        "max_high_node ({}) não pertence à subárvore de {}",
        node.max_high_node, idx
    );
    assert_eq!(
        tree.max_high(idx),
        true_max_high,
        "max_high armazenado diverge do maior limite superior real da subárvore"
    );

    (count, expected_h, true_max_high)
}

#[test]
fn interval_construction_and_predicates() {
    let a = Interval::new(2, 6);
    let b = Interval::new(6, 10);
    let c = Interval::new(7, 9);
    let p = Interval::point(6);

    assert_eq!(a.low(), &2);
    assert_eq!(a.high(), &6);
    assert_eq!(format!("{a}"), "[2, 6]");
    assert_eq!(Interval::try_new(5, 5), Some(Interval::point(5)));
    assert_eq!(Interval::try_new(6, 5), None);

    // Intervalos fechados que se tocam em um extremo se sobrepõem.
    assert!(a.overlaps(&b));
    assert!(b.overlaps(&a));
    assert!(!a.overlaps(&c));
    assert!(b.overlaps(&c));
    assert!(a.overlaps(&p));
    assert!(b.overlaps(&p));

    assert!(a.contains_point(&2));
    assert!(a.contains_point(&4));
    assert!(a.contains_point(&6));
    assert!(!a.contains_point(&1));
    assert!(!a.contains_point(&7));
}

#[test]
#[should_panic(expected = "low")]
fn interval_new_panics_when_low_greater_than_high() {
    let _ = Interval::new(10, 5);
}

#[test]
fn empty_tree_operations() {
    let mut tree: IntervalTree<i32, &str> = IntervalTree::default();
    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert_eq!(tree.height(), 0);
    assert_eq!(tree.get(&Interval::new(0, 5)), None);
    assert!(!tree.contains(&Interval::new(0, 5)));
    assert!(!tree.has_overlap(&Interval::new(0, 5)));
    assert!(tree.find_overlapping(&Interval::new(0, 5)).is_empty());
    assert!(tree.find_containing_point(&3).is_empty());
    assert_eq!(tree.remove(&Interval::new(0, 5)), None);
    assert_eq!(tree.iter().count(), 0);
    assert_invariants(&tree);

    tree.clear();
    assert!(tree.is_empty());
}

#[test]
fn unit_value_default_and_updates() {
    let mut set_tree: IntervalTree<i32> = IntervalTree::new();
    assert_eq!(set_tree.insert(Interval::new(1, 5), ()), None);
    assert_eq!(set_tree.insert(Interval::new(1, 5), ()), Some(()));
    assert_eq!(set_tree.len(), 1);
    assert!(set_tree.contains(&Interval::new(1, 5)));
    assert_invariants(&set_tree);

    let mut map_tree = IntervalTree::new();
    assert_eq!(map_tree.insert(Interval::new(10, 20), "v1"), None);
    assert_eq!(map_tree.insert(Interval::new(10, 20), "v2"), Some("v1"));
    assert_eq!(map_tree.len(), 1);
    assert_eq!(map_tree.get(&Interval::new(10, 20)), Some(&"v2"));

    if let Some(val) = map_tree.get_mut(&Interval::new(10, 20)) {
        *val = "v3";
    }
    assert_eq!(map_tree.get(&Interval::new(10, 20)), Some(&"v3"));
    assert_invariants(&map_tree);
}

#[test]
fn same_low_tie_breaking_and_point_intervals() {
    let mut tree = IntervalTree::new();
    let intervals = [
        (Interval::new(5, 5), "ponto"),
        (Interval::new(5, 8), "curto"),
        (Interval::new(5, 15), "medio"),
        (Interval::new(5, 30), "longo"),
        (Interval::new(2, 4), "antes"),
        (Interval::new(6, 7), "depois"),
    ];

    for (iv, label) in intervals {
        tree.insert(iv, label);
        assert_invariants(&tree);
    }

    let at_5: Vec<_> = tree
        .find_containing_point(&5)
        .into_iter()
        .map(|(_, &v)| v)
        .collect();
    assert_eq!(at_5, vec!["ponto", "curto", "medio", "longo"]);

    let at_6: Vec<_> = tree
        .find_containing_point(&6)
        .into_iter()
        .map(|(_, &v)| v)
        .collect();
    assert_eq!(at_6, vec!["curto", "medio", "longo", "depois"]);

    let overlap_5_6: Vec<_> = tree
        .find_overlapping(&Interval::new(5, 6))
        .into_iter()
        .map(|(_, &v)| v)
        .collect();
    assert_eq!(
        overlap_5_6,
        vec!["ponto", "curto", "medio", "longo", "depois"]
    );
}

#[test]
fn avl_rotations_and_removal_cases() {
    // Exercita rotações LL, RR, LR e RL explicitamente.
    let cases: [&[i32]; 4] = [
        &[30, 20, 10], // LL
        &[10, 20, 30], // RR
        &[30, 10, 20], // LR
        &[10, 30, 20], // RL
    ];

    for lows in cases {
        let mut tree = IntervalTree::new();
        for &low in lows {
            tree.insert(Interval::new(low, low + 5), low);
            assert_invariants(&tree);
        }
        assert_eq!(tree.height(), 2);
    }

    // Remoção de folha, nó com 1 filho, nó com 2 filhos (sucessor direto e profundo) e raiz.
    let mut tree = IntervalTree::new();
    for low in [50, 25, 75, 10, 35, 60, 90, 55, 65, 85, 95, 52] {
        tree.insert(Interval::new(low, low + 100 - low / 2), low);
        assert_invariants(&tree);
    }

    // Remove nó com dois filhos cujo sucessor é profundo à esquerda na subárvore direita.
    assert_eq!(tree.remove(&Interval::new(50, 125)), Some(50));
    assert_invariants(&tree);

    // Remove nó com dois filhos cujo sucessor é o filho direito imediato.
    assert_eq!(tree.remove(&Interval::new(75, 138)), Some(75));
    assert_invariants(&tree);

    // Remove folha e nó com filho único.
    assert_eq!(tree.remove(&Interval::new(10, 105)), Some(10));
    assert_invariants(&tree);
    assert_eq!(tree.remove(&Interval::new(25, 113)), Some(25));
    assert_invariants(&tree);

    // Remove o restante até esvaziar e verifica reaproveitamento da arena.
    let remaining: Vec<Interval<i32>> = tree.iter().map(|(&iv, _)| iv).collect();
    let arena_peak = tree.nodes.len();
    for iv in remaining {
        assert!(tree.remove(&iv).is_some());
        assert_invariants(&tree);
    }
    assert!(tree.is_empty());

    for i in 0..arena_peak as i32 {
        tree.insert(Interval::new(i, i + 1), i);
    }
    assert_eq!(
        tree.nodes.len(),
        arena_peak,
        "arena deve reutilizar free_slots sem crescer além do pico anterior"
    );
    assert_invariants(&tree);
}

#[test]
fn iterator_and_equality_and_clear() {
    let mut t1 = IntervalTree::new();
    let mut t2 = IntervalTree::new();

    let items = [
        (Interval::new(10, 12), 1),
        (Interval::new(1, 5), 2),
        (Interval::new(5, 8), 3),
        (Interval::new(1, 3), 4),
    ];

    for (iv, v) in items {
        t1.insert(iv, v);
    }
    for &(iv, v) in items.iter().rev() {
        t2.insert(iv, v);
    }

    assert_eq!(t1, t2);

    let mut iter = t1.iter();
    assert_eq!(iter.len(), 4);
    let collected: Vec<_> = (&mut iter).map(|(&iv, &v)| (iv, v)).collect();
    assert_eq!(
        collected,
        vec![
            (Interval::new(1, 3), 4),
            (Interval::new(1, 5), 2),
            (Interval::new(5, 8), 3),
            (Interval::new(10, 12), 1),
        ]
    );
    assert_eq!(iter.len(), 0);
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);

    // IntoIterator para &IntervalTree
    let via_ref: Vec<_> = (&t1).into_iter().map(|(&iv, &v)| (iv, v)).collect();
    assert_eq!(via_ref, collected);

    t1.clear();
    assert!(t1.is_empty());
    assert_eq!(t1.height(), 0);
    assert_ne!(t1, t2);
    t1.insert(Interval::new(0, 1), 99);
    assert_eq!(t1.len(), 1);
    assert_invariants(&t1);
}

#[test]
fn supports_non_clone_key_type() {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct NonCloneKey(i32);

    let mut tree = IntervalTree::new();
    tree.insert(Interval::new(NonCloneKey(1), NonCloneKey(10)), "a");
    tree.insert(Interval::new(NonCloneKey(5), NonCloneKey(20)), "b");
    tree.insert(Interval::new(NonCloneKey(15), NonCloneKey(25)), "c");
    assert_invariants(&tree);

    let hits: Vec<_> = tree
        .find_containing_point(&NonCloneKey(12))
        .into_iter()
        .map(|(_, &v)| v)
        .collect();
    assert_eq!(hits, vec!["b"]);

    assert_eq!(
        tree.remove(&Interval::new(NonCloneKey(5), NonCloneKey(20))),
        Some("b")
    );
    assert_invariants(&tree);
}

#[test]
fn best_and_worst_case_shapes() {
    // Pior caso de uma BST desbalanceada (inserção estritamente crescente e decrescente):
    // a AVL deve manter altura logarítmica.
    let n = 4_095;
    let mut asc = IntervalTree::new();
    let mut desc = IntervalTree::new();

    for i in 0..n {
        asc.insert(Interval::new(i * 10, i * 10 + 5), i);
        let j = n - 1 - i;
        desc.insert(Interval::new(j * 10, j * 10 + 5), j);
    }

    assert_invariants(&asc);
    assert_invariants(&desc);
    assert_eq!(asc, desc);

    // Limite teórico de AVL: h <= 1.44 * log2(n + 2) (~17 para n = 4095).
    assert!(asc.height() <= 17, "altura inesperada: {}", asc.height());
    assert!(desc.height() <= 17, "altura inesperada: {}", desc.height());

    // Melhor caso de consulta: nenhum intervalo se sobrepõe (poda imediata).
    assert!(!asc.has_overlap(&Interval::new(-100, -1)));
    assert!(asc.find_overlapping(&Interval::new(6, 9)).is_empty());
    assert!(asc.find_containing_point(&7).is_empty());

    // Pior caso de consulta (k = n): todos os intervalos aninhados contêm o ponto central.
    let mut nested = IntervalTree::new();
    for i in 0..500 {
        nested.insert(Interval::new(-500 + i, 500 - i), i);
    }
    assert_invariants(&nested);
    assert_eq!(nested.find_containing_point(&0).len(), 500);
    assert_eq!(nested.find_overlapping(&Interval::new(-1, 1)).len(), 500);
}

#[test]
fn differential_against_btreemap_reference() {
    let mut rng = Rng::new(0x153_CAFE_BABE_1234);
    let mut tree = IntervalTree::new();
    let mut reference: BTreeMap<Interval<i32>, usize> = BTreeMap::new();

    for step in 0..1_500 {
        let op = rng.gen_range(10);
        let a = rng.gen_i32_range(-80, 80);
        let b = rng.gen_i32_range(-80, 80);
        let interval = Interval::new(a.min(b), a.max(b));

        match op {
            // Inserção / atualização (50%)
            0..=4 => {
                assert_eq!(
                    tree.insert(interval, step),
                    reference.insert(interval, step)
                );
            }
            // Remoção de existente ou aleatório (30%)
            5..=7 => {
                let target = if !reference.is_empty() && rng.gen_range(2) == 0 {
                    let pick = rng.gen_range(reference.len());
                    *reference.keys().nth(pick).unwrap()
                } else {
                    interval
                };
                assert_eq!(tree.remove(&target), reference.remove(&target));
            }
            // Consultas de sobreposição e ponto (20%)
            _ => {
                let got_overlap: Vec<_> = tree
                    .find_overlapping(&interval)
                    .into_iter()
                    .map(|(&iv, &v)| (iv, v))
                    .collect();
                let exp_overlap: Vec<_> = reference
                    .iter()
                    .filter(|(iv, _)| iv.overlaps(&interval))
                    .map(|(&iv, &v)| (iv, v))
                    .collect();
                assert_eq!(got_overlap, exp_overlap);
                assert_eq!(tree.has_overlap(&interval), !exp_overlap.is_empty());

                let point = rng.gen_i32_range(-90, 90);
                let got_point: Vec<_> = tree
                    .find_containing_point(&point)
                    .into_iter()
                    .map(|(&iv, &v)| (iv, v))
                    .collect();
                let exp_point: Vec<_> = reference
                    .iter()
                    .filter(|(iv, _)| iv.contains_point(&point))
                    .map(|(&iv, &v)| (iv, v))
                    .collect();
                assert_eq!(got_point, exp_point);
            }
        }

        if step % 15 == 0 {
            assert_invariants(&tree);
            assert_eq!(tree.len(), reference.len());
        }
    }

    assert_invariants(&tree);
    let tree_all: Vec<_> = tree.iter().map(|(&iv, &v)| (iv, v)).collect();
    let ref_all: Vec<_> = reference.iter().map(|(&iv, &v)| (iv, v)).collect();
    assert_eq!(tree_all, ref_all);
}

#[test]
fn stress_test_large_dataset() {
    let mut rng = Rng::new(0xDEAD_BEEF_0153);
    let mut tree = IntervalTree::new();
    let total = 30_000;

    // Gera intervalos disjuntos de largura fixa + intervalos espalhados aleatoriamente.
    let mut inserted = Vec::with_capacity(total);
    for i in 0..total {
        let low = rng.gen_i32_range(-1_000_000, 1_000_000);
        let width = rng.gen_i32_range(0, 500);
        let iv = Interval::new(low, low + width);
        if tree.insert(iv, i).is_none() {
            inserted.push(iv);
        }
    }

    assert_invariants(&tree);
    assert!(
        tree.height() <= 22,
        "altura AVL acima do esperado para {} elementos: {}",
        tree.len(),
        tree.height()
    );

    // Consultas de ponto e sobreposição em larga escala.
    for _ in 0..2_000 {
        let p = rng.gen_i32_range(-1_000_000, 1_000_500);
        let q = Interval::new(p, p + rng.gen_i32_range(0, 200));
        let hits = tree.find_overlapping(&q);
        assert_eq!(tree.has_overlap(&q), !hits.is_empty());
        for (iv, _) in &hits {
            assert!(iv.overlaps(&q));
        }

        let point_hits = tree.find_containing_point(&p);
        for (iv, _) in &point_hits {
            assert!(iv.contains_point(&p));
        }
    }

    // Remove metade dos intervalos e revalida todas as invariantes.
    let half = inserted.len() / 2;
    for iv in &inserted[..half] {
        assert!(tree.remove(iv).is_some());
    }
    assert_eq!(tree.len(), inserted.len() - half);
    assert_invariants(&tree);
}

#[test]
fn shrink_to_fit_e_clone_compacto_apos_grandes_remocoes() {
    let mut tree = IntervalTree::new();
    for i in 0..20_000i32 {
        tree.insert(Interval::new(i, i + 5), i);
    }
    for i in 0..19_999i32 {
        assert_eq!(tree.remove(&Interval::new(i, i + 5)), Some(i));
    }

    assert_eq!(tree.len(), 1);
    assert_eq!(tree.nodes.len(), 20_000);
    assert_eq!(tree.free_slots.len(), 19_999);
    assert_invariants(&tree);

    // Clone deve produzir arena compacta sem copiar os 19.999 slots vazios.
    let cloned = tree.clone();
    assert_eq!(cloned, tree);
    assert_eq!(cloned.len(), 1);
    assert_eq!(cloned.nodes.len(), 1);
    assert!(cloned.free_slots.is_empty());
    assert_invariants(&cloned);
    assert_eq!(
        cloned.find_containing_point(&20_000),
        vec![(&Interval::new(19_999, 20_004), &19_999)]
    );

    // shrink_to_fit compacta a própria árvore preservando consultas e invariantes.
    tree.shrink_to_fit();
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.nodes.len(), 1);
    assert!(tree.free_slots.is_empty());
    assert!(tree.nodes.capacity() < 20_000);
    assert_invariants(&tree);
    assert_eq!(
        tree.find_containing_point(&20_000),
        vec![(&Interval::new(19_999, 20_004), &19_999)]
    );

    // Novas inserções e remoções após shrink_to_fit continuam consistentes.
    for i in 0..500i32 {
        tree.insert(Interval::new(i * 2, i * 2 + 10), i);
    }
    for i in 0..300i32 {
        tree.remove(&Interval::new(i * 2, i * 2 + 10));
    }
    let before_shrink: Vec<_> = tree.iter().map(|(&iv, &v)| (iv, v)).collect();
    tree.shrink_to_fit();
    assert_eq!(tree.nodes.len(), tree.len());
    assert!(tree.free_slots.is_empty());
    assert_invariants(&tree);
    let after_shrink: Vec<_> = tree.iter().map(|(&iv, &v)| (iv, v)).collect();
    assert_eq!(after_shrink, before_shrink);

    // clear() seguido de shrink_to_fit() libera a capacidade da arena.
    tree.clear();
    tree.shrink_to_fit();
    assert!(tree.is_empty());
    assert_eq!(tree.nodes.capacity(), 0);
    assert_eq!(tree.free_slots.capacity(), 0);
    assert_invariants(&tree);
}
