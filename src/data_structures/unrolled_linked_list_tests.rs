use super::{DEFAULT_NODE_CAPACITY, UnrolledLinkedList};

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

fn assert_invariants<T>(list: &UnrolledLinkedList<T>) {
    assert!(list.node_capacity >= 2);
    assert_eq!(list.node_count + list.free_slots.len(), list.nodes.len());

    if list.len == 0 {
        assert_eq!(list.head, None);
        assert_eq!(list.tail, None);
        assert_eq!(list.node_count, 0);
        return;
    }

    let min_load = list.node_capacity / 2;
    let mut visited_nodes = 0usize;
    let mut total_elements = 0usize;
    let mut prev_id = None;
    let mut current = list.head;

    while let Some(id) = current {
        let node = list.nodes[id].as_ref().expect("nó alcançável deve existir");
        assert_eq!(node.prev, prev_id);
        assert!(!node.elements.is_empty());
        assert!(node.elements.len() <= list.node_capacity);

        let is_interior = node.prev.is_some() && node.next.is_some();
        if is_interior {
            assert!(
                node.elements.len() >= min_load,
                "nó interno {id} com {} elementos abaixo do mínimo {min_load}",
                node.elements.len()
            );
        }

        visited_nodes += 1;
        total_elements += node.elements.len();
        assert!(visited_nodes <= list.node_count, "ciclo detectado na lista");

        prev_id = Some(id);
        current = node.next;
    }

    assert_eq!(prev_id, list.tail);
    assert_eq!(visited_nodes, list.node_count);
    assert_eq!(total_elements, list.len);
}

#[test]
fn lista_vazia_e_default() {
    let mut list: UnrolledLinkedList<i32> = UnrolledLinkedList::new();
    assert_eq!(list.node_capacity(), DEFAULT_NODE_CAPACITY);
    assert_eq!(list.node_count(), 0);
    assert_eq!(list.len(), 0);
    assert!(list.is_empty());
    assert_eq!(list.front(), None);
    assert_eq!(list.front_mut(), None);
    assert_eq!(list.back(), None);
    assert_eq!(list.back_mut(), None);
    assert_eq!(list.get(0), None);
    assert_eq!(list.get_mut(0), None);
    assert_eq!(list.pop_front(), None);
    assert_eq!(list.pop_back(), None);
    assert_eq!(list.remove(0), None);
    assert_eq!(list.iter().next(), None);
    assert_eq!(list.iter().len(), 0);
    assert_invariants(&list);

    let default_list: UnrolledLinkedList<i32> = UnrolledLinkedList::default();
    assert_eq!(default_list, list);
    assert_invariants(&default_list);
}

#[test]
#[should_panic(expected = "capacidade por nó")]
fn capacidade_zero_causa_panic() {
    let _list: UnrolledLinkedList<i32> = UnrolledLinkedList::with_node_capacity(0);
}

#[test]
#[should_panic(expected = "capacidade por nó")]
fn capacidade_um_causa_panic() {
    let _list: UnrolledLinkedList<i32> = UnrolledLinkedList::with_node_capacity(1);
}

#[test]
#[should_panic(expected = "fora dos limites")]
fn insert_fora_dos_limites_causa_panic() {
    let mut list = UnrolledLinkedList::with_node_capacity(4);
    list.push_back(1);
    list.insert(2, 99);
}

#[test]
fn push_pop_front_back_e_acesso_por_indice() {
    let mut list = UnrolledLinkedList::with_node_capacity(4);
    for i in 0..20 {
        list.push_back(i);
        assert_invariants(&list);
    }
    for i in 1..=10 {
        list.push_front(-i);
        assert_invariants(&list);
    }

    assert_eq!(list.len(), 30);
    assert_eq!(list.front(), Some(&-10));
    assert_eq!(list.back(), Some(&19));

    for (idx, expected) in (-10..20).enumerate() {
        assert_eq!(list.get(idx), Some(&expected));
    }
    assert_eq!(list.get(30), None);

    *list.front_mut().unwrap() = -100;
    *list.back_mut().unwrap() = 190;
    *list.get_mut(15).unwrap() = 500;
    assert_eq!(list.get(0), Some(&-100));
    assert_eq!(list.get(15), Some(&500));
    assert_eq!(list.get(29), Some(&190));

    assert_eq!(list.pop_front(), Some(-100));
    assert_eq!(list.pop_back(), Some(190));
    assert_eq!(list.len(), 28);
    assert_invariants(&list);
}

#[test]
fn insert_em_no_cheio_nos_dois_lados_do_split() {
    let mut list = UnrolledLinkedList::with_node_capacity(4);
    for v in [10, 20, 30, 40] {
        list.push_back(v);
    }
    // Offset <= mid (1 <= 2): insere na metade esquerda após o split.
    list.insert(1, 15);
    assert_eq!(
        list.iter().copied().collect::<Vec<_>>(),
        vec![10, 15, 20, 30, 40]
    );
    assert_invariants(&list);

    let mut list2 = UnrolledLinkedList::with_node_capacity(4);
    for v in [10, 20, 30, 40] {
        list2.push_back(v);
    }
    // Offset > mid (3 > 2): insere na metade direita após o split.
    list2.insert(3, 35);
    assert_eq!(
        list2.iter().copied().collect::<Vec<_>>(),
        vec![10, 20, 30, 35, 40]
    );
    assert_invariants(&list2);
}

#[test]
fn remocao_exercita_borrow_merge_e_reuso_de_slots() {
    let mut list = UnrolledLinkedList::with_node_capacity(4);
    for i in 0..24 {
        list.push_back(i);
    }
    let arena_peak = list.nodes.len();
    assert_invariants(&list);

    // Remoções no início, meio e fim forçam empréstimos e fusões em ambas as direções.
    for _ in 0..6 {
        assert!(list.pop_front().is_some());
        assert_invariants(&list);
    }
    for _ in 0..6 {
        assert!(list.pop_back().is_some());
        assert_invariants(&list);
    }
    while !list.is_empty() {
        let mid = list.len() / 2;
        assert!(list.remove(mid).is_some());
        assert_invariants(&list);
    }
    assert_eq!(list.node_count(), 0);
    assert_eq!(list.remove(0), None);

    // Reinserção deve reutilizar slots livres existentes antes de expandir a arena.
    for i in 0..16 {
        list.push_back(i);
        assert_invariants(&list);
    }
    assert!(list.nodes.len() <= arena_peak);
    assert_eq!(
        list.iter().copied().collect::<Vec<_>>(),
        (0..16).collect::<Vec<_>>()
    );
}

#[test]
fn suporta_tipos_sem_clone_copy_ou_default() {
    #[derive(PartialEq, Eq, Debug)]
    struct Item(i32);

    let mut list = UnrolledLinkedList::with_node_capacity(3);
    for i in 0..10 {
        list.push_back(Item(i));
    }
    list.insert(5, Item(99));
    assert_eq!(list.get(5), Some(&Item(99)));
    assert_eq!(list.remove(5), Some(Item(99)));
    assert_eq!(list.pop_front(), Some(Item(0)));
    assert_eq!(list.pop_back(), Some(Item(9)));
    assert_eq!(list.len(), 8);
    assert_invariants(&list);
}

#[test]
fn iterador_traits_clone_debug_clear_e_igualdade() {
    let mut a = UnrolledLinkedList::with_node_capacity(3);
    a.extend([10, 20, 30, 40, 50]);

    let b: UnrolledLinkedList<i32> = [10, 20, 30, 40, 50].into_iter().collect();
    assert_eq!(a, b);
    assert_eq!(format!("{a:?}"), "[10, 20, 30, 40, 50]");

    let cloned = a.clone();
    assert_eq!(cloned, a);

    let mut iter = a.iter();
    assert_eq!(iter.len(), 5);
    assert_eq!(iter.next(), Some(&10));
    assert_eq!(iter.len(), 4);
    assert_eq!(
        iter.by_ref().copied().collect::<Vec<_>>(),
        vec![20, 30, 40, 50]
    );
    assert_eq!(iter.len(), 0);
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);

    let mut collected = Vec::new();
    for &x in &a {
        collected.push(x);
    }
    assert_eq!(collected, vec![10, 20, 30, 40, 50]);

    a.clear();
    assert!(a.is_empty());
    assert_eq!(a.node_count(), 0);
    assert_ne!(a, b);
    assert_invariants(&a);
}

#[test]
fn ocupacao_otima_em_push_back_e_push_front() {
    for &cap in &[3, 5, DEFAULT_NODE_CAPACITY] {
        let n = 16_000usize;
        let expected_nodes = n.div_ceil(cap);

        let mut back_list = UnrolledLinkedList::with_node_capacity(cap);
        for i in 0..n {
            back_list.push_back(i);
        }
        assert_eq!(back_list.len(), n);
        assert_eq!(back_list.node_count(), expected_nodes);
        assert_invariants(&back_list);

        let mut front_list = UnrolledLinkedList::with_node_capacity(cap);
        for i in (0..n).rev() {
            front_list.push_front(i);
        }
        assert_eq!(front_list.len(), n);
        assert_eq!(front_list.node_count(), expected_nodes);
        assert_eq!(front_list, back_list);
        assert_invariants(&front_list);
    }
}

#[test]
fn double_ended_iter_e_into_iter() {
    let mut empty: UnrolledLinkedList<i32> = UnrolledLinkedList::with_node_capacity(3);
    assert_eq!(empty.iter().next_back(), None);
    assert_eq!(empty.clone().into_iter().next_back(), None);
    empty.push_back(42);
    assert_eq!(empty.iter().rev().copied().collect::<Vec<_>>(), vec![42]);
    assert_eq!(empty.into_iter().rev().collect::<Vec<_>>(), vec![42]);

    let mut list = UnrolledLinkedList::with_node_capacity(3);
    list.extend(0..10);

    // Travessia reversa completa.
    assert_eq!(
        list.iter().rev().copied().collect::<Vec<_>>(),
        (0..10).rev().collect::<Vec<_>>()
    );

    // Intercalação de next() e next_back() em Iter.
    let mut it = list.iter();
    let mut interleaved = Vec::new();
    while it.len() > 0 {
        if let Some(&f) = it.next() {
            interleaved.push(f);
        }
        if let Some(&b) = it.next_back() {
            interleaved.push(b);
        }
    }
    assert_eq!(interleaved, vec![0, 9, 1, 8, 2, 7, 3, 6, 4, 5]);
    assert_eq!(it.next(), None);
    assert_eq!(it.next_back(), None);

    // IntoIter por valor: reverso e intercalado.
    assert_eq!(
        list.clone().into_iter().rev().collect::<Vec<_>>(),
        (0..10).rev().collect::<Vec<_>>()
    );
    let mut owned = list.into_iter();
    let mut owned_interleaved = Vec::new();
    while owned.len() > 0 {
        if let Some(f) = owned.next() {
            owned_interleaved.push(f);
        }
        if let Some(b) = owned.next_back() {
            owned_interleaved.push(b);
        }
    }
    assert_eq!(owned_interleaved, vec![0, 9, 1, 8, 2, 7, 3, 6, 4, 5]);
    assert_eq!(owned.next(), None);
    assert_eq!(owned.next_back(), None);
}

#[test]
fn diferencial_aleatorio_contra_vec() {
    for &cap in &[2, 3, 4, 5, 7, 8] {
        let mut rng = Rng::new(0xCAFE_BABE_0000_0000 + cap as u64);
        let mut list = UnrolledLinkedList::with_node_capacity(cap);
        let mut reference: Vec<i32> = Vec::new();

        for step in 0..2_000 {
            let op = rng.gen_range(100);
            let val = step;

            if op < 20 {
                list.push_back(val);
                reference.push(val);
            } else if op < 35 {
                list.push_front(val);
                reference.insert(0, val);
            } else if op < 55 {
                let idx = rng.gen_range(reference.len() + 1);
                list.insert(idx, val);
                reference.insert(idx, val);
            } else if op < 68 {
                let expected = if reference.is_empty() {
                    None
                } else {
                    Some(reference.remove(0))
                };
                assert_eq!(list.pop_front(), expected);
            } else if op < 80 {
                assert_eq!(list.pop_back(), reference.pop());
            } else if op < 92 {
                if reference.is_empty() {
                    assert_eq!(list.remove(0), None);
                } else {
                    let idx = rng.gen_range(reference.len());
                    assert_eq!(list.remove(idx), Some(reference.remove(idx)));
                }
            } else if !reference.is_empty() {
                let idx = rng.gen_range(reference.len());
                assert_eq!(list.get(idx), reference.get(idx));
                *list.get_mut(idx).unwrap() = -val;
                reference[idx] = -val;
            }

            assert_eq!(list.len(), reference.len());
            assert_eq!(list.front(), reference.first());
            assert_eq!(list.back(), reference.last());

            if step % 10 == 0 {
                assert_invariants(&list);
            }
        }

        assert_invariants(&list);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), reference);
        assert_eq!(
            list.iter().rev().copied().collect::<Vec<_>>(),
            reference.iter().rev().copied().collect::<Vec<_>>()
        );
        assert_eq!(list.into_iter().collect::<Vec<_>>(), reference);
    }
}

#[test]
fn estresse_grande_volume_e_compactacao_de_nos() {
    let n = 50_000usize;
    let cap = DEFAULT_NODE_CAPACITY;
    let mut list = UnrolledLinkedList::with_node_capacity(cap);

    for i in 0..n {
        list.push_back(i);
    }
    assert_eq!(list.len(), n);
    assert_invariants(&list);
    assert_eq!(list.node_count(), n.div_ceil(cap));

    for (expected, &actual) in list.iter().enumerate() {
        assert_eq!(actual, expected);
    }

    for i in 0..n / 2 {
        assert_eq!(list.pop_front(), Some(i));
    }
    assert_eq!(list.len(), n - n / 2);
    assert_invariants(&list);

    for i in (n / 2..n).rev() {
        assert_eq!(list.pop_back(), Some(i));
    }
    assert!(list.is_empty());
    assert_eq!(list.node_count(), 0);
    assert_invariants(&list);
}
