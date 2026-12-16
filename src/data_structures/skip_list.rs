//! Skip List probabilística baseada em Arena Allocation (`Vec<Node<K, V>>`).

const MAX_LEVEL: usize = 16;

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

    /// Sorteia uma altura entre `1` e `MAX_LEVEL` com probabilidade p = 0.5 por nível.
    fn random_level(&mut self) -> usize {
        let mut level = 1;
        while level < MAX_LEVEL && (self.next_u64() & 1) == 1 {
            level += 1;
        }
        level
    }
}

struct Node<K, V> {
    key: Option<K>,
    value: Option<V>,
    /// `forward[lvl]` guarda o índice na arena do próximo nó no nível `lvl`.
    forward: Vec<Option<usize>>,
}

impl<K, V> Node<K, V> {
    fn sentinel() -> Self {
        Self {
            key: None,
            value: None,
            forward: vec![None; MAX_LEVEL],
        }
    }

    fn new(key: K, value: V, level: usize) -> Self {
        Self {
            key: Some(key),
            value: Some(value),
            forward: vec![None; level],
        }
    }
}

/// Skip List ordenada de chave-valor com busca, inserção e remoção em $O(\log n)$ esperado.
///
/// # Arquitetura interna
/// - Utiliza **Arena Allocation** (`Vec<Node<K, V>>`) indexada por `usize` para evitar
///   ponteiros crus (`unsafe`) ou contagem de referência (`Rc<RefCell<_>>`).
/// - O índice `0` é reservado para o nó sentinela (*header*) com `MAX_LEVEL` camadas.
/// - Na remoção, o slot tem seus dados liberados via `.take()` sem deslocar o vetor,
///   preservando a validade de todos os índices armazenados em $O(\log n)$.
pub struct SkipList<K, V> {
    arena: Vec<Node<K, V>>,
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
            arena: vec![Node::sentinel()],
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

    /// Percorre a lista do nível mais alto até o nível `0`, retornando:
    /// - `update`: vetor onde `update[lvl]` é o índice do último nó com chave `< target` no nível `lvl`.
    /// - `candidate`: índice do primeiro nó no nível `0` com chave `>= target` (se existir).
    fn find_predecessors(&self, target: &K) -> ([usize; MAX_LEVEL], Option<usize>) {
        let mut update = [0; MAX_LEVEL];
        let mut curr = 0;

        for lvl in (0..self.level).rev() {
            while let Some(next_idx) = self.arena[curr].forward[lvl] {
                let next_key = self.arena[next_idx]
                    .key
                    .as_ref()
                    .expect("nós não-sentinela sempre possuem chave");

                if next_key < target {
                    curr = next_idx;
                } else {
                    break;
                }
            }
            update[lvl] = curr;
        }

        let candidate = self.arena[curr].forward[0];
        (update, candidate)
    }

    /// Retorna uma referência ao valor associado à `key`, ou `None` se não existir.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn get(&self, key: &K) -> Option<&V> {
        if self.is_empty() {
            return None;
        }

        let (_, candidate) = self.find_predecessors(key);
        if let Some(idx) = candidate
            && self.arena[idx].key.as_ref() == Some(key)
        {
            return self.arena[idx].value.as_ref();
        }
        None
    }

    /// Retorna `true` se a `key` estiver presente na Skip List.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Insere um par chave-valor na Skip List.
    ///
    /// Se a chave já estiver presente, substitui o valor existente e retorna `Some(valor_antigo)`.
    /// Caso contrário, insere o novo nó com altura probabilística e retorna `None`.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    /// - Espaço esperado: $O(1)$ amortizado por nó
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (mut update, candidate) = self.find_predecessors(&key);

        if let Some(idx) = candidate
            && self.arena[idx].key.as_ref() == Some(&key)
        {
            return self.arena[idx].value.replace(value);
        }

        let new_level = self.rng.random_level();

        if new_level > self.level {
            for pred in update.iter_mut().take(new_level).skip(self.level) {
                *pred = 0;
            }
            self.level = new_level;
        }

        let new_idx = self.arena.len();
        self.arena.push(Node::new(key, value, new_level));

        for (lvl, &pred_idx) in update.iter().enumerate().take(new_level) {
            self.arena[new_idx].forward[lvl] = self.arena[pred_idx].forward[lvl];
            self.arena[pred_idx].forward[lvl] = Some(new_idx);
        }

        self.len += 1;
        None
    }

    /// Remove a `key` da Skip List e retorna o valor associado, ou `None` se não existir.
    ///
    /// # Complexidade
    /// - Tempo esperado: $O(\log n)$ (pior caso $O(n)$)
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if self.is_empty() {
            return None;
        }

        let (update, candidate) = self.find_predecessors(key);
        let target_idx = candidate?;

        if self.arena[target_idx].key.as_ref() != Some(key) {
            return None;
        }

        for (lvl, &pred_idx) in update.iter().enumerate().take(self.level) {
            if self.arena[pred_idx].forward[lvl] != Some(target_idx) {
                break;
            }
            self.arena[pred_idx].forward[lvl] = self.arena[target_idx].forward[lvl];
        }

        self.arena[target_idx].key.take();
        self.arena[target_idx].forward.clear();
        let removed_value = self.arena[target_idx].value.take();

        while self.level > 0 && self.arena[0].forward[self.level - 1].is_none() {
            self.level -= 1;
        }

        self.len -= 1;
        removed_value
    }
}

impl<K: Ord, V> Default for SkipList<K, V> {
    fn default() -> Self {
        Self::new()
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
    fn test_insert_preserves_sorted_order_on_base_level() {
        let mut list = SkipList::with_seed(12345);
        let keys = [50, 12, 87, 3, 41, 99, 18, 64, 7, 29];

        for &k in &keys {
            list.insert(k, k * 10);
        }

        let mut collected = Vec::new();
        let mut curr = list.arena[0].forward[0];
        while let Some(idx) = curr {
            let k = list.arena[idx].key.unwrap();
            let v = list.arena[idx].value.unwrap();
            assert_eq!(v, k * 10);
            collected.push(k);
            curr = list.arena[idx].forward[0];
        }

        let mut expected = keys.to_vec();
        expected.sort_unstable();
        assert_eq!(collected, expected);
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
    fn test_non_copy_string_keys_and_values() {
        let mut list = SkipList::new();
        list.insert("banana".to_string(), vec![1, 2]);
        list.insert("abacaxi".to_string(), vec![3]);
        list.insert("cereja".to_string(), vec![4, 5, 6]);

        assert_eq!(list.get(&"abacaxi".to_string()), Some(&vec![3]));
        assert_eq!(list.remove(&"banana".to_string()), Some(vec![1, 2]));
        assert_eq!(list.len(), 2);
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
    }
}
