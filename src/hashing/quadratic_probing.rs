// Tabela Hash com Endereçamento Aberto (Sondagem Quadrática)
// Aluno: Andrielson Lopes Estumano

use std::fmt;

/// Trait simples para calcular o valor numérico de dispersão (sem std::collections).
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
        // Complemento de dois evita colisão sistemática entre k e -k
        u32::from_ne_bytes(self.to_ne_bytes()) as usize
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

/// Erro retornado na inserção preservando a chave e o valor originais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertError<K, V> {
    pub key: K,
    pub value: V,
    pub reason: &'static str,
}

impl<K, V> fmt::Display for InsertError<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.reason)
    }
}

impl<K: fmt::Debug, V: fmt::Debug> std::error::Error for InsertError<K, V> {}

/// Estratégia de sondagem quadrática.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeMode {
    /// h_j(k) = (h(k) + c1 * j + c2 * j^2) mod m
    Polynomial { c1: usize, c2: usize },
    /// h_j(k) = (h(k) + j * (j + 1) / 2) mod m (varre toda a tabela se m for potência de 2)
    Triangular,
}

/// Estado de cada posição da tabela: vazia, ocupada ou liberada após remoção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot<K, V> {
    Empty,
    Occupied { key: K, value: V },
    Deleted,
}

/// Tabela Hash com endereçamento aberto e sondagem quadrática.
#[derive(Debug, Clone)]
pub struct QuadraticProbingHashTable<K, V> {
    table: Vec<Slot<K, V>>,
    len: usize,
    tombstones: usize,
    mode: ProbeMode,
}

impl<K: Eq + HashKey, V> QuadraticProbingHashTable<K, V> {
    /// Cria uma tabela com sondagem polinomial: h_j(k) = (h(k) + c1 * j + c2 * j^2) mod m.
    pub fn new(capacity: usize, c1: usize, c2: usize) -> Self {
        assert!(
            capacity > 0,
            "A capacidade da tabela deve ser maior que zero"
        );
        assert!(c2 > 0, "A constante c2 deve ser diferente de zero");
        Self::with_mode(capacity, ProbeMode::Polynomial { c1, c2 })
    }

    /// Cria uma tabela com sondagem triangular (exige capacidade potência de 2 para varredura total).
    pub fn with_triangular_probing(capacity: usize) -> Self {
        assert!(
            capacity.is_power_of_two(),
            "A capacidade no modo triangular deve ser potência de 2"
        );
        Self::with_mode(capacity, ProbeMode::Triangular)
    }

    fn with_mode(capacity: usize, mode: ProbeMode) -> Self {
        let mut table = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            table.push(Slot::Empty);
        }
        Self {
            table,
            len: 0,
            tombstones: 0,
            mode,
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

    pub fn tombstones(&self) -> usize {
        self.tombstones
    }

    pub fn load_factor(&self) -> f64 {
        self.len as f64 / self.table.len() as f64
    }

    pub fn slots(&self) -> &[Slot<K, V>] {
        &self.table
    }

    fn probe_index_for(mode: ProbeMode, capacity: usize, base: usize, attempt: usize) -> usize {
        let offset = match mode {
            ProbeMode::Polynomial { c1, c2 } => c1
                .wrapping_mul(attempt)
                .wrapping_add(c2.wrapping_mul(attempt).wrapping_mul(attempt)),
            ProbeMode::Triangular => {
                if attempt & 1 == 0 {
                    (attempt / 2).wrapping_mul(attempt + 1)
                } else {
                    attempt.wrapping_mul(attempt.div_ceil(2))
                }
            }
        };
        base.wrapping_add(offset) % capacity
    }

    /// Insere ou atualiza um par (chave, valor). Em caso de falha, devolve os dados no erro.
    pub fn insert(&mut self, key: K, value: V) -> Result<Option<V>, InsertError<K, V>> {
        let m = self.table.len();
        let base = key.hash_value() % m;
        let mut first_deleted: Option<usize> = None;

        for j in 0..m {
            let idx = Self::probe_index_for(self.mode, m, base, j);
            match &mut self.table[idx] {
                Slot::Empty => {
                    let target = first_deleted.unwrap_or(idx);
                    if first_deleted.is_some() {
                        self.tombstones -= 1;
                    }
                    self.table[target] = Slot::Occupied { key, value };
                    self.len += 1;
                    return Ok(None);
                }
                Slot::Occupied { key: k, value: v } => {
                    if k == &key {
                        let old = std::mem::replace(v, value);
                        return Ok(Some(old));
                    }
                }
                Slot::Deleted => {
                    if first_deleted.is_none() {
                        first_deleted = Some(idx);
                    }
                }
            }
        }

        if let Some(target) = first_deleted {
            self.tombstones -= 1;
            self.table[target] = Slot::Occupied { key, value };
            self.len += 1;
            return Ok(None);
        }

        Err(InsertError {
            key,
            value,
            reason: "Tabela cheia ou sequência de sondagem esgotada",
        })
    }

    /// Busca o valor associado à chave.
    pub fn get(&self, key: &K) -> Option<&V> {
        let m = self.table.len();
        let base = key.hash_value() % m;

        for j in 0..m {
            let idx = Self::probe_index_for(self.mode, m, base, j);
            match &self.table[idx] {
                Slot::Empty => return None,
                Slot::Occupied { key: k, value } if k == key => return Some(value),
                Slot::Occupied { .. } | Slot::Deleted => {}
            }
        }

        None
    }

    /// Remove a chave marcando a posição como `Deleted` para preservar futuras buscas.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let m = self.table.len();
        let base = key.hash_value() % m;

        for j in 0..m {
            let idx = Self::probe_index_for(self.mode, m, base, j);
            match &self.table[idx] {
                Slot::Empty => return None,
                Slot::Occupied { key: k, .. } if k == key => {
                    let old = std::mem::replace(&mut self.table[idx], Slot::Deleted);
                    self.len -= 1;
                    self.tombstones += 1;
                    if let Slot::Occupied { value, .. } = old {
                        return Some(value);
                    }
                    return None;
                }
                Slot::Occupied { .. } | Slot::Deleted => {}
            }
        }

        None
    }

    /// Remove posições `Deleted` acumuladas reconstruindo a tabela com a mesma capacidade.
    pub fn compact(&mut self) -> Result<(), &'static str> {
        self.rehash(self.table.len())
    }

    /// Redimensiona e reconstrói a tabela descartando posições `Deleted` (operação atômica).
    pub fn rehash(&mut self, new_capacity: usize) -> Result<(), &'static str> {
        if new_capacity == 0 {
            return Err("A nova capacidade deve ser maior que zero");
        }
        if new_capacity < self.len {
            return Err("A nova capacidade é menor que a quantidade de elementos");
        }
        if matches!(self.mode, ProbeMode::Triangular) && !new_capacity.is_power_of_two() {
            return Err("O modo triangular exige capacidade potência de 2");
        }

        // Valida antes se todas as chaves cabem na nova configuração sem modificar a tabela atual
        let mut occupied = vec![false; new_capacity];
        for slot in &self.table {
            if let Slot::Occupied { key, .. } = slot {
                let base = key.hash_value() % new_capacity;
                let mut placed = false;
                for j in 0..new_capacity {
                    let idx = Self::probe_index_for(self.mode, new_capacity, base, j);
                    if !occupied[idx] {
                        occupied[idx] = true;
                        placed = true;
                        break;
                    }
                }
                if !placed {
                    return Err("Sequência de sondagem insuficiente para a nova capacidade");
                }
            }
        }

        let mut new_table = Vec::with_capacity(new_capacity);
        for _ in 0..new_capacity {
            new_table.push(Slot::Empty);
        }

        let old_table = std::mem::replace(&mut self.table, new_table);
        self.len = 0;
        self.tombstones = 0;

        for slot in old_table {
            if let Slot::Occupied { key, value } = slot {
                let _ = self.insert(key, value);
            }
        }

        Ok(())
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Display for QuadraticProbingHashTable<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, slot) in self.table.iter().enumerate() {
            match slot {
                Slot::Empty => writeln!(f, "[{i:2}] vazio")?,
                Slot::Deleted => writeln!(f, "[{i:2}] liberado")?,
                Slot::Occupied { key, value } => writeln!(f, "[{i:2}] ({key:?}: {value:?})")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_slide_example_positions() {
        // Exemplo dos slides: m = 11, c1 = 1, c2 = 3, chaves {10, 22, 31, 4, 15, 28, 59}
        let mut ht = QuadraticProbingHashTable::new(11, 1, 3);
        let keys = [10, 22, 31, 4, 15, 28, 59];

        for k in keys {
            assert_eq!(ht.insert(k, k), Ok(None));
        }

        assert_eq!(ht.len(), 7);
        assert_eq!(ht.slots()[0], Slot::Occupied { key: 22, value: 22 });
        assert_eq!(ht.slots()[4], Slot::Occupied { key: 4, value: 4 });
        assert_eq!(ht.slots()[6], Slot::Occupied { key: 28, value: 28 });
        assert_eq!(ht.slots()[7], Slot::Occupied { key: 59, value: 59 });
        assert_eq!(ht.slots()[8], Slot::Occupied { key: 15, value: 15 });
        assert_eq!(ht.slots()[9], Slot::Occupied { key: 31, value: 31 });
        assert_eq!(ht.slots()[10], Slot::Occupied { key: 10, value: 10 });
    }

    #[test]
    fn test_triangular_probing_visits_entire_table() {
        let mut ht = QuadraticProbingHashTable::with_triangular_probing(16);

        // Todas as 16 chaves colidem no endereço base 0 (múltiplos de 16)
        for i in 0..16 {
            let key = i * 16;
            assert_eq!(ht.insert(key, i), Ok(None));
        }

        assert_eq!(ht.len(), 16);
        for i in 0..16 {
            assert_eq!(ht.get(&(i * 16)), Some(&i));
        }
    }

    #[test]
    fn test_insert_error_preserves_key_and_value() {
        let mut ht = QuadraticProbingHashTable::with_triangular_probing(4);
        for i in 0..4 {
            ht.insert(i, format!("valor-{i}")).unwrap();
        }

        let err = ht.insert(99, String::from("preservado")).unwrap_err();
        assert_eq!(err.key, 99);
        assert_eq!(err.value, "preservado");
        assert_eq!(ht.len(), 4);
    }

    #[test]
    fn test_negative_i32_keys_distribution_and_lookup() {
        assert_ne!((-5_i32).hash_value(), 5_i32.hash_value());
        assert_ne!(i32::MIN.hash_value(), i32::MAX.hash_value());

        let mut ht = QuadraticProbingHashTable::with_triangular_probing(32);
        let keys = [-1, 1, -5, 5, -42, 42, i32::MIN, i32::MAX, 0];

        for k in keys {
            assert_eq!(ht.insert(k, k.wrapping_mul(2)), Ok(None));
        }
        for k in keys {
            assert_eq!(ht.get(&k), Some(&k.wrapping_mul(2)));
        }
        assert_eq!(ht.remove(&-42), Some(-84));
        assert_eq!(ht.get(&-42), None);
        assert_eq!(ht.get(&42), Some(&84));
    }

    #[test]
    fn test_remove_base_and_middle_preserves_chain() {
        let mut ht = QuadraticProbingHashTable::new(11, 1, 3);
        ht.insert(4, "base").unwrap();
        ht.insert(15, "meio").unwrap();
        ht.insert(59, "fim").unwrap();

        // Remove o primeiro elemento (posição base 4)
        assert_eq!(ht.remove(&4), Some("base"));
        assert_eq!(ht.get(&4), None);
        assert_eq!(ht.get(&15), Some(&"meio"));
        assert_eq!(ht.get(&59), Some(&"fim"));
        assert_eq!(ht.tombstones(), 1);

        // Remove elemento intermediário (15) e garante que 59 segue acessível
        assert_eq!(ht.remove(&15), Some("meio"));
        assert_eq!(ht.get(&59), Some(&"fim"));
        assert_eq!(ht.tombstones(), 2);

        // Reutiliza o primeiro slot liberado (posição 4) sem duplicar chave existente
        assert_eq!(ht.insert(59, "atualizado"), Ok(Some("fim")));
        assert_eq!(ht.len(), 1);
        assert_eq!(ht.insert(26, "novo"), Ok(None));
        assert_eq!(
            ht.slots()[4],
            Slot::Occupied {
                key: 26,
                value: "novo"
            }
        );
        assert_eq!(ht.tombstones(), 1);
    }

    #[test]
    fn test_tombstone_saturation_compact_and_rehash() {
        let mut ht = QuadraticProbingHashTable::with_triangular_probing(8);

        // Satura a tabela com inserções e remoções sucessivas
        for round in 0..20 {
            let k = round * 8;
            ht.insert(k, round).unwrap();
            ht.remove(&k).unwrap();
        }

        assert_eq!(ht.len(), 0);
        assert!(ht.tombstones() > 0);

        ht.insert(10, 100).unwrap();
        ht.insert(18, 180).unwrap();

        ht.compact().unwrap();
        assert_eq!(ht.tombstones(), 0);
        assert_eq!(ht.get(&10), Some(&100));
        assert_eq!(ht.get(&18), Some(&180));

        // Redimensionamento para 16 posições
        ht.rehash(16).unwrap();
        assert_eq!(ht.capacity(), 16);
        assert_eq!(ht.get(&10), Some(&100));
        assert_eq!(ht.get(&18), Some(&180));

        // Rehash inválido não altera a tabela atual
        assert!(ht.rehash(1).is_err());
        assert_eq!(ht.capacity(), 16);
        assert_eq!(ht.len(), 2);
    }

    #[test]
    fn test_differential_against_std_hashmap() {
        let mut ht = QuadraticProbingHashTable::with_triangular_probing(64);
        let mut reference: HashMap<i32, i32> = HashMap::new();
        let mut seed: u64 = 0x5EED_CAFE_1234_5678;

        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };

        for step in 0..600 {
            let key = (next_u64() % 80) as i32 - 40;
            let val = (step as i32) * 3 - 50;
            let op = next_u64() % 10;

            match op {
                0..=3 => {
                    if ht.len() < ht.capacity() || reference.contains_key(&key) {
                        let expected = reference.insert(key, val);
                        assert_eq!(ht.insert(key, val), Ok(expected));
                    } else {
                        let err = ht.insert(key, val).unwrap_err();
                        assert_eq!(err.key, key);
                        assert_eq!(err.value, val);
                    }
                }
                4..=6 => {
                    assert_eq!(ht.get(&key), reference.get(&key));
                }
                7..=8 => {
                    assert_eq!(ht.remove(&key), reference.remove(&key));
                }
                _ => {
                    ht.compact().unwrap();
                    assert_eq!(ht.tombstones(), 0);
                }
            }

            assert_eq!(ht.len(), reference.len());
        }

        for (k, v) in &reference {
            assert_eq!(ht.get(k), Some(v));
        }
    }
}
