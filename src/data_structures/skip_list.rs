//! Skip List probabilística baseada em Arena Allocation com vetor plano de ponteiros.

use std::borrow::Borrow;
use std::ops::{Bound, RangeBounds};

/// Sentinela para representar ausência de próximo nó em `forward_pool`.
const NONE: usize = usize::MAX;

/// Altura máxima da lista. Com p = 0.5, suporta $O(\log n)$ esperado até ~$2^{32}$ elementos.
const MAX_LEVEL: usize = 32;

/// Gerador pseudoaleatório leve (Xorshift64) para sorteio de níveis sem dependências externas.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Sorteia uma altura entre `1` e `MAX_LEVEL` com probabilidade p = 0.5 por nível,
    /// consumindo apenas um `u64` via `trailing_ones()`.
    fn random_level(&mut self) -> usize {
        let level = self.next_u64().trailing_ones() as usize + 1;
        level.min(MAX_LEVEL)
    }
}

struct Node<K, V> {
    key: Option<K>,
    value: Option<V>,
    /// Índice inicial do bloco deste nó em `forward_pool`.
    forward_offset: usize,
    /// Quantidade de níveis alocados para este nó em `forward_pool`.
    level: usize,
}

impl<K, V> Node<K, V> {
    fn sentinel(forward_offset: usize) -> Self {
        Self {
            key: None,
            value: None,
            forward_offset,
            level: MAX_LEVEL,
        }
    }

    fn new(key: K, value: V, forward_offset: usize, level: usize) -> Self {
        Self {
            key: Some(key),
            value: Some(value),
            forward_offset,
            level,
        }
    }
}

/// Skip List ordenada de chave-valor com busca, inserção e remoção em $O(\log n)$ esperado.
///
/// # Arquitetura interna
/// - Utiliza **Arena Allocation** (`Vec<Node<K, V>>`) com `free_list` para reaproveitamento
///   de slots removidos, mantendo o uso de memória proporcional a $O(n)$.
/// - Todos os ponteiros de avanço residem em um único vetor plano (`forward_pool: Vec<usize>`)
///   usando `usize::MAX` como sentinela nulo, evitando uma alocação no heap por nó.
/// - O índice `0` é reservado para o nó sentinela (*header*) com `MAX_LEVEL = 32` camadas.
pub struct SkipList<K, V> {
    arena: Vec<Node<K, V>>,
    /// Vetor plano de índices de próximo nó. `NONE` (`usize::MAX`) indica fim de nível.
    forward_pool: Vec<usize>,
    /// Índices de slots livres na arena prontos para reaproveitamento.
    free_list: Vec<usize>,
    /// Maior nível atualmente ocupado na lista (1-based para contagem; `0` quando vazia).
    level: usize,
    len: usize,
    rng: Rng,
}

impl<K: Ord, V> SkipList<K, V> {
    /// Cria uma Skip List vazia contendo apenas o nó sentinela no índice `0`.
    ///
    /// # Complexidade
    /// - Tempo: $O(1)$
    /// - Espaço: $O(1)$
    pub fn new() -> Self {
        Self::with_seed(0x2545_F491_4F6C_DD1D)
    }

    /// Cria uma Skip List com semente explícita para execução determinística.
    ///
    /// # Complexidade
    /// - Tempo: $O(1)$
    pub fn with_seed(seed: u64) -> Self {
        Self {
            arena: vec![Node::sentinel(0)],
            forward_pool: vec![NONE; MAX_LEVEL],
            free_list: Vec::new(),
            level: 0,
            len: 0,
            rng: Rng::new(seed),
        }
    }

    /// Retorna a quantidade de pares chave-valor armazenados.
    ///
    /// # Complexidade
    /// - Tempo: $O(1)$
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a lista não contiver elementos.
    ///
    /// # Complexidade
    /// - Tempo: $O(1)$
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    fn forward(&self, node_idx: usize, lvl: usize) -> usize {
        let off = self.arena[node_idx].forward_offset;
        self.forward_pool[off + lvl]
    }

    #[inline]
    fn set_forward(&mut self, node_idx: usize, lvl: usize, next: usize) {
        let off = self.arena[node_idx].forward_offset;
        self.forward_pool[off + lvl] = next;
    }

    /// Percorre a lista do nível mais alto até o nível `0`, retornando:
    /// - `update`: vetor onde `update[lvl]` é o índice do último nó com chave `< target` no nível `lvl`.
    /// - `candidate`: índice do primeiro nó no nível `0` com chave `>= target` (ou `NONE`).
    fn find_predecessors<Q>(&self, target: &Q) -> ([usize; MAX_LEVEL], usize)
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let mut update = [0; MAX_LEVEL];
        let mut curr = 0;

        for lvl in (0..self.level).rev() {
            loop {
                let next_idx = self.forward(curr, lvl);
                if next_idx == NONE {
                    break;
                }
                let next_key = self.arena[next_idx]
                    .key
                    .as_ref()
                    .expect("nós não-sentinela sempre possuem chave");

                if next_key.borrow() < target {
                    curr = next_idx;
                } else {
                    break;
                }
            }
            update[lvl] = curr;
        }

        let candidate = self.forward(curr, 0);
        (update, candidate)
    }

    /// Retorna o índice do primeiro nó no nível `0` que satisfaz o limite inferior `bound`.
    fn lower_bound_node<Q>(&self, bound: Bound<&Q>) -> usize
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        match bound {
            Bound::Unbounded => self.forward(0, 0),
            Bound::Included(target) => {
                let (_, candidate) = self.find_predecessors(target);
                candidate
            }
            Bound::Excluded(target) => {
                let (_, mut candidate) = self.find_predecessors(target);
                if candidate != NONE
                    && let Some(k) = self.arena[candidate].key.as_ref()
                    && k.borrow() == target
                {
                    candidate = self.forward(candidate, 0);
                }
                candidate
            }
        }
    }

    /// Retorna uma referência ao valor associado à `key`, ou `None` se não existir.
    ///
    /// Aceita qualquer forma emprestada `Q` da chave (ex.: `&str` para `SkipList<String, V>`).
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        if self.is_empty() {
            return None;
        }

        let (_, candidate) = self.find_predecessors(key);
        if candidate != NONE
            && let Some(k) = self.arena[candidate].key.as_ref()
            && k.borrow() == key
        {
            return self.arena[candidate].value.as_ref();
        }
        None
    }

    /// Retorna `true` se a `key` estiver presente na Skip List.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Insere um par chave-valor na Skip List.
    ///
    /// Se a chave já estiver presente, substitui o valor existente e retorna `Some(valor_antigo)`.
    /// Caso contrário, insere o novo nó reutilizando um slot da `free_list` quando disponível.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    /// - Espaço esperado: $O(1)$ amortizado por nó
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (mut update, candidate) = self.find_predecessors(&key);

        if candidate != NONE && self.arena[candidate].key.as_ref() == Some(&key) {
            return self.arena[candidate].value.replace(value);
        }

        let new_level = self.rng.random_level();

        if new_level > self.level {
            for pred in update.iter_mut().take(new_level).skip(self.level) {
                *pred = 0;
            }
            self.level = new_level;
        }

        let new_idx = if let Some(reused_idx) = self.free_list.pop() {
            let existing_cap = self.arena[reused_idx].level;
            let offset = if existing_cap >= new_level {
                self.arena[reused_idx].forward_offset
            } else {
                let new_off = self.forward_pool.len();
                self.forward_pool.resize(new_off + new_level, NONE);
                new_off
            };
            self.arena[reused_idx] = Node::new(key, value, offset, new_level.max(existing_cap));
            reused_idx
        } else {
            let offset = self.forward_pool.len();
            self.forward_pool.resize(offset + new_level, NONE);
            let idx = self.arena.len();
            self.arena.push(Node::new(key, value, offset, new_level));
            idx
        };

        for (lvl, &pred_idx) in update.iter().enumerate().take(new_level) {
            let next = self.forward(pred_idx, lvl);
            self.set_forward(new_idx, lvl, next);
            self.set_forward(pred_idx, lvl, new_idx);
        }

        self.len += 1;
        None
    }

    /// Remove a `key` da Skip List e retorna o valor associado, ou `None` se não existir.
    ///
    /// O slot removido é adicionado à `free_list` para reaproveitamento futuro.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        if self.is_empty() {
            return None;
        }

        let (update, candidate) = self.find_predecessors(key);
        if candidate == NONE {
            return None;
        }

        let matches = self.arena[candidate]
            .key
            .as_ref()
            .is_some_and(|k| k.borrow() == key);
        if !matches {
            return None;
        }

        for (lvl, &pred_idx) in update.iter().enumerate().take(self.level) {
            if self.forward(pred_idx, lvl) != candidate {
                break;
            }
            let after = self.forward(candidate, lvl);
            self.set_forward(pred_idx, lvl, after);
        }

        self.arena[candidate].key.take();
        let removed_value = self.arena[candidate].value.take();
        let off = self.arena[candidate].forward_offset;
        let cap = self.arena[candidate].level;
        self.forward_pool[off..off + cap].fill(NONE);
        self.free_list.push(candidate);

        while self.level > 0 && self.forward(0, self.level - 1) == NONE {
            self.level -= 1;
        }

        self.len -= 1;
        removed_value
    }

    /// Retorna um iterador em ordem crescente sobre todos os pares `(&K, &V)`.
    ///
    /// # Complexidade
    /// - Tempo total: $O(n)$
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            list: self,
            curr: self.forward(0, 0),
        }
    }

    /// Retorna um iterador em ordem crescente sobre os pares `(&K, &V)` cujas chaves
    /// estejam dentro do intervalo especificado (`range`).
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n + k)$, onde $k$ é o número de elementos no intervalo.
    pub fn range<Q, R>(&self, range: R) -> Range<'_, K, V, Q, R>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        R: RangeBounds<Q>,
    {
        let curr = self.lower_bound_node(range.start_bound());
        Range {
            list: self,
            curr,
            range,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<K: Ord, V> Default for SkipList<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Iterador em ordem sobre os pares `(&K, &V)` de uma `SkipList`.
pub struct Iter<'a, K, V> {
    list: &'a SkipList<K, V>,
    curr: usize,
}

impl<'a, K: Ord, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr == NONE {
            return None;
        }
        let node = &self.list.arena[self.curr];
        let k = node.key.as_ref()?;
        let v = node.value.as_ref()?;
        self.curr = self.list.forward(self.curr, 0);
        Some((k, v))
    }
}

/// Iterador em ordem sobre um intervalo de chaves de uma `SkipList`.
pub struct Range<'a, K, V, Q: ?Sized, R> {
    list: &'a SkipList<K, V>,
    curr: usize,
    range: R,
    _marker: std::marker::PhantomData<&'a Q>,
}

impl<'a, K, V, Q, R> Iterator for Range<'a, K, V, Q, R>
where
    K: Ord + Borrow<Q>,
    Q: Ord + ?Sized,
    R: RangeBounds<Q>,
{
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr == NONE {
            return None;
        }
        let node = &self.list.arena[self.curr];
        let k = node.key.as_ref()?;
        let within_end = match self.range.end_bound() {
            Bound::Unbounded => true,
            Bound::Included(end) => k.borrow() <= end,
            Bound::Excluded(end) => k.borrow() < end,
        };
        if !within_end {
            self.curr = NONE;
            return None;
        }
        let v = node.value.as_ref()?;
        self.curr = self.list.forward(self.curr, 0);
        Some((k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn test_new_and_empty() {
        let list: SkipList<i32, &str> = SkipList::default();
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
        assert_eq!(list.level, 0);
        assert_eq!(list.arena.len(), 1);
    }

    #[test]
    fn test_random_level_bounds() {
        let mut rng = Rng::new(42);
        for _ in 0..1_000 {
            let lvl = rng.random_level();
            assert!((1..=MAX_LEVEL).contains(&lvl));
        }
    }

    #[test]
    fn test_insert_and_overwrite() {
        let mut list = SkipList::new();

        assert_eq!(list.insert(30, "trinta"), None);
        assert_eq!(list.insert(10, "dez"), None);
        assert_eq!(list.insert(20, "vinte"), None);
        assert_eq!(list.insert(40, "quarenta"), None);
        assert_eq!(list.len(), 4);

        assert_eq!(list.get(&10), Some(&"dez"));
        assert_eq!(list.get(&20), Some(&"vinte"));
        assert_eq!(list.get(&30), Some(&"trinta"));
        assert_eq!(list.get(&40), Some(&"quarenta"));
        assert_eq!(list.get(&25), None);
        assert!(list.contains_key(&30));
        assert!(!list.contains_key(&99));

        assert_eq!(list.insert(20, "VINTE_NOVO"), Some("vinte"));
        assert_eq!(list.len(), 4);
        assert_eq!(list.get(&20), Some(&"VINTE_NOVO"));
    }

    #[test]
    fn test_free_list_reuses_arena_slots() {
        let mut list = SkipList::with_seed(42);
        for i in 0..100_000 {
            list.insert(i, i);
            assert_eq!(list.remove(&i), Some(i));
        }
        assert!(list.is_empty());
        // Apenas o sentinela + 1 slot reaproveitado na arena
        assert_eq!(list.arena.len(), 2);
        assert_eq!(list.free_list.len(), 1);
    }

    #[test]
    fn test_borrow_str_lookup_and_remove() {
        let mut list = SkipList::new();
        list.insert("banana".to_string(), vec![1, 2]);
        list.insert("abacaxi".to_string(), vec![3]);
        list.insert("cereja".to_string(), vec![4, 5, 6]);

        assert_eq!(list.get("abacaxi"), Some(&vec![3]));
        assert!(list.contains_key("cereja"));
        assert_eq!(list.remove("banana"), Some(vec![1, 2]));
        assert_eq!(list.get("banana"), None);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_iter_and_range() {
        let mut list = SkipList::with_seed(123);
        for k in [50, 10, 40, 20, 30] {
            list.insert(k, k * 10);
        }

        let all: Vec<_> = list.iter().map(|(&k, &v)| (k, v)).collect();
        assert_eq!(
            all,
            vec![(10, 100), (20, 200), (30, 300), (40, 400), (50, 500)]
        );

        let closed: Vec<_> = list.range(20..=40).map(|(&k, _)| k).collect();
        assert_eq!(closed, vec![20, 30, 40]);

        let half_open: Vec<_> = list.range(20..40).map(|(&k, _)| k).collect();
        assert_eq!(half_open, vec![20, 30]);

        let unbounded_start: Vec<_> = list.range(..=25).map(|(&k, _)| k).collect();
        assert_eq!(unbounded_start, vec![10, 20]);
    }

    #[test]
    fn test_remove_elements() {
        let mut list = SkipList::with_seed(999);
        assert_eq!(list.remove(&10), None);

        for k in [10, 20, 30, 40, 50] {
            list.insert(k, format!("val_{k}"));
        }

        assert_eq!(list.remove(&25), None);
        assert_eq!(list.len(), 5);

        assert_eq!(list.remove(&30), Some("val_30".to_string()));
        assert_eq!(list.get(&30), None);
        assert_eq!(list.len(), 4);

        assert_eq!(list.remove(&10), Some("val_10".to_string()));
        assert_eq!(list.remove(&50), Some("val_50".to_string()));
        assert_eq!(list.len(), 2);

        assert_eq!(list.get(&20), Some(&"val_20".to_string()));
        assert_eq!(list.get(&40), Some(&"val_40".to_string()));

        assert_eq!(list.remove(&20), Some("val_20".to_string()));
        assert_eq!(list.remove(&40), Some("val_40".to_string()));
        assert!(list.is_empty());
        assert_eq!(list.level, 0);
    }

    #[test]
    fn test_differential_against_btreemap() {
        let mut list = SkipList::with_seed(777);
        let mut reference = BTreeMap::new();
        let mut state: u64 = 0xCAFE_BABE;

        for step in 0..500 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = (state % 120) as i32;

            if step % 3 == 0 {
                assert_eq!(list.remove(&key), reference.remove(&key));
            } else {
                let val = step;
                assert_eq!(list.insert(key, val), reference.insert(key, val));
            }

            assert_eq!(list.len(), reference.len());
            for probe in 0..120 {
                assert_eq!(list.get(&probe), reference.get(&probe));
            }
        }

        let got: Vec<_> = list.iter().collect();
        let expected: Vec<_> = reference.iter().collect();
        assert_eq!(got, expected);
    }
}
