use super::{MonotonicOrder, MonotonicQueue};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cell::Cell;
use std::cmp::{Ordering, Reverse};
use std::collections::VecDeque;
use std::fmt::Debug;
use std::rc::Rc;

/// Confere ordem estrita do deque interno e consistência do tamanho lógico.
fn verifica_invariante<T: Ord + Debug>(queue: &MonotonicQueue<T>) {
    let soma_logica: usize = queue.deque.iter().map(|e| e.discarded + 1).sum();
    assert_eq!(soma_logica, queue.len());

    for i in 1..queue.deque.len() {
        let anterior = &queue.deque[i - 1].value;
        let atual = &queue.deque[i].value;
        match queue.order() {
            MonotonicOrder::Min => assert!(
                anterior < atual,
                "esperado crescente no deque: {anterior:?} < {atual:?}"
            ),
            MonotonicOrder::Max => assert!(
                anterior > atual,
                "esperado decrescente no deque: {anterior:?} > {atual:?}"
            ),
        }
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
fn fila_nova_esta_vazia() {
    let min_q: MonotonicQueue<i32> = MonotonicQueue::new_min();
    assert!(min_q.is_empty());
    assert_eq!(min_q.len(), 0);
    assert_eq!(min_q.order(), MonotonicOrder::Min);

    let max_q: MonotonicQueue<i32> = MonotonicQueue::new_max();
    assert!(max_q.is_empty());
    assert_eq!(max_q.len(), 0);
    assert_eq!(max_q.order(), MonotonicOrder::Max);
}

#[test]
fn peek_e_pop_em_fila_vazia() {
    let mut queue: MonotonicQueue<i32> = MonotonicQueue::new(MonotonicOrder::Min);
    assert_eq!(queue.peek(), None);
    assert_eq!(queue.extremum(), None);
    assert!(!queue.pop());
    assert!(queue.is_empty());
}

#[test]
fn with_capacity_e_clear() {
    let mut queue = MonotonicQueue::with_capacity(MonotonicOrder::Max, 32);
    assert!(queue.is_empty());
    for v in [10, 40, 20, 30] {
        queue.push(v);
    }
    assert_eq!(queue.len(), 4);
    assert_eq!(queue.peek(), Some(&40));

    queue.clear();
    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.peek(), None);
    assert!(!queue.pop());
    verifica_invariante(&queue);
}

#[test]
fn um_elemento_min_e_max() {
    for order in [MonotonicOrder::Min, MonotonicOrder::Max] {
        let mut queue = MonotonicQueue::new(order);
        queue.push(42);
        verifica_invariante(&queue);
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.peek(), Some(&42));
        assert_eq!(queue.extremum(), Some(&42));
        assert!(queue.pop());
        assert!(queue.is_empty());
        assert_eq!(queue.peek(), None);
        assert!(!queue.pop());
    }
}

#[test]
fn insercao_crescente_min_e_max() {
    let mut min_q = MonotonicQueue::new_min();
    let mut max_q = MonotonicQueue::new_max();

    for i in 0..100 {
        min_q.push(i);
        max_q.push(i);
        verifica_invariante(&min_q);
        verifica_invariante(&max_q);
        assert_eq!(min_q.peek(), Some(&0));
        assert_eq!(max_q.peek(), Some(&i));
        assert_eq!(max_q.deque.len(), 1);
    }

    for esperado_min in 1..100 {
        assert!(min_q.pop());
        assert!(max_q.pop());
        verifica_invariante(&min_q);
        verifica_invariante(&max_q);
        assert_eq!(min_q.peek(), Some(&esperado_min));
        assert_eq!(max_q.peek(), Some(&99));
    }

    assert!(min_q.pop());
    assert!(max_q.pop());
    assert!(min_q.is_empty());
    assert!(max_q.is_empty());
}

#[test]
fn insercao_decrescente_min_e_max() {
    let mut min_q = MonotonicQueue::new_min();
    let mut max_q = MonotonicQueue::new_max();

    for i in (0..100).rev() {
        min_q.push(i);
        max_q.push(i);
        verifica_invariante(&min_q);
        verifica_invariante(&max_q);
        assert_eq!(min_q.peek(), Some(&i));
        assert_eq!(max_q.peek(), Some(&99));
        assert_eq!(min_q.deque.len(), 1);
    }

    for esperado_max in (0..99).rev() {
        assert!(min_q.pop());
        assert!(max_q.pop());
        verifica_invariante(&min_q);
        verifica_invariante(&max_q);
        assert_eq!(min_q.peek(), Some(&0));
        assert_eq!(max_q.peek(), Some(&esperado_max));
    }

    assert!(min_q.pop());
    assert!(max_q.pop());
    assert!(min_q.is_empty());
    assert!(max_q.is_empty());
}

#[test]
fn todos_elementos_iguais_colapsam_deque() {
    for order in [MonotonicOrder::Min, MonotonicOrder::Max] {
        let mut queue = MonotonicQueue::new(order);
        for n in 1..=50 {
            queue.push(7);
            verifica_invariante(&queue);
            assert_eq!(queue.len(), n);
            assert_eq!(queue.deque.len(), 1);
            assert_eq!(queue.peek(), Some(&7));
        }

        for restante in (1..50).rev() {
            assert!(queue.pop());
            verifica_invariante(&queue);
            assert_eq!(queue.len(), restante);
            assert_eq!(queue.peek(), Some(&7));
        }

        assert!(queue.pop());
        assert!(queue.is_empty());
        assert_eq!(queue.peek(), None);
    }
}

#[test]
fn duplicatas_preservam_extremo_ate_ultima_ocorrencia_sair() {
    let mut min_q = MonotonicQueue::new_min();
    for v in [5, 2, 8, 2, 9] {
        min_q.push(v);
        verifica_invariante(&min_q);
    }

    assert_eq!(min_q.peek(), Some(&2));
    assert!(min_q.pop()); // sai 5
    assert_eq!(min_q.peek(), Some(&2));
    assert!(min_q.pop()); // sai primeiro 2
    assert_eq!(min_q.peek(), Some(&2));
    assert!(min_q.pop()); // sai 8
    assert_eq!(min_q.peek(), Some(&2));
    assert!(min_q.pop()); // sai segundo 2
    assert_eq!(min_q.peek(), Some(&9));
    assert!(min_q.pop()); // sai 9
    assert!(min_q.is_empty());
}

#[test]
fn janela_deslizante_min_e_max() {
    let dados = [1, 3, -1, -3, 5, 3, 6, 7, 2, -4, 0, 8];

    for janela in [1, 2, 3, 4, dados.len()] {
        let mut min_q = MonotonicQueue::new_min();
        let mut max_q = MonotonicQueue::new_max();
        let mut mins = Vec::new();
        let mut maxs = Vec::new();

        for (i, &v) in dados.iter().enumerate() {
            min_q.push(v);
            max_q.push(v);
            if i >= janela {
                assert!(min_q.pop());
                assert!(max_q.pop());
            }
            verifica_invariante(&min_q);
            verifica_invariante(&max_q);

            if i + 1 >= janela {
                mins.push(*min_q.peek().unwrap());
                maxs.push(*max_q.peek().unwrap());
            }
        }

        let esperado_mins: Vec<i32> = dados
            .windows(janela)
            .map(|w| *w.iter().min().unwrap())
            .collect();
        let esperado_maxs: Vec<i32> = dados
            .windows(janela)
            .map(|w| *w.iter().max().unwrap())
            .collect();

        assert_eq!(mins, esperado_mins);
        assert_eq!(maxs, esperado_maxs);
    }
}

#[test]
fn extend_e_clone_independente() {
    let mut queue = MonotonicQueue::new_max();
    queue.extend([4, 9, 2, 7]);
    verifica_invariante(&queue);

    let mut copia = queue.clone();
    assert!(queue.pop());
    assert!(queue.pop());
    assert_eq!(queue.peek(), Some(&7));
    assert_eq!(queue.len(), 2);

    assert_eq!(copia.peek(), Some(&9));
    assert_eq!(copia.len(), 4);
    assert!(copia.pop());
    assert_eq!(copia.peek(), Some(&9));
}

#[test]
fn funciona_com_string_struct_nao_copy_e_reverse() {
    let mut strings = MonotonicQueue::new_min();
    for s in ["delta", "beta", "omega", "alfa"] {
        strings.push(s.to_string());
    }
    assert_eq!(strings.peek().map(String::as_str), Some("alfa"));
    assert!(strings.pop());
    assert_eq!(strings.peek().map(String::as_str), Some("alfa"));

    #[derive(Debug, Eq, PartialEq)]
    struct Medida {
        valor: i32,
        rotulo: String,
    }

    impl Ord for Medida {
        fn cmp(&self, other: &Self) -> Ordering {
            self.valor
                .cmp(&other.valor)
                .then_with(|| self.rotulo.cmp(&other.rotulo))
        }
    }

    impl PartialOrd for Medida {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    let mut medidas = MonotonicQueue::new_max();
    medidas.push(Medida {
        valor: 10,
        rotulo: "a".into(),
    });
    medidas.push(Medida {
        valor: 25,
        rotulo: "b".into(),
    });
    medidas.push(Medida {
        valor: 15,
        rotulo: "c".into(),
    });
    assert_eq!(medidas.peek().map(|m| m.valor), Some(25));
    assert!(medidas.pop());
    assert_eq!(medidas.peek().map(|m| m.valor), Some(25));
    assert!(medidas.pop());
    assert_eq!(medidas.peek().map(|m| m.valor), Some(15));

    let mut reverso = MonotonicQueue::new_min();
    reverso.extend([Reverse(1), Reverse(10), Reverse(5)]);
    assert_eq!(reverso.peek(), Some(&Reverse(10)));
}

#[test]
fn push_e_pop_mantem_limite_linear_de_comparacoes() {
    let mut rng = StdRng::seed_from_u64(0x1010_2026);
    for &n in &[1_000usize, 10_000, 50_000] {
        let contador = Rc::new(Cell::new(0));
        let mut queue = MonotonicQueue::new_min();
        let janela = 256;

        for i in 0..n {
            let v = rng.gen_range(-100_000..=100_000);
            queue.push(Contado::new(v, &contador));
            if i >= janela {
                assert!(queue.pop());
            }
        }

        let comparacoes = contador.get();
        assert!(
            comparacoes <= 2 * n,
            "{n} operações usaram {comparacoes} comparações (> 2n)"
        );
    }
}

#[test]
fn estresse_aleatorio_contra_vecdeque() {
    let mut rng = StdRng::seed_from_u64(0xCAFE_BABE_2026);

    for order in [MonotonicOrder::Min, MonotonicOrder::Max] {
        let mut queue = MonotonicQueue::new(order);
        let mut oraculo: VecDeque<i32> = VecDeque::new();

        for passo in 0..50_000 {
            let fazer_push = oraculo.is_empty() || (oraculo.len() < 128 && rng.gen_ratio(55, 100));
            if fazer_push {
                let valor = rng.gen_range(-500..=500);
                queue.push(valor);
                oraculo.push_back(valor);
            } else {
                assert_eq!(queue.pop(), oraculo.pop_front().is_some());
            }

            assert_eq!(queue.len(), oraculo.len());
            let esperado = match order {
                MonotonicOrder::Min => oraculo.iter().min(),
                MonotonicOrder::Max => oraculo.iter().max(),
            };
            assert_eq!(
                queue.peek(),
                esperado,
                "divergência no passo {passo} ({order:?})"
            );
            assert_eq!(queue.extremum(), esperado);

            if passo % 2_000 == 0 {
                verifica_invariante(&queue);
            }
        }

        verifica_invariante(&queue);
        while !oraculo.is_empty() {
            assert!(queue.pop());
            oraculo.pop_front();
            let esperado = match order {
                MonotonicOrder::Min => oraculo.iter().min(),
                MonotonicOrder::Max => oraculo.iter().max(),
            };
            assert_eq!(queue.peek(), esperado);
        }
        assert!(queue.is_empty());
    }
}
