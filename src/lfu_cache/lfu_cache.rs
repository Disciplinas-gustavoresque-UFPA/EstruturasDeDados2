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
