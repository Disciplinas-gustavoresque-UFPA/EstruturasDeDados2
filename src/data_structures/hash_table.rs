//! Tabela hash com endereçamento aberto (sondagem linear).
//!
//! Os pares ficam no próprio vetor. Em caso de colisão, a chave vai para a
//! próxima posição livre. Remoções deixam uma marca (`Removido`) para não
//! interromper a busca de chaves que vieram depois. Quando a ocupação passa
//! de 70%, a tabela é reconstruída: cresce se precisar e descarta as marcas.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Capacidade inicial da tabela.
const CAPACIDADE_INICIAL: usize = 8;

/// Fração máxima de posições não vazias (ocupadas + removidas) antes de reconstruir.
const FATOR_CARGA_MAXIMO: f64 = 0.7;

/// Cada posição (slot) da tabela pode estar vazia, removida ou ocupada.
enum Slot<K, V> {
    Vazio,
    Removido,
    Ocupado(K, V),
}

/// Tabela hash que resolve colisões procurando a próxima posição livre no próprio vetor.
pub struct TabelaHash<K, V> {
    slots: Vec<Slot<K, V>>,
    tamanho: usize,   // pares guardados
    removidos: usize, // posições marcadas como Removido
}

impl<K: Hash + Eq, V> Default for TabelaHash<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V> TabelaHash<K, V> {
    /// Cria uma tabela vazia.
    pub fn new() -> Self {
        Self::com_capacidade(CAPACIDADE_INICIAL)
    }

    /// Cria uma tabela vazia com a capacidade informada (mínimo 1).
    pub fn com_capacidade(capacidade: usize) -> Self {
        TabelaHash {
            slots: Self::slots_vazios(capacidade.max(1)),
            tamanho: 0,
            removidos: 0,
        }
    }

    /// Quantidade de pares armazenados.
    pub fn len(&self) -> usize {
        self.tamanho
    }

    /// Retorna `true` se a tabela não tem nenhum par.
    pub fn is_empty(&self) -> bool {
        self.tamanho == 0
    }

    /// Número total de posições do vetor interno.
    pub fn capacidade(&self) -> usize {
        self.slots.len()
    }

    /// Insere um par. Se a chave já existia, troca o valor e devolve o antigo.
    pub fn insert(&mut self, chave: K, valor: V) -> Option<V> {
        if let Some(atual) = self.get_mut(&chave) {
            return Some(std::mem::replace(atual, valor));
        }

        // Reconstrói antes de passar do fator de carga (evita agrupamento e
        // garante que sempre exista uma posição Vazio para a busca parar).
        let nao_vazios = self.tamanho + self.removidos + 1;
        if nao_vazios as f64 > FATOR_CARGA_MAXIMO * self.capacidade() as f64 {
            self.reconstruir();
        }

        // A chave não existe: usa a primeira posição Vazio ou Removido.
        let idx = self
            .sondagem(&chave)
            .find(|&i| !matches!(self.slots[i], Slot::Ocupado(..)))
            .expect("o fator de carga garante uma posição livre");
        if matches!(self.slots[idx], Slot::Removido) {
            self.removidos -= 1;
        }
        self.slots[idx] = Slot::Ocupado(chave, valor);
        self.tamanho += 1;
        None
    }

    /// Busca o valor associado à chave.
    pub fn get(&self, chave: &K) -> Option<&V> {
        let idx = self.posicao(chave)?;
        match &self.slots[idx] {
            Slot::Ocupado(_, v) => Some(v),
            _ => None,
        }
    }

    /// Retorna `true` se a chave está na tabela.
    pub fn contains_key(&self, chave: &K) -> bool {
        self.posicao(chave).is_some()
    }

    /// Remove a chave e devolve o seu valor, deixando a marca `Removido`.
    pub fn remove(&mut self, chave: &K) -> Option<V> {
        let idx = self.posicao(chave)?;
        match std::mem::replace(&mut self.slots[idx], Slot::Removido) {
            Slot::Ocupado(_, valor) => {
                self.tamanho -= 1;
                self.removidos += 1;
                Some(valor)
            }
            _ => unreachable!("posicao só devolve slots ocupados"),
        }
    }

    fn slots_vazios(capacidade: usize) -> Vec<Slot<K, V>> {
        (0..capacidade).map(|_| Slot::Vazio).collect()
    }

    /// Calcula a posição inicial da chave: hash(chave) mod capacidade.
    fn indice_inicial(&self, chave: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        chave.hash(&mut hasher);
        (hasher.finish() % self.slots.len() as u64) as usize
    }

    /// Posições visitadas pela sondagem linear, a partir do índice inicial.
    /// Avança de 1 em 1 e volta ao início com uma comparação, sem usar `%` a cada passo.
    fn sondagem(&self, chave: &K) -> impl Iterator<Item = usize> + use<K, V> {
        let cap = self.slots.len();
        let mut idx = self.indice_inicial(chave);
        (0..cap).map(move |_| {
            let atual = idx;
            idx += 1;
            if idx == cap {
                idx = 0;
            }
            atual
        })
    }

    /// Índice do slot que guarda a chave, se ela existir.
    fn posicao(&self, chave: &K) -> Option<usize> {
        for idx in self.sondagem(chave) {
            match &self.slots[idx] {
                Slot::Vazio => return None, // achou buraco: a chave não existe
                Slot::Ocupado(k, _) if k == chave => return Some(idx),
                Slot::Removido | Slot::Ocupado(..) => {}
            }
        }
        None
    }

    fn get_mut(&mut self, chave: &K) -> Option<&mut V> {
        let idx = self.posicao(chave)?;
        match &mut self.slots[idx] {
            Slot::Ocupado(_, v) => Some(v),
            _ => None,
        }
    }

    /// Reinsere todos os pares numa tabela nova, descartando as marcas `Removido`.
    /// Dobra a capacidade só se os pares ativos ocuparem mais da metade do limite.
    fn reconstruir(&mut self) {
        let mut nova_capacidade = self.capacidade();
        if (self.tamanho + 1) as f64 > FATOR_CARGA_MAXIMO * nova_capacidade as f64 / 2.0 {
            nova_capacidade *= 2;
        }

        let antigos = std::mem::replace(&mut self.slots, Self::slots_vazios(nova_capacidade));
        self.removidos = 0;
        for slot in antigos {
            if let Slot::Ocupado(k, v) = slot {
                let idx = self
                    .sondagem(&k)
                    .find(|&i| matches!(self.slots[i], Slot::Vazio))
                    .expect("a tabela nova tem espaço livre");
                self.slots[idx] = Slot::Ocupado(k, v);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tabela_nova_esta_vazia() {
        let t: TabelaHash<&str, i32> = TabelaHash::new();
        assert!(t.is_empty());
        assert_eq!(t.get(&"a"), None);
    }

    #[test]
    fn insere_e_busca() {
        let mut t = TabelaHash::new();
        t.insert("maçã", 3);
        t.insert("banana", 5);
        assert_eq!(t.get(&"maçã"), Some(&3));
        assert_eq!(t.get(&"banana"), Some(&5));
        assert_eq!(t.get(&"uva"), None);
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn inserir_chave_repetida_substitui_valor() {
        let mut t = TabelaHash::new();
        assert_eq!(t.insert(1, "um"), None);
        assert_eq!(t.insert(1, "UM"), Some("um"));
        assert_eq!(t.get(&1), Some(&"UM"));
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn colisoes_sao_resolvidas() {
        let mut t = TabelaHash::com_capacidade(8);
        for i in 0..8 {
            t.insert(i, i * 10);
        }
        for i in 0..8 {
            assert_eq!(t.get(&i), Some(&(i * 10)));
        }
    }

    #[test]
    fn remove_chave_preserva_colisoes_e_reutiliza_slot() {
        let mut t = TabelaHash::com_capacidade(8);
        let primeiro = 0;
        let colisoes: Vec<_> = (1..)
            .filter(|chave| t.indice_inicial(chave) == t.indice_inicial(&primeiro))
            .take(2)
            .collect();
        let segundo = colisoes[0];
        let terceiro = colisoes[1];

        t.insert(primeiro, "primeiro");
        t.insert(segundo, "segundo");

        assert_eq!(t.remove(&primeiro), Some("primeiro"));
        assert_eq!(t.remove(&primeiro), None);
        assert_eq!(t.get(&primeiro), None);
        assert_eq!(t.get(&segundo), Some(&"segundo"));
        assert_eq!(t.len(), 1);

        assert_eq!(t.insert(terceiro, "terceiro"), None);
        assert_eq!(t.get(&segundo), Some(&"segundo"));
        assert_eq!(t.get(&terceiro), Some(&"terceiro"));
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn melhor_caso_cresce_e_mantem_fator_de_carga() {
        let mut t = TabelaHash::com_capacidade(1);
        for i in 0..10_000 {
            t.insert(i, i);
        }
        assert_eq!(t.len(), 10_000);
        assert!(t.len() as f64 <= FATOR_CARGA_MAXIMO * t.capacidade() as f64);
        for i in 0..10_000 {
            assert_eq!(t.get(&i), Some(&i));
        }
    }

    #[test]
    fn pior_caso_muitas_remocoes_nao_acumulam_marcas() {
        // Inserir e remover muitas vezes não pode encher a tabela de Removido,
        // senão a busca por uma chave ausente percorreria o vetor inteiro.
        let mut t = TabelaHash::new();
        for i in 0..100_000 {
            t.insert(i, i);
            assert_eq!(t.remove(&i), Some(i));
        }
        assert!(t.is_empty());
        assert!(t.removidos < t.capacidade());
        assert!(t.capacidade() <= 2 * CAPACIDADE_INICIAL);
        assert_eq!(t.get(&-1), None);
    }
}
