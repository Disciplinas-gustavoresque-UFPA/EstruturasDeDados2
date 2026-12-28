//! Leftist Heap (heap esquerdista): fila de prioridade mesclável.
//!
//! É uma árvore binária com duas propriedades:
//! - propriedade de heap: o valor de cada nó é menor ou igual ao dos seus
//!   filhos (min-heap);
//! - propriedade esquerdista: cada nó guarda o seu *rank*, o comprimento do
//!   caminho mais à direita até um nó vazio, e o rank do filho esquerdo é
//!   sempre maior ou igual ao do filho direito.
//!
//! A propriedade esquerdista garante que um nó de rank r tem pelo menos
//! 2^r − 1 descendentes (contando ele mesmo), então o caminho mais à direita
//! de um heap com n elementos tem no máximo ⌊log₂(n + 1)⌋ nós.
//!
//! Toda a estrutura é construída sobre `merge`, que só percorre os caminhos
//! mais à direita dos dois heaps e por isso custa O(log n) no pior caso:
//! - `push(x)` é o `merge` com um heap de um elemento;
//! - `pop()` remove a raiz e faz o `merge` dos seus dois filhos.
//!
//! O caminho mais à esquerda, por outro lado, não é limitado e pode ter n
//! nós. Por isso a liberação de memória é feita de forma iterativa (ver a
//! implementação de `Drop`).

use std::collections::VecDeque;
use std::mem;

type Link<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
struct Node<T> {
    value: T,
    // comprimento do caminho mais à direita até um nó vazio (folha = 1)
    rank: usize,
    left: Link<T>,
    right: Link<T>,
}

impl<T> Node<T> {
    fn new(value: T) -> Self {
        Node {
            value,
            rank: 1,
            left: None,
            right: None,
        }
    }
}

/// Rank de uma subárvore, que pode ser vazia (rank 0).
fn rank<T>(link: &Link<T>) -> usize {
    link.as_ref().map_or(0, |node| node.rank)
}

/// Une dois heaps.
///
/// A raiz de menor valor vira a raiz do resultado, e a sua subárvore direita
/// é unida recursivamente ao outro heap. Na volta da recursão, se o filho
/// direito passar a ter rank maior que o esquerdo, os dois são trocados, o
/// que restaura a propriedade esquerdista.
///
/// Como a recursão só desce pelos caminhos mais à direita, a profundidade é
/// no máximo ⌊log₂(n + 1)⌋ + ⌊log₂(m + 1)⌋.
/// Complexidade: O(log n + log m).
fn merge<T: Ord>(a: Link<T>, b: Link<T>) -> Link<T> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(mut a), Some(mut b)) => {
            if b.value < a.value {
                mem::swap(&mut a, &mut b);
            }
            a.right = merge(a.right.take(), Some(b));
            if rank(&a.left) < rank(&a.right) {
                mem::swap(&mut a.left, &mut a.right);
            }
            a.rank = rank(&a.right) + 1;
            Some(a)
        }
    }
}

/// Libera uma árvore sem recursão, usando uma pilha explícita.
///
/// A liberação automática de uma árvore de `Box` é recursiva, com
/// profundidade igual à altura da árvore. Em um heap esquerdista, o caminho
/// mais à esquerda pode ter n nós (por exemplo, após inserções em ordem
/// decrescente), o que estouraria a pilha.
fn drop_iteratively<T>(root: Link<T>) {
    let mut stack: Vec<Box<Node<T>>> = root.into_iter().collect();
    while let Some(mut node) = stack.pop() {
        stack.extend(node.left.take());
        stack.extend(node.right.take());
        // `node` é liberado aqui, já sem filhos
    }
}

/// Fila de prioridade mesclável (min-heap) implementada como Leftist Heap.
///
/// Para obter um max-heap, use `LeftistHeap<std::cmp::Reverse<T>>`.
#[derive(Debug)]
pub struct LeftistHeap<T> {
    root: Link<T>,
    len: usize,
}

impl<T: Ord> LeftistHeap<T> {
    /// Cria um heap vazio. Complexidade: O(1).
    pub fn new() -> Self {
        LeftistHeap { root: None, len: 0 }
    }

    /// Constrói um heap a partir de um vetor.
    ///
    /// Cada elemento vira um heap de um nó, e os heaps são unidos aos pares
    /// em uma fila até sobrar apenas um. Na rodada em que os heaps têm cerca
    /// de 2^k elementos, há n / 2^k merges de custo O(k), e a soma de todas
    /// as rodadas é O(n), melhor que os O(n log n) de n chamadas de `push`.
    /// Complexidade: O(n).
    pub fn from_vec(values: Vec<T>) -> Self {
        let len = values.len();
        let mut queue: VecDeque<Link<T>> = values
            .into_iter()
            .map(|value| Some(Box::new(Node::new(value))))
            .collect();

        while queue.len() > 1 {
            let a = queue.pop_front().flatten();
            let b = queue.pop_front().flatten();
            queue.push_back(merge(a, b));
        }

        LeftistHeap {
            root: queue.pop_front().flatten(),
            len,
        }
    }

    /// Retorna a quantidade de elementos. Complexidade: O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se o heap não tiver elementos. Complexidade: O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Remove todos os elementos. Complexidade: O(n).
    pub fn clear(&mut self) {
        drop_iteratively(self.root.take());
        self.len = 0;
    }

    /// Retorna o menor elemento sem removê-lo, ou `None` se o heap estiver
    /// vazio. Complexidade: O(1).
    pub fn peek(&self) -> Option<&T> {
        self.root.as_ref().map(|node| &node.value)
    }

    /// Insere um elemento, unindo o heap a um heap de um único nó.
    /// Complexidade: O(log n).
    pub fn push(&mut self, value: T) {
        let node = Some(Box::new(Node::new(value)));
        self.root = merge(self.root.take(), node);
        self.len += 1;
    }

    /// Remove e retorna o menor elemento, ou `None` se o heap estiver vazio.
    /// A raiz é retirada e os seus dois filhos são unidos.
    /// Complexidade: O(log n).
    pub fn pop(&mut self) -> Option<T> {
        let node = self.root.take()?;
        let Node {
            value, left, right, ..
        } = *node;
        self.root = merge(left, right);
        self.len -= 1;
        Some(value)
    }

    /// Move todos os elementos de `other` para este heap.
    /// Complexidade: O(log n + log m), em que m é o tamanho de `other`.
    pub fn merge(&mut self, mut other: LeftistHeap<T>) {
        self.root = merge(self.root.take(), other.root.take());
        self.len += other.len;
        other.len = 0;
    }

    /// Consome o heap e retorna os elementos em ordem crescente.
    /// Complexidade: O(n log n).
    pub fn into_sorted_vec(mut self) -> Vec<T> {
        let mut sorted = Vec::with_capacity(self.len);
        while let Some(value) = self.pop() {
            sorted.push(value);
        }
        sorted
    }
}

impl<T: Ord> Default for LeftistHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for LeftistHeap<T> {
    fn drop(&mut self) {
        drop_iteratively(self.root.take());
    }
}

impl<T: Ord> From<Vec<T>> for LeftistHeap<T> {
    /// Equivale a `LeftistHeap::from_vec`. Complexidade: O(n).
    fn from(values: Vec<T>) -> Self {
        Self::from_vec(values)
    }
}

impl<T: Ord> FromIterator<T> for LeftistHeap<T> {
    /// Coleta os elementos e constrói o heap em O(n).
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_vec(iter.into_iter().collect())
    }
}

impl<T: Ord> Extend<T> for LeftistHeap<T> {
    /// Constrói um heap com os novos elementos e o une a este.
    /// Complexidade: O(m + log n), em que m é a quantidade de novos elementos.
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let other = Self::from_iter(iter);
        self.merge(other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    /// Verifica em toda a árvore: propriedade de heap, propriedade
    /// esquerdista, rank correto em cada nó, `len` igual à quantidade de nós
    /// e caminho mais à direita da raiz com no máximo ⌊log₂(n + 1)⌋ nós.
    /// Usa uma pilha explícita, pois o caminho esquerdo pode ser longo.
    fn check_invariants<T: Ord + std::fmt::Debug>(heap: &LeftistHeap<T>) {
        let mut count = 0;
        let mut stack: Vec<&Node<T>> = heap.root.as_deref().into_iter().collect();
        while let Some(node) = stack.pop() {
            count += 1;
            for child in [&node.left, &node.right].into_iter().flatten() {
                assert!(
                    node.value <= child.value,
                    "propriedade de heap violada em {:?}",
                    node.value
                );
                stack.push(child);
            }
            assert!(
                rank(&node.left) >= rank(&node.right),
                "propriedade esquerdista violada em {:?}",
                node.value
            );
            assert_eq!(
                node.rank,
                rank(&node.right) + 1,
                "rank incorreto em {:?}",
                node.value
            );
        }
        assert_eq!(count, heap.len(), "len diferente da quantidade de nós");
        let limite = (heap.len() + 1).ilog2() as usize;
        assert!(
            rank(&heap.root) <= limite,
            "caminho direito com {} nós para n = {}",
            rank(&heap.root),
            heap.len()
        );
    }

    /// Esvazia o heap com pops sucessivos, verificando a ordem crescente.
    fn drain_sorted<T: Ord + Clone + std::fmt::Debug>(heap: &mut LeftistHeap<T>) -> Vec<T> {
        let mut out = Vec::new();
        while let Some(v) = heap.pop() {
            if let Some(anterior) = out.last() {
                assert!(
                    *anterior <= v,
                    "pop fora de ordem: {anterior:?} antes de {v:?}"
                );
            }
            out.push(v);
        }
        out
    }

    // ── casos básicos ───────────────────────────────────────────────────────

    #[test]
    fn heap_vazio() {
        let mut heap: LeftistHeap<i32> = LeftistHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);
        check_invariants(&heap);
    }

    #[test]
    fn default_cria_heap_vazio() {
        let heap: LeftistHeap<i32> = LeftistHeap::default();
        assert!(heap.is_empty());
    }

    #[test]
    fn um_elemento() {
        let mut heap = LeftistHeap::new();
        heap.push(42);
        assert_eq!(heap.len(), 1);
        assert_eq!(heap.peek(), Some(&42));
        assert_eq!(heap.pop(), Some(42));
        assert!(heap.is_empty());
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn push_e_pop_retornam_em_ordem_crescente() {
        let mut heap = LeftistHeap::new();
        for v in [5, -3, 0, 12, 7, -10, 1] {
            heap.push(v);
            check_invariants(&heap);
        }
        assert_eq!(heap.peek(), Some(&-10));
        assert_eq!(drain_sorted(&mut heap), vec![-10, -3, 0, 1, 5, 7, 12]);
    }

    #[test]
    fn valores_repetidos() {
        let mut heap: LeftistHeap<i32> = [4, 1, 4, 1, 4, 2].into_iter().collect();
        check_invariants(&heap);
        assert_eq!(drain_sorted(&mut heap), vec![1, 1, 2, 4, 4, 4]);
    }

    #[test]
    fn strings() {
        let mut heap: LeftistHeap<String> = ["pera", "uva", "abacaxi", "banana"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(heap.peek().map(String::as_str), Some("abacaxi"));
        assert_eq!(
            drain_sorted(&mut heap),
            vec!["abacaxi", "banana", "pera", "uva"]
        );
    }

    #[test]
    fn max_heap_com_reverse() {
        let mut heap = LeftistHeap::new();
        for v in [3, 9, 1, 7] {
            heap.push(Reverse(v));
        }
        assert_eq!(heap.pop(), Some(Reverse(9)));
        assert_eq!(heap.pop(), Some(Reverse(7)));
        assert_eq!(heap.peek(), Some(&Reverse(3)));
    }

    #[test]
    fn clear_esvazia_o_heap() {
        let mut heap: LeftistHeap<i32> = (0..100).collect();
        heap.clear();
        assert!(heap.is_empty());
        assert_eq!(heap.peek(), None);
        heap.push(5);
        assert_eq!(heap.pop(), Some(5));
    }

    // ── merge ───────────────────────────────────────────────────────────────

    #[test]
    fn merge_com_heaps_vazios() {
        let mut heap: LeftistHeap<i32> = LeftistHeap::new();
        heap.merge(LeftistHeap::new());
        assert!(heap.is_empty());

        heap.merge((1..=3).collect());
        assert_eq!(heap.len(), 3);
        heap.merge(LeftistHeap::new());
        assert_eq!(heap.len(), 3);
        check_invariants(&heap);
    }

    #[test]
    fn merge_de_tamanhos_diferentes_e_elementos_em_comum() {
        let mut a: LeftistHeap<i32> = vec![5, 1, 9, 3].into();
        let b: LeftistHeap<i32> = (0..50).rev().collect();
        a.merge(b);
        assert_eq!(a.len(), 54);
        check_invariants(&a);

        let mut esperado: Vec<i32> = (0..50).chain([5, 1, 9, 3]).collect();
        esperado.sort();
        assert_eq!(drain_sorted(&mut a), esperado);
    }

    #[test]
    fn merge_nao_depende_da_ordem() {
        let mut a: LeftistHeap<i32> = (0..20).map(|x| x * 3).collect();
        let b: LeftistHeap<i32> = (0..20).map(|x| x * 3 + 1).collect();
        let mut c: LeftistHeap<i32> = (0..20).map(|x| x * 3 + 1).collect();
        let d: LeftistHeap<i32> = (0..20).map(|x| x * 3).collect();
        a.merge(b);
        c.merge(d);
        assert_eq!(a.into_sorted_vec(), c.into_sorted_vec());
    }

    // ── construção ──────────────────────────────────────────────────────────

    #[test]
    fn from_vec_equivale_a_pushes_sucessivos() {
        for n in 0..=40 {
            let valores: Vec<i32> = (0..n).map(|x| (x * 37 + 11) % 23 - 10).collect();
            let mut construido = LeftistHeap::from_vec(valores.clone());
            check_invariants(&construido);

            let mut incremental = LeftistHeap::new();
            for &v in &valores {
                incremental.push(v);
            }
            assert_eq!(
                drain_sorted(&mut construido),
                drain_sorted(&mut incremental),
                "n={n}"
            );
        }
    }

    #[test]
    fn from_from_iterator_e_extend() {
        let a: LeftistHeap<i32> = vec![3, 1, 2].into();
        let b: LeftistHeap<i32> = [3, 1, 2].into_iter().collect();
        let mut c = LeftistHeap::new();
        c.push(10);
        c.extend([3, 1, 2]);
        check_invariants(&c);
        assert_eq!(a.into_sorted_vec(), vec![1, 2, 3]);
        assert_eq!(b.into_sorted_vec(), vec![1, 2, 3]);
        assert_eq!(c.into_sorted_vec(), vec![1, 2, 3, 10]);
    }

    #[test]
    fn into_sorted_vec_ordena() {
        let valores = vec![9, -4, 7, 7, 0, 3, -4, 100];
        let mut esperado = valores.clone();
        esperado.sort();
        assert_eq!(LeftistHeap::from_vec(valores).into_sorted_vec(), esperado);
    }

    // ── testes aleatórios ───────────────────────────────────────────────────

    /// Gerador pseudoaleatório simples (xorshift), para não adicionar dependências.
    struct Xorshift(u64);

    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn valor(&mut self) -> i32 {
            (self.next() % 1001) as i32 - 500
        }
    }

    #[test]
    fn operacoes_aleatorias_comparadas_com_binary_heap() {
        // semente fixa: o teste é reproduzível
        let mut rng = Xorshift(0x2545_F491_4F6C_DD1D);
        let mut heap = LeftistHeap::new();
        // BinaryHeap é um max-heap; Reverse o transforma em min-heap
        let mut referencia = BinaryHeap::new();

        for passo in 0..20_000 {
            match rng.next() % 6 {
                0..=2 => {
                    let v = rng.valor();
                    heap.push(v);
                    referencia.push(Reverse(v));
                }
                3 => assert_eq!(heap.pop(), referencia.pop().map(|Reverse(v)| v)),
                4 => assert_eq!(heap.peek(), referencia.peek().map(|Reverse(v)| v)),
                _ => {
                    // une um segundo heap aleatório de até 20 elementos
                    let tamanho = (rng.next() % 21) as usize;
                    let novos: Vec<i32> = (0..tamanho).map(|_| rng.valor()).collect();
                    referencia.extend(novos.iter().map(|&v| Reverse(v)));
                    heap.merge(LeftistHeap::from_vec(novos));
                }
            }
            assert_eq!(heap.len(), referencia.len());
            if passo % 500 == 0 {
                check_invariants(&heap);
            }
        }
        check_invariants(&heap);
        let esperado: Vec<i32> = referencia
            .into_sorted_vec()
            .into_iter()
            .rev()
            .map(|Reverse(v)| v)
            .collect();
        assert_eq!(heap.into_sorted_vec(), esperado);
    }

    // ── escala ──────────────────────────────────────────────────────────────

    #[test]
    fn caminho_esquerdo_longo_nao_estoura_a_pilha() {
        // Inserções em ordem decrescente: cada novo elemento vira a raiz, e o
        // heap anterior passa a ser o filho esquerdo, formando uma cadeia de
        // n nós para a esquerda. A liberação recursiva padrão de Box
        // estouraria a pilha; o Drop iterativo não.
        let n = 1_000_000;
        let mut heap = LeftistHeap::new();
        for v in (0..n).rev() {
            heap.push(v);
        }
        assert_eq!(heap.len(), n as usize);
        assert_eq!(rank(&heap.root), 1); // caminho direito com um único nó
        for esperado in 0..1_000 {
            assert_eq!(heap.pop(), Some(esperado));
        }
        check_invariants(&heap);
        // o heap é liberado aqui, ao sair do escopo
    }

    #[test]
    fn muitos_merges_de_heaps_grandes() {
        // 200 heaps de 1.000 elementos unidos um a um
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        let mut heap = LeftistHeap::new();
        let mut todos = Vec::new();
        for _ in 0..200 {
            let novos: Vec<i32> = (0..1_000).map(|_| rng.valor()).collect();
            todos.extend_from_slice(&novos);
            heap.merge(LeftistHeap::from_vec(novos));
        }
        assert_eq!(heap.len(), 200_000);
        check_invariants(&heap);
        todos.sort();
        assert_eq!(heap.into_sorted_vec(), todos);
    }
}
