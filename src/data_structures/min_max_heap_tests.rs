use super::MinMaxHeap;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cell::Cell;
use std::cmp::{Ordering, Reverse};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::rc::Rc;

/// Confere a invariante min-max de todo nó contra seus ancestrais.
fn verifica_invariante<T: Ord + Debug>(heap: &MinMaxHeap<T>) {
    let data = &heap.data;
    for idx in 1..data.len() {
        let mut anc = MinMaxHeap::<T>::parent(idx);
        loop {
            if MinMaxHeap::<T>::is_min_level(anc) {
                assert!(
                    data[anc] <= data[idx],
                    "violação em nível min: data[{anc}]={:?} > data[{idx}]={:?}",
                    data[anc],
                    data[idx]
                );
            } else {
                assert!(
                    data[anc] >= data[idx],
                    "violação em nível max: data[{anc}]={:?} < data[{idx}]={:?}",
                    data[anc],
                    data[idx]
                );
            }
            if anc == 0 {
                break;
            }
            anc = MinMaxHeap::<T>::parent(anc);
        }
    }

    if let (Some(min), Some(max)) = (heap.peek_min(), heap.peek_max()) {
        assert!(min <= max, "peek_min ({min:?}) > peek_max ({max:?})");
    }
}

/// Wrapper que contabiliza comparações em `Ord::cmp`.
#[derive(Clone, Debug)]
struct Contado {
    valor: i32,
    contador: Rc<Cell<usize>>,
}

impl Contado {
    fn new(valor: i32, contador: &Rc<Cell<usize>>) -> Self {
        Self {
            valor,
            contador: Rc::clone(contador),
        }
    }
}

impl PartialEq for Contado {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Contado {}

impl PartialOrd for Contado {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Contado {
    fn cmp(&self, other: &Self) -> Ordering {
        self.contador.set(self.contador.get() + 1);
        self.valor.cmp(&other.valor)
    }
}

#[test]
fn heap_nova_esta_vazia() {
    let heap: MinMaxHeap<i32> = MinMaxHeap::new();
    assert!(heap.is_empty());
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.capacity(), 0);

    let padrao: MinMaxHeap<i32> = MinMaxHeap::default();
    assert!(padrao.is_empty());
    assert_eq!(padrao.len(), 0);
}

#[test]
fn peek_em_heap_vazia_retorna_none() {
    let heap: MinMaxHeap<i32> = MinMaxHeap::new();
    assert_eq!(heap.peek_min(), None);
    assert_eq!(heap.peek_max(), None);
}

#[test]
fn pop_em_heap_vazia_retorna_none() {
    let mut heap: MinMaxHeap<i32> = MinMaxHeap::new();
    assert_eq!(heap.pop_min(), None);
    assert_eq!(heap.pop_max(), None);
    assert!(heap.is_empty());
}

#[test]
fn with_capacity_nao_insere_elementos() {
    let heap: MinMaxHeap<i32> = MinMaxHeap::with_capacity(64);
    assert!(heap.is_empty());
    assert_eq!(heap.len(), 0);
    assert!(heap.capacity() >= 64);
}

#[test]
fn clear_esvazia_e_preserva_capacidade() {
    let mut heap = MinMaxHeap::from(vec![10, 20, 5, 30, 1]);
    let cap = heap.capacity();
    heap.clear();
    assert!(heap.is_empty());
    assert_eq!(heap.len(), 0);
    assert_eq!(heap.peek_min(), None);
    assert_eq!(heap.peek_max(), None);
    assert_eq!(heap.capacity(), cap);
}

#[test]
fn um_elemento_e_min_e_max() {
    let mut heap = MinMaxHeap::new();
    heap.push(42);
    verifica_invariante(&heap);
    assert_eq!(heap.len(), 1);
    assert_eq!(heap.peek_min(), Some(&42));
    assert_eq!(heap.peek_max(), Some(&42));
    assert_eq!(heap.pop_max(), Some(42));
    assert!(heap.is_empty());

    heap.push(99);
    assert_eq!(heap.pop_min(), Some(99));
    assert!(heap.is_empty());
}

#[test]
fn dois_elementos() {
    for entrada in [[1, 2], [2, 1]] {
        let mut heap = MinMaxHeap::new();
        for x in entrada {
            heap.push(x);
            verifica_invariante(&heap);
        }
        assert_eq!(heap.peek_min(), Some(&1));
        assert_eq!(heap.peek_max(), Some(&2));
        assert_eq!(heap.pop_max(), Some(2));
        verifica_invariante(&heap);
        assert_eq!(heap.pop_min(), Some(1));
        assert!(heap.is_empty());
    }
}

#[test]
fn tres_elementos_todas_as_permutacoes() {
    let permutacoes = [
        [1, 2, 3],
        [1, 3, 2],
        [2, 1, 3],
        [2, 3, 1],
        [3, 1, 2],
        [3, 2, 1],
    ];
    for perm in permutacoes {
        let mut heap = MinMaxHeap::new();
        for x in perm {
            heap.push(x);
            verifica_invariante(&heap);
        }
        assert_eq!(heap.peek_min(), Some(&1));
        assert_eq!(heap.peek_max(), Some(&3));
        assert_eq!(heap.pop_max(), Some(3));
        verifica_invariante(&heap);
        assert_eq!(heap.pop_min(), Some(1));
        verifica_invariante(&heap);
        assert_eq!(heap.pop_max(), Some(2));
        assert!(heap.is_empty());
    }
}

#[test]
fn tamanhos_pequenos_ate_32_preservam_invariante() {
    let mut rng = StdRng::seed_from_u64(0x5EED_0032);
    for tamanho in 1..=32 {
        let valores: Vec<i32> = (0..tamanho).map(|_| rng.gen_range(-50..=50)).collect();
        let mut esperado = valores.clone();
        esperado.sort_unstable();

        let mut heap = MinMaxHeap::new();
        for &v in &valores {
            heap.push(v);
            verifica_invariante(&heap);
        }
        assert_eq!(heap.peek_min(), esperado.first());
        assert_eq!(heap.peek_max(), esperado.last());
        assert_eq!(heap.into_sorted_vec(), esperado);

        let heap_floyd = MinMaxHeap::from(valores);
        verifica_invariante(&heap_floyd);
        assert_eq!(heap_floyd.into_sorted_vec(), esperado);
    }
}

#[test]
fn insercao_crescente() {
    let mut heap = MinMaxHeap::new();
    for i in 0..256 {
        heap.push(i);
        verifica_invariante(&heap);
        assert_eq!(heap.peek_min(), Some(&0));
        assert_eq!(heap.peek_max(), Some(&i));
    }
    for i in (0..256).rev() {
        assert_eq!(heap.pop_max(), Some(i));
        verifica_invariante(&heap);
    }
}

#[test]
fn insercao_decrescente() {
    let mut heap = MinMaxHeap::new();
    for i in (0..256).rev() {
        heap.push(i);
        verifica_invariante(&heap);
        assert_eq!(heap.peek_min(), Some(&i));
        assert_eq!(heap.peek_max(), Some(&255));
    }
    for i in 0..256 {
        assert_eq!(heap.pop_min(), Some(i));
        verifica_invariante(&heap);
    }
}

#[test]
fn todos_elementos_iguais() {
    let mut heap = MinMaxHeap::new();
    for _ in 0..50 {
        heap.push(7);
        verifica_invariante(&heap);
    }
    assert_eq!(heap.len(), 50);
    assert_eq!(heap.peek_min(), Some(&7));
    assert_eq!(heap.peek_max(), Some(&7));

    for i in 0..50 {
        let removido = if i % 2 == 0 {
            heap.pop_min()
        } else {
            heap.pop_max()
        };
        assert_eq!(removido, Some(7));
        verifica_invariante(&heap);
    }
    assert!(heap.is_empty());
}

#[test]
fn duplicatas_sao_preservadas() {
    let entrada = vec![5, 1, 5, 3, 1, 9, 9, 3, 5, 1];
    let mut esperado = entrada.clone();
    esperado.sort_unstable();

    let heap = MinMaxHeap::from(entrada);
    verifica_invariante(&heap);
    assert_eq!(heap.len(), esperado.len());
    assert_eq!(heap.into_sorted_vec(), esperado);
}

#[test]
fn pop_min_e_pop_max_com_valores_repetidos() {
    let mut heap = MinMaxHeap::new();
    for &x in &[10, 10, 20, 20, 30, 30, 5, 5] {
        heap.push(x);
        verifica_invariante(&heap);
    }

    assert_eq!(heap.pop_min(), Some(5));
    assert_eq!(heap.pop_min(), Some(5));
    assert_eq!(heap.pop_max(), Some(30));
    assert_eq!(heap.pop_max(), Some(30));
    assert_eq!(heap.pop_min(), Some(10));
    assert_eq!(heap.pop_max(), Some(20));
    assert_eq!(heap.pop_min(), Some(10));
    assert_eq!(heap.pop_max(), Some(20));
    assert!(heap.is_empty());
}

#[test]
fn pop_min_esvazia_em_ordem_crescente() {
    let mut heap = MinMaxHeap::from(vec![42, -7, 13, 0, 99, -100, 5, 13, 8]);
    verifica_invariante(&heap);

    let mut saida = Vec::new();
    while let Some(v) = heap.pop_min() {
        saida.push(v);
        verifica_invariante(&heap);
    }
    assert_eq!(saida, vec![-100, -7, 0, 5, 8, 13, 13, 42, 99]);
}

#[test]
fn pop_max_esvazia_em_ordem_decrescente() {
    let mut heap = MinMaxHeap::from(vec![42, -7, 13, 0, 99, -100, 5, 13, 8]);
    verifica_invariante(&heap);

    let mut saida = Vec::new();
    while let Some(v) = heap.pop_max() {
        saida.push(v);
        verifica_invariante(&heap);
    }
    assert_eq!(saida, vec![99, 42, 13, 13, 8, 5, 0, -7, -100]);
}

#[test]
fn pop_alternado_min_max() {
    let mut heap: MinMaxHeap<i32> = (1..=20).collect();
    verifica_invariante(&heap);

    let mut lo = 1;
    let mut hi = 20;
    while lo < hi {
        assert_eq!(heap.pop_min(), Some(lo));
        verifica_invariante(&heap);
        lo += 1;

        assert_eq!(heap.pop_max(), Some(hi));
        verifica_invariante(&heap);
        hi -= 1;
    }
    assert!(heap.is_empty());
}

#[test]
fn into_vec_e_iter_preservam_elementos() {
    let original = vec![30, 10, 50, 20, 40];
    let heap = MinMaxHeap::from(original);

    let mut via_iter: Vec<i32> = heap.iter().copied().collect();
    via_iter.sort_unstable();
    assert_eq!(via_iter, vec![10, 20, 30, 40, 50]);

    let mut via_vec = heap.into_vec();
    via_vec.sort_unstable();
    assert_eq!(via_vec, vec![10, 20, 30, 40, 50]);
}

#[test]
fn from_vec_vazio_e_unitario() {
    let vazia = MinMaxHeap::<i32>::from(Vec::new());
    assert!(vazia.is_empty());
    assert_eq!(vazia.peek_min(), None);
    assert_eq!(vazia.peek_max(), None);

    let unitaria = MinMaxHeap::from(vec![123]);
    verifica_invariante(&unitaria);
    assert_eq!(unitaria.peek_min(), Some(&123));
    assert_eq!(unitaria.peek_max(), Some(&123));
}

#[test]
fn from_vec_respeita_invariante_em_padroes_adversos() {
    let n = 500;
    let crescente: Vec<i32> = (0..n).collect();
    let decrescente: Vec<i32> = (0..n).rev().collect();
    let serra: Vec<i32> = (0..n).map(|i| if i % 2 == 0 { i } else { n - i }).collect();

    for entrada in [crescente, decrescente, serra] {
        let mut esperado = entrada.clone();
        esperado.sort_unstable();

        let heap = MinMaxHeap::from(entrada);
        verifica_invariante(&heap);
        assert_eq!(heap.into_sorted_vec(), esperado);
    }
}

#[test]
fn from_iter_e_extend_em_vazia_e_nao_vazia() {
    let mut heap: MinMaxHeap<i32> = [50, 10, 30].into_iter().collect();
    verifica_invariante(&heap);
    heap.extend([5, 60, 20, 40]);
    verifica_invariante(&heap);
    assert_eq!(heap.into_sorted_vec(), vec![5, 10, 20, 30, 40, 50, 60]);

    let mut inicialmente_vazia = MinMaxHeap::new();
    inicialmente_vazia.extend([8, 2, 9, 1, 5]);
    verifica_invariante(&inicialmente_vazia);
    assert_eq!(inicialmente_vazia.into_sorted_vec(), vec![1, 2, 5, 8, 9]);
}

#[test]
fn construcao_floyd_limite_de_comparacoes() {
    let mut rng = StdRng::seed_from_u64(0xF107_D001);
    for &n in &[1_000usize, 10_000, 50_000] {
        let contador = Rc::new(Cell::new(0));
        let dados: Vec<Contado> = (0..n)
            .map(|_| Contado::new(rng.gen_range(-100_000..=100_000), &contador))
            .collect();

        let heap = MinMaxHeap::from(dados);
        let comparacoes = contador.get();
        assert!(
            comparacoes <= 4 * n,
            "construção de {n} elementos usou {comparacoes} comparações (> 4n)"
        );
        assert_eq!(heap.len(), n);
    }
}

#[test]
fn push_e_pop_limite_de_comparacoes() {
    let n = 16_384usize;
    let altura = n.ilog2() as usize;
    let contador = Rc::new(Cell::new(0));

    let mut heap: MinMaxHeap<Contado> = (0..n as i32)
        .map(|i| Contado::new(i * 2, &contador))
        .collect();

    contador.set(0);
    heap.push(Contado::new(-1, &contador));
    let cmp_push_min = contador.get();
    assert!(
        cmp_push_min <= altura + 2,
        "push de novo mínimo usou {cmp_push_min} comparações (esperado <= {})",
        altura + 2
    );

    contador.set(0);
    heap.push(Contado::new(i32::MAX, &contador));
    let cmp_push_max = contador.get();
    assert!(
        cmp_push_max <= altura + 2,
        "push de novo máximo usou {cmp_push_max} comparações (esperado <= {})",
        altura + 2
    );

    let limite_pop = 4 * altura + 6;

    contador.set(0);
    assert_eq!(heap.pop_min().map(|c| c.valor), Some(-1));
    let cmp_pop_min = contador.get();
    assert!(
        cmp_pop_min <= limite_pop,
        "pop_min usou {cmp_pop_min} comparações (esperado <= {limite_pop})"
    );

    contador.set(0);
    assert_eq!(heap.pop_max().map(|c| c.valor), Some(i32::MAX));
    let cmp_pop_max = contador.get();
    assert!(
        cmp_pop_max <= limite_pop,
        "pop_max usou {cmp_pop_max} comparações (esperado <= {limite_pop})"
    );
}

#[test]
fn funciona_com_string() {
    let mut heap = MinMaxHeap::new();
    for s in ["delta", "alfa", "omega", "beta", "gama"] {
        heap.push(s.to_string());
        verifica_invariante(&heap);
    }
    assert_eq!(heap.peek_min().map(String::as_str), Some("alfa"));
    assert_eq!(heap.peek_max().map(String::as_str), Some("omega"));
    assert_eq!(heap.pop_min().as_deref(), Some("alfa"));
    assert_eq!(heap.pop_max().as_deref(), Some("omega"));
    verifica_invariante(&heap);
}

#[test]
fn funciona_com_struct_ord_nao_copy() {
    #[derive(Debug, Eq, PartialEq)]
    struct Tarefa {
        prioridade: u32,
        nome: String,
    }

    impl Ord for Tarefa {
        fn cmp(&self, other: &Self) -> Ordering {
            self.prioridade
                .cmp(&other.prioridade)
                .then_with(|| self.nome.cmp(&other.nome))
        }
    }

    impl PartialOrd for Tarefa {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    let mut heap = MinMaxHeap::new();
    heap.push(Tarefa {
        prioridade: 5,
        nome: "media".into(),
    });
    heap.push(Tarefa {
        prioridade: 1,
        nome: "urgente".into(),
    });
    heap.push(Tarefa {
        prioridade: 10,
        nome: "baixa".into(),
    });
    verifica_invariante(&heap);

    assert_eq!(heap.pop_min().map(|t| t.nome), Some("urgente".into()));
    assert_eq!(heap.pop_max().map(|t| t.nome), Some("baixa".into()));
    assert_eq!(heap.pop_min().map(|t| t.nome), Some("media".into()));
    assert!(heap.is_empty());
}

#[test]
fn funciona_com_reverse_e_clone_independente() {
    let mut heap = MinMaxHeap::from(vec![Reverse(10), Reverse(1), Reverse(5)]);
    let mut copia = heap.clone();

    assert_eq!(heap.pop_min(), Some(Reverse(10)));
    assert_eq!(heap.pop_max(), Some(Reverse(1)));

    assert_eq!(copia.len(), 3);
    assert_eq!(copia.pop_max(), Some(Reverse(1)));
    assert_eq!(copia.pop_min(), Some(Reverse(10)));
    assert_eq!(copia.pop_min(), Some(Reverse(5)));
}

#[test]
fn estresse_aleatorio_contra_btreemap() {
    let mut rng = StdRng::seed_from_u64(0xDEAD_BEEF_2026);
    let mut heap = MinMaxHeap::new();
    let mut oraculo: BTreeMap<i32, usize> = BTreeMap::new();
    let mut total_oraculo = 0usize;

    for passo in 0..100_000 {
        let op = rng.gen_range(0..100);
        match op {
            0..52 => {
                let valor = rng.gen_range(-2_000..=2_000);
                heap.push(valor);
                *oraculo.entry(valor).or_insert(0) += 1;
                total_oraculo += 1;
            }
            52..76 => {
                let esperado = oraculo.first_entry().map(|mut entry| {
                    let k = *entry.key();
                    if *entry.get() == 1 {
                        entry.remove();
                    } else {
                        *entry.get_mut() -= 1;
                    }
                    total_oraculo -= 1;
                    k
                });
                assert_eq!(
                    heap.pop_min(),
                    esperado,
                    "divergência em pop_min no passo {passo}"
                );
            }
            _ => {
                let esperado = oraculo.last_entry().map(|mut entry| {
                    let k = *entry.key();
                    if *entry.get() == 1 {
                        entry.remove();
                    } else {
                        *entry.get_mut() -= 1;
                    }
                    total_oraculo -= 1;
                    k
                });
                assert_eq!(
                    heap.pop_max(),
                    esperado,
                    "divergência em pop_max no passo {passo}"
                );
            }
        }

        assert_eq!(heap.len(), total_oraculo);
        assert_eq!(heap.peek_min(), oraculo.keys().next());
        assert_eq!(heap.peek_max(), oraculo.keys().next_back());

        if passo % 2_500 == 0 {
            verifica_invariante(&heap);
        }
    }

    verifica_invariante(&heap);

    let mut tirar_min = true;
    while !heap.is_empty() {
        if tirar_min {
            let esperado = oraculo.first_entry().map(|mut e| {
                let k = *e.key();
                if *e.get() == 1 {
                    e.remove();
                } else {
                    *e.get_mut() -= 1;
                }
                k
            });
            assert_eq!(heap.pop_min(), esperado);
        } else {
            let esperado = oraculo.last_entry().map(|mut e| {
                let k = *e.key();
                if *e.get() == 1 {
                    e.remove();
                } else {
                    *e.get_mut() -= 1;
                }
                k
            });
            assert_eq!(heap.pop_max(), esperado);
        }
        tirar_min = !tirar_min;
    }
    assert!(oraculo.is_empty());
}
