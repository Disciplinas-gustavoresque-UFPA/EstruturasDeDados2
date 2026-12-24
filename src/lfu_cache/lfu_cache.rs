use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

// armazena os metadados de cada entrada na cache
struct Entry<V> {
    valor: V,
    frequencia: usize,
    ordem: usize,
}

// estrutura de dados LFU Cache com desempate por LRU/FIFO
pub struct LfuCache<K, V> {
    capacidade: usize,
    dados: HashMap<K, Entry<V>>,
    // ordena as chaves por (frequencia, ordem) para remover sempre o menor
    indices: BTreeMap<(usize, usize), K>,
    contador: usize,
}

impl<K, V> LfuCache<K, V>
where
    K: Eq + Hash + Clone,
{
    // cria uma nova LfuCache com a capacidade maxima especificada
    pub fn new(capacidade: usize) -> Self {
        assert!(capacidade > 0, "A capacidade deve ser maior que zero");

        LfuCache {
            capacidade,
            dados: HashMap::with_capacity(capacidade),
            indices: BTreeMap::new(),
            contador: 0,
        }
    }

    // retorna a capacidade maxima da cache
    pub fn capacity(&self) -> usize {
        self.capacidade
    }

    // retorna a quantidade atual de itens armazenados
    pub fn len(&self) -> usize {
        self.dados.len()
    }

    // verifica se a cache esta vazia
    pub fn is_empty(&self) -> bool {
        self.dados.is_empty()
    }

    // remove todos os elementos da cache sem alterar sua capacidade
    pub fn clear(&mut self) {
        self.dados.clear();
        self.indices.clear();
        self.contador = 0;
    }

    // retorna uma referencia ao valor associado a chave e incrementa freq
    pub fn get(&mut self, chave: &K) -> Option<&V> {
        let entry = self.dados.get_mut(chave)?;

        // remove o indice antigo no BTreeMap antes de atualizar frequencia e ordem
        self.indices.remove(&(entry.frequencia, entry.ordem));
        entry.frequencia += 1;
        entry.ordem = self.contador;
        self.contador += 1;

        self.indices
            .insert((entry.frequencia, entry.ordem), chave.clone());

        Some(&entry.valor)
    }

    // insere ou atualiza um par chave-valor na cache; se a cache tiver cheia, remove o item menos frequentemente usado
    pub fn put(&mut self, chave: K, valor: V) {
        // caso 1: a chave ja existe, atualiza o valor e incrementa a frequencia
        if let Some(entry) = self.dados.get_mut(&chave) {
            self.indices.remove(&(entry.frequencia, entry.ordem));
            entry.valor = valor;
            entry.frequencia += 1;
            entry.ordem = self.contador;
            self.contador += 1;
            self.indices.insert((entry.frequencia, entry.ordem), chave);
            return;
        }

        // caso 2: chave nova e cache cheia -> remove o menor (frequencia, ordem)
        if self.dados.len() == self.capacidade {
            if let Some((_, chave_removida)) = self.indices.pop_first() {
                self.dados.remove(&chave_removida);
            }
        }

        // insere a nova entrada com frequencia inicial 1
        let ordem = self.contador;
        self.contador += 1;
        self.indices.insert((1, ordem), chave.clone());
        self.dados.insert(
            chave,
            Entry {
                valor,
                frequencia: 1,
                ordem,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estado_inicial() {
        let mut cache: LfuCache<&str, i32> = LfuCache::new(3);
        assert_eq!(cache.capacity(), 3);
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&"a"), None);
    }

    #[test]
    fn test_put_get_e_atualizacao() {
        let mut cache = LfuCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);

        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&"a"), Some(&1));

        // atualiza o valor de a e incrementa sua frequencia de novo
        cache.put("a", 10);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&"a"), Some(&10));
        assert_eq!(cache.get(&"b"), Some(&2));
    }

    #[test]
    fn test_eviction_menor_frequencia() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "um");
        cache.put(2, "dois");

        // acessa a chave 1 para ela ficar com frequencia maior que a chave 2
        assert_eq!(cache.get(&1), Some(&"um"));

        // ao inserir 3 a chave 2 (menor frequencia) deve ser removida
        cache.put(3, "tres");
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&2), None);
        assert_eq!(cache.get(&1), Some(&"um"));
        assert_eq!(cache.get(&3), Some(&"tres"));
    }

    #[test]
    fn test_eviction_desempate_lru() {
        let mut cache = LfuCache::new(2);
        cache.put(1, "um");
        cache.put(2, "dois");

        // ambas tem frequencia 2 mas a chave 1 foi acessada antes (mais antiga)
        assert_eq!(cache.get(&1), Some(&"um"));
        assert_eq!(cache.get(&2), Some(&"dois"));

        // no empate de frequencia a chave 1 deve ser removida (lru/fifo)
        cache.put(3, "tres");
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some(&"dois"));
        assert_eq!(cache.get(&3), Some(&"tres"));
    }

    #[test]
    fn test_clear() {
        let mut cache = LfuCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);

        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.capacity(), 2);
        assert_eq!(cache.get(&"a"), None);

        // deve continuar funcionando normalmente depois do clear
        cache.put("c", 3);
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    #[should_panic(expected = "A capacidade deve ser maior que zero")]
    fn test_capacidade_zero_panic() {
        let _cache: LfuCache<i32, i32> = LfuCache::new(0);
    }
}
