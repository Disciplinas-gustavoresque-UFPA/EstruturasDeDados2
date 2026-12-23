// Tabela Hash com Encadeamento Interior (Zona Base + Zona de Colisões)
// Aluno: Andrielson Lopes Estumano

use std::fmt;

/// Trait simples para calcular o valor numérico de dispersão.
pub trait HashKey {
    fn hash_value(&self) -> usize;
}

impl HashKey for usize {
    fn hash_value(&self) -> usize {
        *self
    }
}

impl HashKey for i32 {
    fn hash_value(&self) -> usize {
        self.unsigned_abs() as usize
    }
}

impl HashKey for String {
    fn hash_value(&self) -> usize {
        self.as_str().hash_value()
    }
}

impl HashKey for &str {
    fn hash_value(&self) -> usize {
        let mut hash: usize = 0;
        for byte in self.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(usize::from(byte));
        }
        hash
    }
}

/// Estado de cada posição da tabela: vazio, ocupado ou liberado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot<K, V> {
    Empty,
    Occupied {
        key: K,
        value: V,
        next: Option<usize>,
    },
    Deleted {
        next: Option<usize>,
    },
}

/// Tabela Hash com encadeamento interior dividida em zona base (p) e zona de colisões (s).
#[derive(Debug, Clone)]
pub struct InteriorChainingHashTable<K, V> {
    table: Vec<Slot<K, V>>,
    base_size: usize,
    len: usize,
}

impl<K: Eq + HashKey, V> InteriorChainingHashTable<K, V> {
    /// Cria uma tabela de tamanho m = base_size (p) + collision_size (s).
    pub fn new(base_size: usize, collision_size: usize) -> Self {
        assert!(
            base_size > 0,
            "A zona de endereços-base deve ser maior que zero"
        );
        let total = base_size + collision_size;
        let mut table = Vec::with_capacity(total);
        for _ in 0..total {
            table.push(Slot::Empty);
        }
        Self {
            table,
            base_size,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.table.len()
    }

    pub fn base_size(&self) -> usize {
        self.base_size
    }

    pub fn slots(&self) -> &[Slot<K, V>] {
        &self.table
    }

    // Função hash pelo método da divisão: h(k) = k mod p
    fn hash(&self, key: &K) -> usize {
        key.hash_value() % self.base_size
    }

    /// Insere ou atualiza um par (chave, valor). Retorna erro em caso de overflow na zona de colisões.
    pub fn insert(&mut self, key: K, value: V) -> Result<Option<V>, &'static str> {
        let base = self.hash(&key);

        if matches!(self.table[base], Slot::Empty) {
            self.table[base] = Slot::Occupied {
                key,
                value,
                next: None,
            };
            self.len += 1;
            return Ok(None);
        }

        // Percorre a cadeia para atualizar se já existir, ou guarda o primeiro slot liberado
        let mut current = Some(base);
        let mut last = base;
        let mut first_deleted: Option<usize> = None;

        while let Some(idx) = current {
            last = idx;
            match &mut self.table[idx] {
                Slot::Occupied {
                    key: k,
                    value: v,
                    next,
                } => {
                    if k == &key {
                        let old = std::mem::replace(v, value);
                        return Ok(Some(old));
                    }
                    current = *next;
                }
                Slot::Deleted { next } => {
                    if first_deleted.is_none() {
                        first_deleted = Some(idx);
                    }
                    current = *next;
                }
                Slot::Empty => break,
            }
        }

        // Reutiliza posição liberada na própria cadeia, se houver
        if let Some(reuse_idx) = first_deleted {
            let next = match self.table[reuse_idx] {
                Slot::Deleted { next } => next,
                _ => None,
            };
            self.table[reuse_idx] = Slot::Occupied { key, value, next };
            self.len += 1;
            return Ok(None);
        }

        // Aloca uma posição vazia na zona de colisões (índices base_size..m)
        let free_idx = self.table[self.base_size..]
            .iter()
            .position(|slot| matches!(slot, Slot::Empty))
            .map(|offset| self.base_size + offset)
            .ok_or("Zona de colisões cheia (overflow)")?;

        self.table[free_idx] = Slot::Occupied {
            key,
            value,
            next: None,
        };

        match &mut self.table[last] {
            Slot::Occupied { next, .. } | Slot::Deleted { next } => *next = Some(free_idx),
            Slot::Empty => {}
        }

        self.len += 1;
        Ok(None)
    }

    /// Busca o valor associado à chave.
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut current = Some(self.hash(key));

        while let Some(idx) = current {
            match &self.table[idx] {
                Slot::Empty => return None,
                Slot::Occupied {
                    key: k,
                    value,
                    next,
                } => {
                    if k == key {
                        return Some(value);
                    }
                    current = *next;
                }
                Slot::Deleted { next } => current = *next,
            }
        }

        None
    }

    /// Remove a chave marcando a posição como liberada para preservar o encadeamento.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let mut current = Some(self.hash(key));

        while let Some(idx) = current {
            match &self.table[idx] {
                Slot::Empty => return None,
                Slot::Occupied { key: k, next, .. } => {
                    if k == key {
                        let next_idx = *next;
                        let old = std::mem::replace(
                            &mut self.table[idx],
                            Slot::Deleted { next: next_idx },
                        );
                        self.len -= 1;
                        if let Slot::Occupied { value, .. } = old {
                            return Some(value);
                        }
                        return None;
                    }
                    current = *next;
                }
                Slot::Deleted { next } => current = *next,
            }
        }

        None
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Display for InteriorChainingHashTable<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, slot) in self.table.iter().enumerate() {
            let zone = if i < self.base_size { "BASE" } else { "COL " };
            match slot {
                Slot::Empty => writeln!(f, "[{i:2} | {zone}] vazio")?,
                Slot::Deleted { next } => writeln!(f, "[{i:2} | {zone}] liberado -> {next:?}")?,
                Slot::Occupied { key, value, next } => {
                    writeln!(f, "[{i:2} | {zone}] ({key:?}: {value:?}) -> {next:?}")?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slide_example_zones() {
        // Exemplo dos slides: m = 7 (p = 4, s = 3), h(x) = x mod 4
        let mut ht = InteriorChainingHashTable::new(4, 3);
        let keys = [48, 3, 80, 31, 20];

        for k in keys {
            assert_eq!(ht.insert(k, k * 10), Ok(None));
        }

        assert_eq!(ht.len(), 5);
        for k in keys {
            assert_eq!(ht.get(&k), Some(&(k * 10)));
        }

        // Zona de colisões (3 posições) agora está cheia: nova colisão em 0 gera overflow
        assert!(ht.insert(12, 120).is_err());

        // Mas posições vazias na zona base (1 e 2) ainda aceitam inserção
        assert_eq!(ht.insert(5, 50), Ok(None));
        assert_eq!(ht.get(&5), Some(&50));
    }

    #[test]
    fn test_remove_preserves_chain_and_reuses_slot() {
        let mut ht = InteriorChainingHashTable::new(4, 3);
        ht.insert(48, "a").unwrap();
        ht.insert(80, "b").unwrap();
        ht.insert(20, "c").unwrap();

        // Remove elemento intermediário da cadeia (80)
        assert_eq!(ht.remove(&80), Some("b"));
        assert_eq!(ht.get(&80), None);
        // Elemento seguinte (20) continua acessível
        assert_eq!(ht.get(&20), Some(&"c"));

        // Nova inserção na mesma cadeia reutiliza o slot liberado sem consumir a zona de colisões
        assert_eq!(ht.insert(16, "d"), Ok(None));
        assert_eq!(ht.get(&16), Some(&"d"));
        assert_eq!(ht.get(&20), Some(&"c"));
    }

    #[test]
    fn test_update_existing_key() {
        let mut ht = InteriorChainingHashTable::new(5, 3);
        assert_eq!(ht.insert("ufpa", 1), Ok(None));
        assert_eq!(ht.insert("ufpa", 2), Ok(Some(1)));
        assert_eq!(ht.len(), 1);
        assert_eq!(ht.get(&"ufpa"), Some(&2));
    }

    #[test]
    fn test_display_table() {
        let mut ht = InteriorChainingHashTable::new(2, 1);
        ht.insert(2, 20).unwrap();
        ht.insert(4, 40).unwrap();
        let output = format!("{ht}");
        assert!(output.contains("BASE"));
        assert!(output.contains("COL "));
    }
}
