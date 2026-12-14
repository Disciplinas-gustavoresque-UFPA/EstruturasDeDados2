//! Skip List probabilística baseada em Arena Allocation.

const MAX_LEVEL: usize = 16;

/// Gerador pseudoaleatório leve (Xorshift64) para sorteio de níveis.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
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
        // Verifica o bit menos significativo (50% de chance de ser 1)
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
pub struct SkipList<K, V> {
    arena: Vec<Node<K, V>>,
    /// Maior nível atualmente ocupado na lista (1-based para contagem, 0 quando vazia).
    level: usize,
    len: usize,
    rng: Rng,
}

impl<K: Ord, V> SkipList<K, V> {
    /// Cria uma Skip List vazia contendo apenas o nó sentinela no índice `0`.
    pub fn new() -> Self {
        Self::with_seed(0x2545_F491_4F6C_DD1D)
    }

    /// Cria uma Skip List com semente explícita para testes determinísticos.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            arena: vec![Node::sentinel()],
            level: 0,
            len: 0,
            rng: Rng::new(seed),
        }
    }

    /// Retorna a quantidade de pares chave-valor armazenados.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a lista não contiver elementos.
    pub fn is_empty(&self) -> bool {
        self.len == 0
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

    #[test]
    fn test_new_and_empty() {
        let list: SkipList<i32, &str> = SkipList::new();
        assert_eq!(list.len(), 0);
        assert!(list.is_empty());
        assert_eq!(list.level, 0);
        assert_eq!(list.arena.len(), 1); // apenas o sentinela
    }

    #[test]
    fn test_random_level_bounds() {
        let mut rng = Rng::new(42);
        for _ in 0..1_000 {
            let lvl = rng.random_level();
            assert!((1..=MAX_LEVEL).contains(&lvl));
        }
    }
}