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
}
