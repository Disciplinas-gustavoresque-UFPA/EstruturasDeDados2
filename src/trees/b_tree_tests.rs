use super::{BTree, DEFAULT_MIN_DEGREE, Node};
use std::collections::BTreeMap;
use std::ops::Bound;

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
}

fn assert_invariants<K: Ord, V>(tree: &BTree<K, V>) {
    assert!(tree.min_degree >= 2, "grau mínimo deve ser >= 2");

    let Some(root) = tree.root.as_ref() else {
        assert_eq!(tree.len, 0, "árvore sem raiz deve ter len == 0");
        assert_eq!(tree.height(), 0, "árvore vazia deve ter altura 0");
        return;
    };

    let mut leaf_depth: Option<usize> = None;
    let counted = verify_node(root, tree.min_degree, true, 1, None, None, &mut leaf_depth);
    assert_eq!(
        counted, tree.len,
        "contagem real de entradas diverge de self.len"
    );
    assert_eq!(
        leaf_depth,
        Some(tree.height()),
        "profundidade das folhas diverge de self.height()"
    );
}

fn verify_node<'a, K: Ord, V>(
    node: &'a Node<K, V>,
    min_degree: usize,
    is_root: bool,
    depth: usize,
    lower_bound: Option<&'a K>,
    upper_bound: Option<&'a K>,
    leaf_depth: &mut Option<usize>,
) -> usize {
    let max_keys = 2 * min_degree - 1;
    let min_keys = if is_root { 1 } else { min_degree - 1 };

    assert!(
        node.entries.len() >= min_keys && node.entries.len() <= max_keys,
        "nó com {} chaves fora do intervalo permitido [{}..={}] (is_root={})",
        node.entries.len(),
        min_keys,
        max_keys,
        is_root
    );

    for pair in node.entries.windows(2) {
        assert!(
            pair[0].key < pair[1].key,
            "chaves dentro de um nó devem estar em ordem estritamente crescente"
        );
    }

    if let Some(lo) = lower_bound {
        assert!(
            &node.entries[0].key > lo,
            "menor chave do nó viola limite inferior do pai"
        );
    }
    if let Some(hi) = upper_bound {
        assert!(
            &node.entries[node.entries.len() - 1].key < hi,
            "maior chave do nó viola limite superior do pai"
        );
    }

    if node.is_leaf() {
        match *leaf_depth {
            None => *leaf_depth = Some(depth),
            Some(expected) => assert_eq!(
                depth, expected,
                "folhas em profundidades diferentes: {} vs {}",
                depth, expected
            ),
        }
        return node.entries.len();
    }

    assert_eq!(
        node.children.len(),
        node.entries.len() + 1,
        "nó interno deve possuir exatamente entries.len() + 1 filhos"
    );

    let mut total = node.entries.len();
    for (i, child) in node.children.iter().enumerate() {
        let child_lo = if i == 0 {
            lower_bound
        } else {
            Some(&node.entries[i - 1].key)
        };
        let child_hi = if i == node.entries.len() {
            upper_bound
        } else {
            Some(&node.entries[i].key)
        };
        total += verify_node(
            child,
            min_degree,
            false,
            depth + 1,
            child_lo,
            child_hi,
            leaf_depth,
        );
    }
    total
}

#[test]
fn nova_arvore_vazia() {
    let mut tree: BTree<i32, &str> = BTree::new();
    assert_eq!(tree.min_degree(), DEFAULT_MIN_DEGREE);
    assert_eq!(tree.len(), 0);
    assert!(tree.is_empty());
    assert_eq!(tree.height(), 0);
    assert_eq!(tree.search(&10), None);
    assert_eq!(tree.search_mut(&10), None);
    assert!(!tree.contains(&10));
    assert_eq!(tree.remove(&10), None);
    assert_eq!(tree.min(), None);
    assert_eq!(tree.max(), None);
    assert_eq!(tree.iter().next(), None);
    assert_eq!(tree.iter().len(), 0);
    assert_invariants(&tree);
}

#[test]
fn default_equivale_a_new() {
    let tree: BTree<i32, i32> = BTree::default();
    assert_eq!(tree.min_degree(), DEFAULT_MIN_DEGREE);
    assert!(tree.is_empty());
    assert_invariants(&tree);
}

#[test]
#[should_panic(expected = "grau mínimo")]
fn grau_minimo_zero_causa_panic() {
    let _tree: BTree<i32, i32> = BTree::with_min_degree(0);
}

#[test]
#[should_panic(expected = "grau mínimo")]
fn grau_minimo_um_causa_panic() {
    let _tree: BTree<i32, i32> = BTree::with_min_degree(1);
}

#[test]
#[should_panic(expected = "limite suportado")]
fn grau_minimo_overflow_causa_panic() {
    let _tree: BTree<i32, i32> = BTree::with_min_degree(usize::MAX);
}

#[test]
fn insercao_busca_e_atualizacao_basica() {
    let mut tree = BTree::with_min_degree(2);
    assert_eq!(tree.insert(10, "dez"), None);
    assert_eq!(tree.len(), 1);
    assert!(!tree.is_empty());
    assert_eq!(tree.height(), 1);
    assert_eq!(tree.search(&10), Some(&"dez"));
    assert!(tree.contains(&10));
    assert!(!tree.contains(&99));
    assert_eq!(tree.min(), Some((&10, &"dez")));
    assert_eq!(tree.max(), Some((&10, &"dez")));

    assert_eq!(tree.insert(10, "DEZ"), Some("dez"));
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.search(&10), Some(&"DEZ"));

    if let Some(val) = tree.search_mut(&10) {
        *val = "dez_editado";
    }
    assert_eq!(tree.search(&10), Some(&"dez_editado"));
    assert_invariants(&tree);
}

#[test]
fn busca_e_remocao_com_chave_emprestada_str() {
    let mut tree: BTree<String, usize> = BTree::with_min_degree(2);
    for (i, word) in ["delta", "alfa", "charlie", "bravo", "echo", "foxtrot"]
        .into_iter()
        .enumerate()
    {
        tree.insert(word.to_string(), i);
    }

    assert!(tree.contains("charlie"));
    assert_eq!(tree.search("bravo"), Some(&3));
    if let Some(v) = tree.search_mut("alfa") {
        *v = 100;
    }
    assert_eq!(tree.search("alfa"), Some(&100));
    assert_eq!(tree.remove("delta"), Some(0));
    assert!(!tree.contains("delta"));
    assert_invariants(&tree);
}

#[test]
fn suporta_tipos_sem_clone_copy_ou_default() {
    #[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
    struct NonCloneKey(i32);

    #[derive(PartialEq, Eq, Debug)]
    struct NonCloneVal(String);

    let mut tree: BTree<NonCloneKey, NonCloneVal> = BTree::with_min_degree(2);
    for i in [5, 2, 8, 1, 3, 7, 9, 4, 6] {
        assert_eq!(
            tree.insert(NonCloneKey(i), NonCloneVal(format!("v{i}"))),
            None
        );
    }

    assert_eq!(
        tree.search(&NonCloneKey(4)),
        Some(&NonCloneVal("v4".to_string()))
    );
    assert_eq!(
        tree.remove(&NonCloneKey(5)),
        Some(NonCloneVal("v5".to_string()))
    );
    assert_eq!(tree.len(), 8);
    assert_invariants(&tree);
}

#[test]
fn split_crescente_decrescente_e_intercalado_mantem_invariantes() {
    for &t in &[2, 3, 5] {
        let mut asc = BTree::with_min_degree(t);
        for k in 0..120 {
            assert_eq!(asc.insert(k, k * 10), None);
            assert_invariants(&asc);
        }
        assert_eq!(asc.len(), 120);
        assert_eq!(asc.min(), Some((&0, &0)));
        assert_eq!(asc.max(), Some((&119, &1190)));
        assert!(asc.height() >= 2);

        let mut desc = BTree::with_min_degree(t);
        for k in (0..120).rev() {
            assert_eq!(desc.insert(k, k * 10), None);
            assert_invariants(&desc);
        }
        assert_eq!(asc, desc);

        let mut interleaved = BTree::with_min_degree(t);
        for i in 0..60 {
            interleaved.insert(i, i * 10);
            interleaved.insert(119 - i, (119 - i) * 10);
            assert_invariants(&interleaved);
        }
        assert_eq!(asc, interleaved);
    }
}

#[test]
fn atualizar_chave_mediana_durante_split_de_filho_cheio() {
    // Com t = 2, o filho direito fica [30, 40, 50]; atualizar 40 acerta a mediana promovida no split.
    let mut tree = BTree::with_min_degree(2);
    for k in [10, 20, 30, 40, 50] {
        tree.insert(k, k);
    }
    assert_invariants(&tree);

    assert_eq!(tree.insert(40, 400), Some(40));
    assert_eq!(tree.len(), 5);
    assert_eq!(tree.search(&40), Some(&400));
    assert_invariants(&tree);

    let mut small = BTree::with_min_degree(2);
    small.insert(1, 1);
    small.insert(2, 2);
    small.insert(3, 3);
    assert_eq!(small.insert(2, 20), Some(2));
    assert_eq!(small.len(), 3);
    assert_eq!(small.search(&2), Some(&20));
    assert_invariants(&small);
}

#[test]
fn remocao_ate_esvaziar_e_reinsercao() {
    let mut tree = BTree::with_min_degree(2);
    tree.insert(42, "unico");
    assert_eq!(tree.remove(&42), Some("unico"));
    assert!(tree.is_empty());
    assert_eq!(tree.height(), 0);
    assert_eq!(tree.min(), None);
    assert_eq!(tree.max(), None);
    assert_invariants(&tree);

    tree.insert(7, "sete");
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.height(), 1);
    assert_eq!(tree.search(&7), Some(&"sete"));
    assert_invariants(&tree);
}

#[test]
fn remocao_chave_inexistente_com_merge_na_raiz_preserva_invariantes() {
    // Remover chave ausente quando a raiz tem apenas 1 chave e filhos mínimos força merge na raiz.
    let mut tree = BTree::with_min_degree(2);
    for k in [10, 20, 30, 40] {
        tree.insert(k, k);
    }
    assert_eq!(tree.remove(&40), Some(40));
    assert_eq!(tree.height(), 2);
    assert_invariants(&tree);

    assert_eq!(tree.remove(&15), None);
    assert_eq!(tree.len(), 3);
    assert_eq!(tree.height(), 1);
    assert_eq!(
        tree.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
        vec![(10, 10), (20, 20), (30, 30)]
    );
    assert_invariants(&tree);
}

#[test]
fn remocao_em_ordens_crescente_decrescente_e_central() {
    for &t in &[2, 3, 4] {
        let n = 100;

        let mut tree = BTree::with_min_degree(t);
        for k in 0..n {
            tree.insert(k, k);
        }
        for k in 0..n {
            assert_eq!(tree.remove(&k), Some(k));
            assert!(!tree.contains(&k));
            assert_invariants(&tree);
        }
        assert!(tree.is_empty());

        for k in 0..n {
            tree.insert(k, k);
        }
        for k in (0..n).rev() {
            assert_eq!(tree.remove(&k), Some(k));
            assert!(!tree.contains(&k));
            assert_invariants(&tree);
        }
        assert!(tree.is_empty());

        for k in 0..n {
            tree.insert(k, k);
        }
        let mut order = Vec::with_capacity(n as usize);
        let mid = n / 2;
        for d in 0..=mid {
            if mid + d < n {
                order.push(mid + d);
            }
            if d > 0 && mid >= d {
                order.push(mid - d);
            }
        }
        for k in order {
            assert_eq!(tree.remove(&k), Some(k));
            assert_invariants(&tree);
        }
        assert!(tree.is_empty());
    }
}

#[test]
fn remocao_exercita_borrow_de_nos_internos_em_altura_3() {
    let mut tree = BTree::with_min_degree(2);
    for k in 0..40 {
        tree.insert(k, k * 2);
    }
    assert!(tree.height() >= 3);
    assert_invariants(&tree);

    for k in 0..15 {
        assert_eq!(tree.remove(&k), Some(k * 2));
        assert_invariants(&tree);
    }

    for k in 0..15 {
        tree.insert(k, k * 2);
    }
    for k in (25..40).rev() {
        assert_eq!(tree.remove(&k), Some(k * 2));
        assert_invariants(&tree);
    }

    let expected: Vec<(i32, i32)> = (0..25).map(|k| (k, k * 2)).collect();
    let actual: Vec<(i32, i32)> = tree.iter().map(|(&k, &v)| (k, v)).collect();
    assert_eq!(actual, expected);
}

#[test]
fn iterador_ordenado_exact_size_fused_e_into_iter() {
    let items = vec![(50, "c"), (10, "a"), (30, "b"), (70, "d"), (20, "ab")];
    let tree: BTree<i32, &str> = items.into_iter().collect();
    assert_invariants(&tree);

    let mut iter = tree.iter();
    assert_eq!(iter.len(), 5);
    assert_eq!(iter.next(), Some((&10, &"a")));
    assert_eq!(iter.len(), 4);
    assert_eq!(iter.next(), Some((&20, &"ab")));
    assert_eq!(iter.next(), Some((&30, &"b")));
    assert_eq!(iter.next(), Some((&50, &"c")));
    assert_eq!(iter.next(), Some((&70, &"d")));
    assert_eq!(iter.len(), 0);
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);

    assert_eq!(
        tree.keys().copied().collect::<Vec<_>>(),
        vec![10, 20, 30, 50, 70]
    );
    assert_eq!(
        tree.values().copied().collect::<Vec<_>>(),
        vec!["a", "ab", "b", "c", "d"]
    );

    let mut collected = Vec::new();
    for (&k, &v) in &tree {
        collected.push((k, v));
    }
    assert_eq!(
        collected,
        vec![(10, "a"), (20, "ab"), (30, "b"), (50, "c"), (70, "d")]
    );
}

#[test]
fn clear_e_igualdade_entre_graus_diferentes() {
    let mut t2 = BTree::with_min_degree(2);
    let mut t7 = BTree::with_min_degree(7);

    for k in [15, 3, 9, 27, 1, 12, 6, 21, 18, 24] {
        t2.insert(k, k + 1);
        t7.insert(k, k + 1);
    }

    assert_eq!(t2, t7);

    t2.clear();
    assert!(t2.is_empty());
    assert_eq!(t2.len(), 0);
    assert_eq!(t2.height(), 0);
    assert_ne!(t2, t7);
    assert_invariants(&t2);
}

#[test]
fn diferencial_aleatorio_contra_std_btreemap() {
    for &t in &[2, 3, 4, 8] {
        let mut rng = Rng::new(0xBEEF_CAFE_0000_0000 + t as u64);
        let mut tree: BTree<i32, i32> = BTree::with_min_degree(t);
        let mut reference: BTreeMap<i32, i32> = BTreeMap::new();

        for step in 0..2_500 {
            let key = rng.gen_range(250) as i32;
            let op = rng.gen_range(100);

            if op < 45 {
                let val = step * 3 - 7;
                assert_eq!(tree.insert(key, val), reference.insert(key, val));
            } else if op < 80 {
                assert_eq!(tree.remove(&key), reference.remove(&key));
            } else if op < 90 {
                assert_eq!(tree.search(&key), reference.get(&key));
                assert_eq!(tree.contains(&key), reference.contains_key(&key));
            } else {
                let new_val = step;
                let a = tree.search_mut(&key).map(|v| {
                    *v = new_val;
                    *v
                });
                let b = reference.get_mut(&key).map(|v| {
                    *v = new_val;
                    *v
                });
                assert_eq!(a, b);
            }

            assert_eq!(tree.len(), reference.len());
            assert_eq!(tree.is_empty(), reference.is_empty());
            assert_eq!(tree.min(), reference.first_key_value());
            assert_eq!(tree.max(), reference.last_key_value());

            if step % 10 == 0 {
                assert_invariants(&tree);
            }
        }

        assert_invariants(&tree);
        assert!(tree.iter().eq(reference.iter()));

        let keys: Vec<i32> = reference.keys().copied().collect();
        for k in keys {
            assert_eq!(tree.remove(&k), reference.remove(&k));
            assert_invariants(&tree);
        }
        assert!(tree.is_empty());
    }
}

#[test]
fn estresse_grande_volume_e_limite_de_altura() {
    let n: usize = 50_000;
    let t: usize = DEFAULT_MIN_DEGREE;
    let mut rng = Rng::new(0x1234_5678_9ABC_DEF0);
    let mut tree: BTree<usize, usize> = BTree::with_min_degree(t);

    let mut keys: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = rng.gen_range(i + 1);
        keys.swap(i, j);
    }

    for &k in &keys {
        assert_eq!(tree.insert(k, k.wrapping_mul(31)), None);
    }

    assert_eq!(tree.len(), n);
    assert_invariants(&tree);

    // Limite teórico com raiz no nível 1: h <= floor(log_t((n + 1) / 2)) + 1.
    let max_theoretical_height = ((n as f64 + 1.0) / 2.0).log(t as f64).floor() as usize + 1;
    assert!(
        tree.height() <= max_theoretical_height,
        "altura {} excedeu limite teórico {} para n={} e t={}",
        tree.height(),
        max_theoretical_height,
        n,
        t
    );

    for (expected_k, (&k, &v)) in tree.iter().enumerate() {
        assert_eq!(k, expected_k);
        assert_eq!(v, expected_k.wrapping_mul(31));
    }

    for &k in &keys[..n / 2] {
        assert_eq!(tree.remove(&k), Some(k.wrapping_mul(31)));
    }
    assert_eq!(tree.len(), n - n / 2);
    assert_invariants(&tree);

    for &k in &keys[..n / 2] {
        assert!(!tree.contains(&k));
    }
    for &k in &keys[n / 2..] {
        assert_eq!(tree.search(&k), Some(&k.wrapping_mul(31)));
    }

    for &k in &keys[n / 2..] {
        assert_eq!(tree.remove(&k), Some(k.wrapping_mul(31)));
    }
    assert!(tree.is_empty());
    assert_eq!(tree.height(), 0);
    assert_invariants(&tree);
}

#[test]
fn atualizacoes_em_massa_mantem_len_e_chaves_com_splits() {
    for &t in &[2, 3, DEFAULT_MIN_DEGREE] {
        let n = 400i32;
        let mut tree: BTree<i32, i32> = BTree::with_min_degree(t);
        let mut reference: BTreeMap<i32, i32> = BTreeMap::new();

        for k in 0..n {
            assert_eq!(tree.insert(k, k), reference.insert(k, k));
        }
        assert_eq!(tree.len(), n as usize);
        assert_invariants(&tree);

        // Várias rodadas de atualização de chaves existentes em ordens distintas
        // (forçando splits preventivos em nós cheios sem alterar a cardinalidade).
        let mut rng = Rng::new(0x5A5A_1234 + t as u64);
        for round in 1..=5 {
            for i in 0..n {
                let k = match round % 3 {
                    0 => i,
                    1 => n - 1 - i,
                    _ => rng.gen_range(n as usize) as i32,
                };
                let new_val = k * 100 + round;
                assert_eq!(tree.insert(k, new_val), reference.insert(k, new_val));
                assert_eq!(tree.len(), n as usize);
            }
            assert_invariants(&tree);
        }

        assert!(tree.iter().eq(reference.iter()));
    }
}

#[test]
fn consulta_range_todos_os_limites_e_diferencial() {
    let empty: BTree<i32, i32> = BTree::new();
    assert_eq!(empty.range(0..10).next(), None);
    assert_eq!(empty.range(..).next(), None);

    for &t in &[2, 3, DEFAULT_MIN_DEGREE] {
        let mut tree: BTree<i32, i32> = BTree::with_min_degree(t);
        let mut reference: BTreeMap<i32, i32> = BTreeMap::new();

        // Insere chaves pares de 0 a 198 para testar limites existentes e inexistentes.
        for k in (0..200).step_by(2) {
            tree.insert(k, k * 10);
            reference.insert(k, k * 10);
        }

        assert!(tree.range(..).eq(reference.range(..)));
        assert!(tree.range(20..80).eq(reference.range(20..80)));
        assert!(tree.range(20..=80).eq(reference.range(20..=80)));
        assert!(tree.range(21..81).eq(reference.range(21..81)));
        assert!(tree.range(21..=81).eq(reference.range(21..=81)));
        assert!(tree.range(..50).eq(reference.range(..50)));
        assert!(tree.range(..=50).eq(reference.range(..=50)));
        assert!(tree.range(150..).eq(reference.range(150..)));
        assert!(tree.range(300..400).eq(reference.range(300..400)));
        assert!(tree.range(-100..-10).eq(reference.range(-100..-10)));
        assert!(tree.range(40..40).eq(reference.range(40..40)));
        assert!(tree.range(40..=40).eq(reference.range(40..=40)));
        assert!(tree.range(41..=41).eq(reference.range(41..=41)));
        assert!(
            tree.range((Bound::Excluded(20), Bound::Included(80)))
                .eq(reference.range((Bound::Excluded(20), Bound::Included(80))))
        );
        assert!(
            tree.range((Bound::Excluded(20), Bound::Excluded(80)))
                .eq(reference.range((Bound::Excluded(20), Bound::Excluded(80))))
        );
        assert!(
            tree.range((Bound::Excluded(21), Bound::Excluded(79)))
                .eq(reference.range((Bound::Excluded(21), Bound::Excluded(79))))
        );

        let mut fused = tree.range(10..16);
        assert_eq!(fused.next(), Some((&10, &100)));
        assert_eq!(fused.next(), Some((&12, &120)));
        assert_eq!(fused.next(), Some((&14, &140)));
        assert_eq!(fused.next(), None);
        assert_eq!(fused.next(), None);
    }

    // Suporte a Borrow<Q>: consulta por `&str` em chaves `String`.
    let mut words: BTree<String, usize> = BTree::with_min_degree(2);
    for (idx, w) in ["alpha", "beta", "delta", "gamma", "omega"]
        .into_iter()
        .enumerate()
    {
        words.insert(w.to_string(), idx);
    }
    let slice: Vec<&str> = words
        .range::<str, _>((Bound::Included("beta"), Bound::Excluded("omega")))
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(slice, vec!["beta", "delta", "gamma"]);
}

#[test]
#[should_panic(expected = "limite inicial")]
fn range_invertido_causa_panic() {
    let tree: BTree<i32, i32> = BTree::new();
    let _ = tree.range((Bound::Included(10), Bound::Excluded(5)));
}

#[test]
#[should_panic(expected = "excluído")]
fn range_excluido_igual_causa_panic() {
    let tree: BTree<i32, i32> = BTree::new();
    let _ = tree.range((Bound::Excluded(5), Bound::Excluded(5)));
}

#[test]
fn double_ended_iter_e_into_iter() {
    let mut tree: BTree<i32, i32> = BTree::with_min_degree(2);
    assert_eq!(tree.iter().next_back(), None);
    assert_eq!(tree.clone().into_iter().next(), None);

    for k in 0..50 {
        tree.insert(k, k * 2);
    }

    let rev: Vec<(i32, i32)> = tree.iter().rev().map(|(&k, &v)| (k, v)).collect();
    let expected_rev: Vec<(i32, i32)> = (0..50).rev().map(|k| (k, k * 2)).collect();
    assert_eq!(rev, expected_rev);

    // Intercalação de next() e next_back().
    let mut it = tree.iter();
    let mut interleaved = Vec::new();
    while it.len() > 0 {
        if let Some((&k, _)) = it.next() {
            interleaved.push(k);
        }
        if let Some((&k, _)) = it.next_back() {
            interleaved.push(k);
        }
    }
    assert_eq!(interleaved.len(), 50);
    assert_eq!(interleaved[0], 0);
    assert_eq!(interleaved[1], 49);
    assert_eq!(interleaved[48], 24);
    assert_eq!(interleaved[49], 25);
    assert_eq!(it.next(), None);
    assert_eq!(it.next_back(), None);

    // IntoIter por valor consome a árvore em ordem crescente.
    let mut owned = tree.into_iter();
    assert_eq!(owned.len(), 50);
    let collected: Vec<(i32, i32)> = owned.by_ref().collect();
    assert_eq!(collected, (0..50).map(|k| (k, k * 2)).collect::<Vec<_>>());
    assert_eq!(owned.len(), 0);
    assert_eq!(owned.next(), None);
    assert_eq!(owned.next(), None);
}
