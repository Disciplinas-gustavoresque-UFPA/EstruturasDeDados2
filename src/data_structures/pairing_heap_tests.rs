use super::PairingHeap;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn verifica_invariante<T: Ord>(heap: &PairingHeap<T>) {
    let Some(root) = heap.root.as_deref() else {
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
        return;
    };

    // Raiz nunca deve possuir irmãos.
    assert!(root.sibling.is_none());

    let mut contagem = 0usize;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        contagem += 1;
        let mut child = node.child.as_deref();
        while let Some(c) = child {
            assert!(node.elem <= c.elem, "invariante min-heap violada");
            stack.push(c);
            child = c.sibling.as_deref();
        }
    }
    assert_eq!(contagem, heap.len());
}

#[test]
fn heap_nova_e_default_estao_vazias() {
    let mut heap: PairingHeap<i32> = PairingHeap::new();
    assert!(heap.is_empty());
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.find_min(), None);
    assert_eq!(heap.peek_min(), None);
    assert_eq!(heap.delete_min(), None);
    assert_eq!(heap.pop_min(), None);
    verifica_invariante(&heap);

    let padrao: PairingHeap<i32> = PairingHeap::default();
    assert!(padrao.is_empty());
    assert_eq!(format!("{padrao:?}"), "[]");
    verifica_invariante(&padrao);
}

#[test]
fn insercao_e_remocao_em_ordem_crescente() {
    let mut heap = PairingHeap::new();
    for v in [40, 10, 30, 5, 25, 15, 5, 50, 0] {
        heap.insert(v);
        verifica_invariante(&heap);
    }

    assert_eq!(heap.len(), 9);
    assert_eq!(heap.find_min(), Some(&0));

    let mut saida = Vec::new();
    while let Some(min) = heap.delete_min() {
        saida.push(min);
        verifica_invariante(&heap);
    }
    assert_eq!(saida, vec![0, 5, 5, 10, 15, 25, 30, 40, 50]);
    assert!(heap.is_empty());
}

#[test]
fn merge_combina_heaps_incluindo_vazias_e_duplicatas() {
    let mut a: PairingHeap<i32> = [30, 10, 50, 10].into_iter().collect();
    let b: PairingHeap<i32> = [20, 5, 40, 10].into_iter().collect();

    a.merge(PairingHeap::new());
    assert_eq!(a.len(), 4);
    assert_eq!(a.find_min(), Some(&10));
    verifica_invariante(&a);

    let mut vazia = PairingHeap::new();
    vazia.merge(b);
    assert_eq!(vazia.len(), 4);
    assert_eq!(vazia.find_min(), Some(&5));
    verifica_invariante(&vazia);

    a.merge(vazia);
    assert_eq!(a.len(), 8);
    assert_eq!(a.find_min(), Some(&5));
    verifica_invariante(&a);

    assert_eq!(a.into_sorted_vec(), vec![5, 10, 10, 10, 20, 30, 40, 50]);
}

#[test]
fn delete_min_com_numero_par_e_impar_de_filhos() {
    // 0 como raiz seguido de 1..=7 garante exatamente 7 filhos (ímpar) antes do primeiro delete_min.
    let mut impar = PairingHeap::new();
    for v in 0..=7 {
        impar.push(v);
    }
    assert_eq!(impar.pop_min(), Some(0));
    verifica_invariante(&impar);
    assert_eq!(impar.into_sorted_vec(), vec![1, 2, 3, 4, 5, 6, 7]);

    // 0 seguido de 1..=6 garante 6 filhos (par).
    let mut par = PairingHeap::new();
    for v in 0..=6 {
        par.push(v);
    }
    assert_eq!(par.pop_min(), Some(0));
    verifica_invariante(&par);
    assert_eq!(par.into_sorted_vec(), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn clear_clone_extend_e_into_iter() {
    let mut heap: PairingHeap<i32> = [9, 3, 7].into_iter().collect();
    heap.extend([1, 5]);
    assert_eq!(heap.len(), 5);

    let copia = heap.clone();
    verifica_invariante(&copia);
    assert_eq!(copia.find_min(), Some(&1));

    let mut iter = copia.into_iter();
    assert_eq!(iter.len(), 5);
    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.len(), 4);
    let restante: Vec<i32> = iter.collect();
    assert_eq!(restante, vec![3, 5, 7, 9]);

    heap.clear();
    assert!(heap.is_empty());
    assert_eq!(heap.find_min(), None);
    verifica_invariante(&heap);
}

#[test]
fn suporta_tipos_nao_clone_e_nao_copy() {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Tarefa {
        prioridade: u32,
        nome: String,
    }

    let mut heap = PairingHeap::new();
    heap.insert(Tarefa {
        prioridade: 3,
        nome: String::from("baixa"),
    });
    heap.insert(Tarefa {
        prioridade: 1,
        nome: String::from("alta"),
    });
    heap.insert(Tarefa {
        prioridade: 2,
        nome: String::from("media"),
    });

    assert_eq!(heap.find_min().map(|t| t.prioridade), Some(1));
    let ordem: Vec<u32> = heap.into_iter().map(|t| t.prioridade).collect();
    assert_eq!(ordem, vec![1, 2, 3]);
}

#[test]
fn drop_e_delete_min_iterativos_nao_estouram_pilha_em_cadeia_profunda() {
    // Inserção crescente cria uma lista encadeada de 100k irmãos sob a raiz 0.
    let n = 100_000usize;
    let mut heap = PairingHeap::new();
    for i in 0..n {
        heap.insert(i);
    }
    assert_eq!(heap.len(), n);
    assert_eq!(heap.delete_min(), Some(0));
    assert_eq!(heap.find_min(), Some(&1));
    assert_eq!(heap.len(), n - 1);
    drop(heap);
}

#[test]
fn diferencial_aleatorio_contra_binary_heap_com_merges() {
    let mut rng = StdRng::seed_from_u64(0x2026_9A12);
    let mut heap = PairingHeap::new();
    let mut oraculo: BinaryHeap<Reverse<i32>> = BinaryHeap::new();

    for passo in 0..10_000usize {
        let acao = rng.gen_range(0..100);
        if acao < 55 {
            let val = rng.gen_range(-2_000..=2_000);
            heap.insert(val);
            oraculo.push(Reverse(val));
        } else if acao < 90 {
            let obtido = heap.delete_min();
            let esperado = oraculo.pop().map(|Reverse(v)| v);
            assert_eq!(obtido, esperado);
        } else {
            let mut extra = PairingHeap::new();
            let qtd = rng.gen_range(0..12);
            for _ in 0..qtd {
                let val = rng.gen_range(-2_000..=2_000);
                extra.insert(val);
                oraculo.push(Reverse(val));
            }
            heap.merge(extra);
        }

        assert_eq!(heap.len(), oraculo.len());
        assert_eq!(heap.find_min(), oraculo.peek().map(|Reverse(v)| v));
        if passo % 250 == 0 {
            verifica_invariante(&heap);
        }
    }

    verifica_invariante(&heap);
    while let Some(Reverse(esperado)) = oraculo.pop() {
        assert_eq!(heap.delete_min(), Some(esperado));
    }
    assert!(heap.is_empty());
}
