use super::PersistentStack;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cell::Cell;
use std::rc::Rc;

/// Tipo sem `Clone` nem `Default` para validar operações que não exigem esses traits.
#[derive(Debug, PartialEq, Eq)]
struct NaoClonavel(i32);

/// Tipo auxiliar que contabiliza quantas instâncias já foram destruídas (`Drop`).
struct RastreadorDrop {
    id: usize,
    drops: Rc<Cell<usize>>,
}

impl RastreadorDrop {
    fn new(id: usize, drops: &Rc<Cell<usize>>) -> Self {
        Self {
            id,
            drops: Rc::clone(drops),
        }
    }
}

impl Drop for RastreadorDrop {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn pilha_nova_empty_e_default_estao_vazias() {
    let nova: PersistentStack<i32> = PersistentStack::new();
    let vazia: PersistentStack<i32> = PersistentStack::empty();
    let padrao: PersistentStack<NaoClonavel> = PersistentStack::default();

    assert!(nova.is_empty());
    assert_eq!(nova.len(), 0);
    assert!(vazia.is_empty());
    assert_eq!(vazia.len(), 0);
    assert!(padrao.is_empty());
    assert_eq!(padrao.len(), 0);
    assert_eq!(nova, vazia);
}

#[test]
fn operacoes_em_pilha_vazia_retornam_none() {
    let vazia: PersistentStack<i32> = PersistentStack::new();
    assert_eq!(vazia.peek(), None);
    assert_eq!(vazia.pop(), None);
    assert_eq!(vazia.pop_ref(), None);
    assert_eq!(vazia.iter().next(), None);
    assert_eq!(vazia.iter().len(), 0);
}

#[test]
fn pilha_unitaria_push_peek_pop() {
    let v0: PersistentStack<i32> = PersistentStack::new();
    let v1 = v0.push(42);

    assert!(v0.is_empty());
    assert!(!v1.is_empty());
    assert_eq!(v1.len(), 1);
    assert_eq!(v1.peek(), Some(&42));

    let (valor, v2) = v1.pop().expect("pilha unitária deve permitir pop");
    assert_eq!(valor, 42);
    assert!(v2.is_empty());
    assert_eq!(v2.len(), 0);
    assert_eq!(v2.peek(), None);

    // Versão anterior continua intacta.
    assert_eq!(v1.len(), 1);
    assert_eq!(v1.peek(), Some(&42));
}

#[test]
fn ordem_lifo_em_multiplos_push_e_pop() {
    let mut stack = PersistentStack::new();
    for i in 1..=5 {
        stack = stack.push(i);
        assert_eq!(stack.len(), i as usize);
        assert_eq!(stack.peek(), Some(&i));
    }

    let mut removidos = Vec::new();
    while let Some((val, next)) = stack.pop() {
        removidos.push(val);
        stack = next;
    }

    assert_eq!(removidos, vec![5, 4, 3, 2, 1]);
    assert!(stack.is_empty());
}

#[test]
fn push_e_pop_preservam_versoes_anteriores() {
    let v0 = PersistentStack::new();
    let v1 = v0.push("a");
    let v2 = v1.push("b");
    let v3 = v2.push("c");
    let (topo, v4) = v3.pop().expect("v3 possui topo");

    assert_eq!(topo, "c");
    assert_eq!(v0.iter().copied().collect::<Vec<_>>(), Vec::<&str>::new());
    assert_eq!(v1.iter().copied().collect::<Vec<_>>(), vec!["a"]);
    assert_eq!(v2.iter().copied().collect::<Vec<_>>(), vec!["b", "a"]);
    assert_eq!(v3.iter().copied().collect::<Vec<_>>(), vec!["c", "b", "a"]);
    assert_eq!(v4.iter().copied().collect::<Vec<_>>(), vec!["b", "a"]);
    assert_eq!(v4, v2);
}

#[test]
fn ramificacao_multipla_a_partir_de_versao_intermediaria() {
    let base = PersistentStack::new().push(10).push(20);

    let ramo_a = base.push(30).push(40);
    let ramo_b = base.push(99);
    let (removido, ramo_c) = base.pop().expect("base tem elementos");
    let ramo_c = ramo_c.push(77);

    assert_eq!(removido, 20);
    assert_eq!(base.iter().copied().collect::<Vec<_>>(), vec![20, 10]);
    assert_eq!(
        ramo_a.iter().copied().collect::<Vec<_>>(),
        vec![40, 30, 20, 10]
    );
    assert_eq!(ramo_b.iter().copied().collect::<Vec<_>>(), vec![99, 20, 10]);
    assert_eq!(ramo_c.iter().copied().collect::<Vec<_>>(), vec![77, 10]);
}

#[test]
fn simulacao_undo_redo_com_bifurcacao() {
    let s0 = PersistentStack::new();
    let s1 = s0.push("digitar A");
    let s2 = s1.push("digitar B");
    let s3 = s2.push("digitar C");

    // Undo duas vezes voltando para o estado de s1.
    let (_, undo1) = s3.pop().expect("undo 1");
    let (_, undo2) = undo1.pop().expect("undo 2");
    assert_eq!(undo2, s1);

    // Nova edição a partir do estado desfeito cria nova linha temporal.
    let novo_ramo = undo2.push("digitar X");

    // Histórico antigo (redo) permanece acessível intacto.
    assert_eq!(
        s3.iter().copied().collect::<Vec<_>>(),
        vec!["digitar C", "digitar B", "digitar A"]
    );
    assert_eq!(
        novo_ramo.iter().copied().collect::<Vec<_>>(),
        vec!["digitar X", "digitar A"]
    );
}

#[test]
fn compartilhamento_estrutural_mesmo_endereco_na_memoria() {
    let v1 = PersistentStack::new().push(String::from("raiz"));
    let v2 = v1.push(String::from("comum"));

    let ramo_a = v2.push(String::from("ramo_a"));
    let ramo_b = v2.push(String::from("ramo_b"));

    // A cauda de ramo_a e ramo_b compartilha exatamente o mesmo Rc de v2.
    let (_, cauda_a) = ramo_a.pop_ref().expect("ramo_a tem topo");
    let (_, cauda_b) = ramo_b.pop_ref().expect("ramo_b tem topo");

    assert!(Rc::ptr_eq(
        cauda_a.head.as_ref().expect("cauda_a não vazia"),
        v2.head.as_ref().expect("v2 não vazia")
    ));
    assert!(Rc::ptr_eq(
        cauda_a.head.as_ref().expect("cauda_a não vazia"),
        cauda_b.head.as_ref().expect("cauda_b não vazia")
    ));

    // Os elementos compartilhados ocupam exatamente o mesmo endereço na memória.
    let ptrs_a: Vec<*const String> = ramo_a.iter().map(std::ptr::from_ref).collect();
    let ptrs_b: Vec<*const String> = ramo_b.iter().map(std::ptr::from_ref).collect();

    assert!(!std::ptr::eq(ptrs_a[0], ptrs_b[0]));
    assert!(std::ptr::eq(ptrs_a[1], ptrs_b[1]));
    assert!(std::ptr::eq(ptrs_a[2], ptrs_b[2]));
}

#[test]
fn clone_e_pop_ref_funcionam_com_tipo_nao_clone() {
    let v1 = PersistentStack::new().push(NaoClonavel(1));
    let v2 = v1.push(NaoClonavel(2));
    let v2_clone = v2.clone();

    assert!(Rc::ptr_eq(
        v2.head.as_ref().expect("v2 tem nó"),
        v2_clone.head.as_ref().expect("v2_clone tem nó")
    ));

    let (topo, cauda) = v2_clone.pop_ref().expect("pop_ref em pilha não vazia");
    assert_eq!(topo, &NaoClonavel(2));
    assert_eq!(cauda.peek(), Some(&NaoClonavel(1)));
    assert_eq!(cauda.len(), 1);
    assert_eq!(v2.len(), 2);
}

#[test]
fn drop_respeita_compartilhamento_e_nao_vaza_memoria() {
    let drops = Rc::new(Cell::new(0));

    {
        let base = PersistentStack::new()
            .push(RastreadorDrop::new(1, &drops))
            .push(RastreadorDrop::new(2, &drops));

        {
            let ramo = base
                .push(RastreadorDrop::new(3, &drops))
                .push(RastreadorDrop::new(4, &drops));
            assert_eq!(ramo.peek().map(|r| r.id), Some(4));
            assert_eq!(drops.get(), 0);
        }

        // Apenas os 2 nós exclusivos de `ramo` devem ter sido liberados.
        assert_eq!(drops.get(), 2);
        assert_eq!(base.len(), 2);
        assert_eq!(base.peek().map(|r| r.id), Some(2));
    }

    // Após `base` sair de escopo, todos os 4 nós devem ter sido liberados.
    assert_eq!(drops.get(), 4);
}

#[test]
fn drop_iterativo_nao_estoura_pilha_em_versao_profunda() {
    const N: usize = 200_000;

    let mut stack = PersistentStack::new();
    for i in 0..N {
        stack = stack.push(i);
    }

    assert_eq!(stack.len(), N);
    assert_eq!(stack.peek(), Some(&(N - 1)));
    drop(stack);
}

#[test]
fn drop_iterativo_para_no_no_compartilhado_em_versao_profunda() {
    const COMPARTILHADOS: usize = 50_000;
    const EXCLUSIVOS: usize = 150_000;
    let drops = Rc::new(Cell::new(0));

    let mut base = PersistentStack::new();
    for i in 0..COMPARTILHADOS {
        base = base.push(RastreadorDrop::new(i, &drops));
    }

    {
        let mut ramo = base.clone();
        for i in 0..EXCLUSIVOS {
            ramo = ramo.push(RastreadorDrop::new(COMPARTILHADOS + i, &drops));
        }
        assert_eq!(ramo.len(), COMPARTILHADOS + EXCLUSIVOS);
    }

    assert_eq!(drops.get(), EXCLUSIVOS);
    assert_eq!(base.len(), COMPARTILHADOS);

    drop(base);
    assert_eq!(drops.get(), COMPARTILHADOS + EXCLUSIVOS);
}

#[test]
fn iter_e_into_iter_percorrem_em_ordem_lifo_com_exact_size() {
    let stack = PersistentStack::new().push(10).push(20).push(30);

    let mut it = stack.iter();
    assert_eq!(it.len(), 3);
    assert_eq!(it.size_hint(), (3, Some(3)));
    assert_eq!(it.next(), Some(&30));
    assert_eq!(it.len(), 2);
    assert_eq!(it.next(), Some(&20));
    assert_eq!(it.len(), 1);
    assert_eq!(it.next(), Some(&10));
    assert_eq!(it.len(), 0);
    assert_eq!(it.next(), None);
    // FusedIterator: continua retornando None.
    assert_eq!(it.next(), None);

    let mut via_for = Vec::new();
    for &elem in &stack {
        via_for.push(elem);
    }
    assert_eq!(via_for, vec![30, 20, 10]);
}

#[test]
fn from_iterator_constroi_pilha_na_ordem_correta() {
    let stack: PersistentStack<i32> = (1..=4).collect();
    assert_eq!(stack.len(), 4);
    assert_eq!(stack.peek(), Some(&4));
    assert_eq!(stack.iter().copied().collect::<Vec<_>>(), vec![4, 3, 2, 1]);
}

#[test]
fn igualdade_parcial_e_total_incluindo_nan() {
    let a = PersistentStack::new().push(1).push(2).push(3);
    let b = PersistentStack::new().push(1).push(2).push(3);
    let c = a.clone();
    let diferente_valor = PersistentStack::new().push(1).push(99).push(3);
    let diferente_len = PersistentStack::new().push(1).push(2);

    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_ne!(a, diferente_valor);
    assert_ne!(a, diferente_len);

    // Mesmo compartilhando o nó com NaN, PartialEq deve respeitar NaN != NaN.
    let nan_stack = PersistentStack::new().push(f64::NAN);
    let nan_clone = nan_stack.clone();
    assert_ne!(nan_stack, nan_clone);
}

#[test]
fn debug_formata_do_topo_para_base() {
    let stack = PersistentStack::new().push(1).push(2).push(3);
    assert_eq!(format!("{stack:?}"), "[3, 2, 1]");
    assert_eq!(format!("{:?}", stack.iter()), "[3, 2, 1]");
}

#[test]
fn estresse_oraculo_com_ramificacoes_aleatorias() {
    const OPERACOES: usize = 3_000;
    let mut rng = StdRng::seed_from_u64(0xED2_2026);

    let mut versoes_pilha: Vec<PersistentStack<i32>> = vec![PersistentStack::new()];
    let mut versoes_oraculo: Vec<Vec<i32>> = vec![Vec::new()];

    for _ in 0..OPERACOES {
        let idx = rng.gen_range(0..versoes_pilha.len());
        let acao = rng.gen_range(0..100);

        if acao < 60 {
            // Push a partir de uma versão aleatória (criando nova ramificação).
            let val = rng.gen_range(-10_000..=10_000);
            let nova_pilha = versoes_pilha[idx].push(val);
            let mut novo_oraculo = versoes_oraculo[idx].clone();
            novo_oraculo.push(val);

            assert_eq!(nova_pilha.len(), novo_oraculo.len());
            assert_eq!(nova_pilha.peek(), novo_oraculo.last());

            versoes_pilha.push(nova_pilha);
            versoes_oraculo.push(novo_oraculo);
        } else {
            // Pop a partir de uma versão aleatória.
            let mut novo_oraculo = versoes_oraculo[idx].clone();
            let esperado = novo_oraculo.pop();

            match (versoes_pilha[idx].pop(), esperado) {
                (Some((val, nova_pilha)), Some(val_esp)) => {
                    assert_eq!(val, val_esp);
                    assert_eq!(nova_pilha.len(), novo_oraculo.len());
                    assert_eq!(nova_pilha.peek(), novo_oraculo.last());
                    versoes_pilha.push(nova_pilha);
                    versoes_oraculo.push(novo_oraculo);
                }
                (None, None) => {
                    assert!(versoes_pilha[idx].is_empty());
                }
                (obtido, esperado) => {
                    panic!("divergência no pop: obtido={obtido:?}, esperado={esperado:?}");
                }
            }
        }
    }

    // Valida integralmente todas as versões preservadas no histórico.
    assert_eq!(versoes_pilha.len(), versoes_oraculo.len());
    for (pilha, oraculo) in versoes_pilha.iter().zip(versoes_oraculo.iter()) {
        assert_eq!(pilha.len(), oraculo.len());
        assert_eq!(pilha.is_empty(), oraculo.is_empty());
        assert_eq!(pilha.peek(), oraculo.last());

        let elementos_pilha: Vec<i32> = pilha.iter().copied().collect();
        let elementos_esperados: Vec<i32> = oraculo.iter().rev().copied().collect();
        assert_eq!(elementos_pilha, elementos_esperados);
    }
}
