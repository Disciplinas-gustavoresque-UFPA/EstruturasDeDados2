//! Treap: árvore binária de busca aleatorizada (Seidel e Aragon, 1989).
//!
//! Cada nó guarda um valor e uma prioridade sorteada. A árvore é ao mesmo
//! tempo:
//! - uma árvore binária de busca pelos valores (menores à esquerda, maiores
//!   à direita);
//! - um heap pelas prioridades (cada nó tem prioridade maior ou igual à dos
//!   seus filhos).
//!
//! Como as prioridades são aleatórias, a forma da árvore é a mesma que se os
//! valores tivessem sido inseridos em ordem aleatória, o que dá altura
//! esperada O(log n) para qualquer sequência de operações, sem regras de
//! rebalanceamento como as da AVL ou da rubro-negra.
//!
//! As operações são construídas sobre duas funções:
//! - `split(árvore, chave)`: divide a árvore em uma parte com os valores
//!   menores que a chave e outra com os maiores ou iguais;
//! - `merge(a, b)`: une duas árvores, sendo todos os valores de `a` menores
//!   que os de `b`, escolhendo como raiz o nó de maior prioridade.
//!
//! Nenhuma delas precisa de ponteiro para o nó pai, então a árvore é
//! representada apenas com `Option<Box<Node>>`.
//!
//! Referência: R. Seidel e C. R. Aragon, "Randomized Search Trees",
//! Algorithmica, 16(4/5), 1996.

use std::cmp::Ordering;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

type Link<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
struct Node<T> {
    value: T,
    priority: u64,
    // quantidade de nós da subárvore com raiz neste nó, usada por kth e rank
    size: usize,
    left: Link<T>,
    right: Link<T>,
}

impl<T> Node<T> {
    fn new(value: T, priority: u64) -> Self {
        Node {
            value,
            priority,
            size: 1,
            left: None,
            right: None,
        }
    }

    /// Recalcula o tamanho da subárvore a partir dos filhos.
    fn update_size(&mut self) {
        self.size = 1 + size(&self.left) + size(&self.right);
    }
}

/// Tamanho de uma subárvore, que pode ser vazia.
fn size<T>(link: &Link<T>) -> usize {
    link.as_ref().map_or(0, |node| node.size)
}

/// Divide a árvore em duas: a primeira com os valores menores que `key` e a
/// segunda com os valores maiores ou iguais a `key`.
/// Complexidade: O(log n) esperado (proporcional à altura).
fn split<T: Ord>(link: Link<T>, key: &T) -> (Link<T>, Link<T>) {
    match link {
        None => (None, None),
        Some(mut node) => {
            if node.value < *key {
                // o nó e sua subárvore esquerda ficam à esquerda;
                // a subárvore direita ainda precisa ser dividida
                let (left, right) = split(node.right.take(), key);
                node.right = left;
                node.update_size();
                (Some(node), right)
            } else {
                let (left, right) = split(node.left.take(), key);
                node.left = right;
                node.update_size();
                (left, Some(node))
            }
        }
    }
}

/// Une duas árvores. Pré-condição: todos os valores de `a` são menores que
/// todos os valores de `b`. A raiz do resultado é o nó de maior prioridade,
/// o que mantém a propriedade de heap.
/// Complexidade: O(log n) esperado.
fn merge<T>(a: Link<T>, b: Link<T>) -> Link<T> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(mut a), Some(mut b)) => {
            if a.priority > b.priority {
                a.right = merge(a.right.take(), Some(b));
                a.update_size();
                Some(a)
            } else {
                b.left = merge(Some(a), b.left.take());
                b.update_size();
                Some(b)
            }
        }
    }
}

/// Remove `value` da subárvore, substituindo o nó encontrado pela união dos
/// seus filhos. Retorna `true` se o valor foi removido.
fn remove_from<T: Ord>(link: &mut Link<T>, value: &T) -> bool {
    let ordering = match link {
        None => return false,
        Some(node) => value.cmp(&node.value),
    };

    if ordering == Ordering::Equal {
        if let Some(node) = link.take() {
            let Node { left, right, .. } = *node;
            *link = merge(left, right);
        }
        return true;
    }

    let Some(node) = link else { return false };
    let removed = if ordering == Ordering::Less {
        remove_from(&mut node.left, value)
    } else {
        remove_from(&mut node.right, value)
    };
    if removed {
        node.update_size();
    }
    removed
}

/// Altura de uma subárvore (árvore vazia tem altura 0).
fn height<T>(link: &Link<T>) -> usize {
    match link {
        None => 0,
        Some(node) => 1 + height(&node.left).max(height(&node.right)),
    }
}

/// Gerador pseudoaleatório simples (xorshift64) usado para sortear as
/// prioridades, sem adicionar dependências ao projeto.
#[derive(Debug)]
struct Xorshift64(u64);

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        // o xorshift não pode ter estado 0, pois ficaria preso nele
        Xorshift64(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Conjunto ordenado implementado como Treap, sem elementos repetidos.
///
/// Busca, inserção e remoção têm custo O(log n) esperado, em que a esperança
/// é tomada sobre as prioridades aleatórias, e não sobre a entrada: nenhuma
/// sequência de operações consegue forçar o pior caso O(n), que só ocorre
/// com probabilidade desprezível.
#[derive(Debug)]
pub struct Treap<T> {
    root: Link<T>,
    rng: Xorshift64,
}

impl<T: Ord> Treap<T> {
    /// Cria um Treap vazio com uma semente imprevisível para as prioridades.
    /// Complexidade: O(1).
    pub fn new() -> Self {
        // RandomState é inicializado pela biblioteca padrão com valores
        // aleatórios do sistema operacional
        let seed = RandomState::new().build_hasher().finish();
        Self::with_seed(seed)
    }

    /// Cria um Treap vazio com uma semente fixa, o que torna a forma da
    /// árvore reprodutível (útil em testes e medições).
    /// Complexidade: O(1).
    pub fn with_seed(seed: u64) -> Self {
        Treap {
            root: None,
            rng: Xorshift64::new(seed),
        }
    }

    /// Retorna a quantidade de elementos. Complexidade: O(1).
    pub fn len(&self) -> usize {
        size(&self.root)
    }

    /// Retorna `true` se o Treap não tiver elementos. Complexidade: O(1).
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Insere `value`. Retorna `false`, sem alterar o Treap, se o valor já
    /// estiver presente.
    ///
    /// A árvore é dividida em menores e maiores que o valor, e o novo nó é
    /// unido entre as duas partes; o `merge` o posiciona de acordo com a sua
    /// prioridade.
    /// Complexidade: O(log n) esperado.
    pub fn insert(&mut self, value: T) -> bool {
        if self.contains(&value) {
            return false;
        }
        let priority = self.rng.next();
        let (left, right) = split(self.root.take(), &value);
        let node = Some(Box::new(Node::new(value, priority)));
        self.root = merge(merge(left, node), right);
        true
    }

    /// Remove `value`. Retorna `false` se o valor não estiver presente.
    ///
    /// O nó removido é substituído pelo `merge` dos seus dois filhos.
    /// Complexidade: O(log n) esperado.
    pub fn remove(&mut self, value: &T) -> bool {
        remove_from(&mut self.root, value)
    }

    /// Retorna `true` se `value` estiver presente.
    /// Complexidade: O(log n) esperado.
    pub fn contains(&self, value: &T) -> bool {
        let mut link = &self.root;
        while let Some(node) = link {
            match value.cmp(&node.value) {
                Ordering::Less => link = &node.left,
                Ordering::Greater => link = &node.right,
                Ordering::Equal => return true,
            }
        }
        false
    }

    /// Retorna o k-ésimo menor elemento, contando a partir de 0, ou `None` se
    /// `k >= len()`.
    ///
    /// Usa o tamanho das subárvores: se a subárvore esquerda tem `k`
    /// elementos, a raiz é a resposta; se tem mais, a resposta está à
    /// esquerda; senão, está à direita, descontando os elementos já pulados.
    /// Complexidade: O(log n) esperado.
    pub fn kth(&self, mut k: usize) -> Option<&T> {
        let mut link = &self.root;
        while let Some(node) = link {
            let left_size = size(&node.left);
            match k.cmp(&left_size) {
                Ordering::Less => link = &node.left,
                Ordering::Equal => return Some(&node.value),
                Ordering::Greater => {
                    k -= left_size + 1;
                    link = &node.right;
                }
            }
        }
        None
    }

    /// Retorna quantos elementos são menores que `value`. O valor não precisa
    /// estar presente no Treap. Se estiver, `kth(rank(value))` o retorna.
    /// Complexidade: O(log n) esperado.
    pub fn rank(&self, value: &T) -> usize {
        let mut count = 0;
        let mut link = &self.root;
        while let Some(node) = link {
            if node.value < *value {
                count += size(&node.left) + 1;
                link = &node.right;
            } else {
                link = &node.left;
            }
        }
        count
    }

    /// Retorna o menor elemento, ou `None` se o Treap estiver vazio.
    /// Complexidade: O(log n) esperado.
    pub fn min(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(left) = node.left.as_deref() {
            node = left;
        }
        Some(&node.value)
    }

    /// Retorna o maior elemento, ou `None` se o Treap estiver vazio.
    /// Complexidade: O(log n) esperado.
    pub fn max(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(right) = node.right.as_deref() {
            node = right;
        }
        Some(&node.value)
    }

    /// Retorna a altura da árvore (0 para o Treap vazio), usada para
    /// verificar experimentalmente que ela se mantém O(log n).
    /// Complexidade: O(n).
    pub fn height(&self) -> usize {
        height(&self.root)
    }

    /// Percorre os elementos em ordem crescente.
    /// Complexidade: O(n) no total, com memória O(altura) para a pilha.
    pub fn iter(&self) -> Iter<'_, T> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(&self.root);
        iter
    }
}

impl<T: Ord> Default for Treap<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Iterador em ordem crescente sobre os elementos de um Treap.
///
/// Mantém em uma pilha o caminho de nós cujos valores ainda não foram
/// visitados, simulando o percurso em ordem sem recursão.
pub struct Iter<'a, T> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T> Iter<'a, T> {
    /// Empilha o nó e todos os seus descendentes à esquerda.
    fn push_left_spine(&mut self, mut link: &'a Link<T>) {
        while let Some(node) = link.as_deref() {
            self.stack.push(node);
            link = &node.left;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.stack.pop()?;
        self.push_left_spine(&node.right);
        Some(&node.value)
    }
}

impl<'a, T: Ord> IntoIterator for &'a Treap<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Verifica em toda a árvore: ordem de BST, propriedade de heap das
    /// prioridades e tamanho correto das subárvores.
    fn check_invariants<T: Ord + std::fmt::Debug>(treap: &Treap<T>) {
        fn check<'a, T: Ord + std::fmt::Debug>(
            link: &'a Link<T>,
            lower: Option<&'a T>,
            upper: Option<&'a T>,
        ) -> usize {
            let Some(node) = link else { return 0 };
            if let Some(lower) = lower {
                assert!(
                    node.value > *lower,
                    "ordem de BST violada em {:?}",
                    node.value
                );
            }
            if let Some(upper) = upper {
                assert!(
                    node.value < *upper,
                    "ordem de BST violada em {:?}",
                    node.value
                );
            }
            for child in [&node.left, &node.right].into_iter().flatten() {
                assert!(
                    node.priority >= child.priority,
                    "propriedade de heap violada em {:?}",
                    node.value
                );
            }
            let left = check(&node.left, lower, Some(&node.value));
            let right = check(&node.right, Some(&node.value), upper);
            assert_eq!(
                node.size,
                1 + left + right,
                "size incorreto em {:?}",
                node.value
            );
            node.size
        }
        check(&treap.root, None, None);
    }

    /// Soma das profundidades de todos os nós (a raiz tem profundidade 0).
    fn depth_sum<T>(link: &Link<T>, depth: usize) -> usize {
        match link {
            None => 0,
            Some(node) => {
                depth + depth_sum(&node.left, depth + 1) + depth_sum(&node.right, depth + 1)
            }
        }
    }

    fn treap_from(values: &[i32]) -> Treap<i32> {
        let mut treap = Treap::with_seed(42);
        for &v in values {
            treap.insert(v);
        }
        treap
    }

    // ── casos básicos ───────────────────────────────────────────────────────

    #[test]
    fn treap_vazio() {
        let treap: Treap<i32> = Treap::new();
        assert!(treap.is_empty());
        assert_eq!(treap.len(), 0);
        assert_eq!(treap.height(), 0);
        assert_eq!(treap.min(), None);
        assert_eq!(treap.max(), None);
        assert_eq!(treap.kth(0), None);
        assert_eq!(treap.rank(&10), 0);
        assert!(!treap.contains(&10));
        assert_eq!(treap.iter().next(), None);
    }

    #[test]
    fn default_cria_treap_vazio() {
        let treap: Treap<i32> = Treap::default();
        assert!(treap.is_empty());
    }

    #[test]
    fn um_elemento() {
        let mut treap = Treap::with_seed(1);
        assert!(treap.insert(7));
        assert_eq!(treap.len(), 1);
        assert_eq!(treap.height(), 1);
        assert!(treap.contains(&7));
        assert_eq!(treap.min(), Some(&7));
        assert_eq!(treap.max(), Some(&7));
        assert_eq!(treap.kth(0), Some(&7));
        assert!(treap.remove(&7));
        assert!(treap.is_empty());
    }

    #[test]
    fn insercao_repetida_retorna_false() {
        let mut treap = treap_from(&[5, 3, 8]);
        assert!(!treap.insert(3));
        assert_eq!(treap.len(), 3);
        check_invariants(&treap);
    }

    #[test]
    fn remocao_de_inexistente_retorna_false() {
        let mut treap = treap_from(&[5, 3, 8]);
        assert!(!treap.remove(&4));
        assert!(!treap.remove(&100));
        assert_eq!(treap.len(), 3);
        check_invariants(&treap);
    }

    #[test]
    fn remove_raiz_folha_e_no_interno() {
        let valores: Vec<i32> = (0..50).collect();
        let mut treap = treap_from(&valores);
        // a raiz atual, uma folha qualquer e um nó interno
        let raiz = treap.root.as_ref().unwrap().value;
        assert!(treap.remove(&raiz));
        check_invariants(&treap);
        for v in [0, 49, 25] {
            if v != raiz {
                assert!(treap.remove(&v));
                check_invariants(&treap);
            }
        }
        let esperado: Vec<i32> = valores
            .into_iter()
            .filter(|v| ![raiz, 0, 49, 25].contains(v))
            .collect();
        assert_eq!(treap.iter().copied().collect::<Vec<_>>(), esperado);
    }

    // ── consultas por ordem ─────────────────────────────────────────────────

    #[test]
    fn kth_rank_min_max_e_iter() {
        let valores = [50, 20, 80, 10, 30, 70, 90, -5, 45];
        let treap = treap_from(&valores);
        let ordenados: Vec<i32> = valores
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        assert_eq!(treap.iter().copied().collect::<Vec<_>>(), ordenados);
        assert_eq!(treap.min(), Some(&-5));
        assert_eq!(treap.max(), Some(&90));
        for (k, v) in ordenados.iter().enumerate() {
            assert_eq!(treap.kth(k), Some(v));
            assert_eq!(treap.rank(v), k);
        }
        assert_eq!(treap.kth(ordenados.len()), None);
        // rank de valores ausentes: quantos elementos são menores
        assert_eq!(treap.rank(&-100), 0);
        assert_eq!(treap.rank(&25), 3); // -5, 10, 20
        assert_eq!(treap.rank(&1000), ordenados.len());
    }

    #[test]
    fn for_com_referencia_percorre_em_ordem() {
        let treap = treap_from(&[3, 1, 2]);
        let mut visitados = Vec::new();
        for v in &treap {
            visitados.push(*v);
        }
        assert_eq!(visitados, vec![1, 2, 3]);
    }

    #[test]
    fn strings_como_chave() {
        let mut treap = Treap::with_seed(7);
        for s in ["pera", "uva", "abacaxi", "uva", "banana"] {
            treap.insert(s.to_string());
        }
        assert_eq!(treap.len(), 4);
        let ordenados: Vec<&str> = treap.iter().map(String::as_str).collect();
        assert_eq!(ordenados, vec!["abacaxi", "banana", "pera", "uva"]);
        assert!(treap.contains(&"pera".to_string()));
        assert!(treap.remove(&"banana".to_string()));
        assert_eq!(treap.kth(1), Some(&"pera".to_string()));
        check_invariants(&treap);
    }

    // ── split e merge ───────────────────────────────────────────────────────

    #[test]
    fn split_separa_menores_e_maiores_ou_iguais() {
        for key in -1..=21 {
            let mut treap = treap_from(&(0..20).collect::<Vec<_>>());
            let (left, right) = split(treap.root.take(), &key);
            let esquerda = Treap {
                root: left,
                rng: Xorshift64::new(1),
            };
            let direita = Treap {
                root: right,
                rng: Xorshift64::new(1),
            };
            check_invariants(&esquerda);
            check_invariants(&direita);
            assert!(esquerda.iter().all(|&v| v < key), "key={key}");
            assert!(direita.iter().all(|&v| v >= key), "key={key}");
            assert_eq!(esquerda.len() + direita.len(), 20, "key={key}");
            assert_eq!(esquerda.len(), key.clamp(0, 20) as usize, "key={key}");
        }
    }

    #[test]
    fn merge_desfaz_split() {
        let mut treap = treap_from(&(0..30).collect::<Vec<_>>());
        let (left, right) = split(treap.root.take(), &12);
        treap.root = merge(left, right);
        check_invariants(&treap);
        assert_eq!(
            treap.iter().copied().collect::<Vec<_>>(),
            (0..30).collect::<Vec<_>>()
        );
    }

    #[test]
    fn merge_com_arvore_vazia() {
        let mut treap = treap_from(&[1, 2, 3]);
        treap.root = merge(treap.root.take(), None);
        assert_eq!(treap.len(), 3);
        treap.root = merge(None, treap.root.take());
        assert_eq!(treap.len(), 3);
        check_invariants(&treap);
    }

    // ── testes aleatórios ───────────────────────────────────────────────────

    #[test]
    fn operacoes_aleatorias_comparadas_com_btreeset() {
        // semente fixa: o teste é reproduzível
        let mut rng = Xorshift64::new(0x2545_F491_4F6C_DD1D);
        let mut treap = Treap::with_seed(123);
        let mut referencia = BTreeSet::new();

        for passo in 0..20_000 {
            let valor = (rng.next() % 500) as i32 - 250;
            match rng.next() % 5 {
                0 | 1 => assert_eq!(treap.insert(valor), referencia.insert(valor)),
                2 => assert_eq!(treap.remove(&valor), referencia.remove(&valor)),
                3 => assert_eq!(treap.contains(&valor), referencia.contains(&valor)),
                _ => {
                    let esperado = referencia.range(..valor).count();
                    assert_eq!(treap.rank(&valor), esperado, "rank({valor})");
                    if !referencia.is_empty() {
                        let k = (rng.next() % referencia.len() as u64) as usize;
                        assert_eq!(treap.kth(k), referencia.iter().nth(k), "kth({k})");
                    }
                }
            }
            assert_eq!(treap.len(), referencia.len());
            if passo % 500 == 0 {
                check_invariants(&treap);
            }
        }
        check_invariants(&treap);
        assert!(treap.iter().eq(referencia.iter()));
        assert_eq!(treap.min(), referencia.first());
        assert_eq!(treap.max(), referencia.last());
    }

    #[test]
    fn mesma_semente_gera_a_mesma_arvore() {
        let valores: Vec<i32> = (0..1_000).collect();
        let a = treap_from(&valores);
        let b = treap_from(&valores);
        assert_eq!(a.height(), b.height());
        assert_eq!(depth_sum(&a.root, 0), depth_sum(&b.root, 0));
    }

    // ── altura e escala ─────────────────────────────────────────────────────

    #[test]
    fn entrada_ordenada_grande_mantem_altura_logaritmica() {
        // Uma BST sem balanceamento viraria uma lista de altura n
        // (e estouraria a pilha nas operações recursivas).
        let n = 200_000;
        let mut treap = Treap::with_seed(2024);
        for v in 0..n {
            treap.insert(v);
        }
        assert_eq!(treap.len(), n as usize);
        let log2_n = (n as f64).log2();
        let altura = treap.height() as f64;
        assert!(
            altura < 4.0 * log2_n,
            "altura {altura} para log2(n) = {log2_n:.1}"
        );
        check_invariants(&treap);

        for v in 0..n {
            assert!(treap.remove(&v));
        }
        assert!(treap.is_empty());
    }

    #[test]
    fn profundidade_media_proxima_do_valor_teorico() {
        // Em uma árvore com forma de BST aleatória, a profundidade média
        // esperada dos nós é cerca de 2·ln n ≈ 1,39·log2 n (menos uma constante).
        let n = 100_000;
        let mut treap = Treap::with_seed(99);
        for v in 0..n {
            treap.insert(v);
        }
        let media = depth_sum(&treap.root, 0) as f64 / n as f64;
        let log2_n = (n as f64).log2();
        let razao = media / log2_n;
        assert!(
            (1.0..1.6).contains(&razao),
            "profundidade média {media:.1} = {razao:.2}·log2(n)"
        );
    }
}
