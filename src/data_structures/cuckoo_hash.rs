//! Tabela hash com Cuckoo Hashing.
//!
//! Usa duas tabelas e duas funções hash. Cada chave só pode ficar em uma de
//! duas posições (uma em cada tabela), então a busca e a remoção olham no
//! máximo duas posições: O(1) no pior caso.
//!
//! Na inserção, se a posição estiver ocupada, a chave nova "expulsa" a antiga,
//! que vai para a sua posição na outra tabela (como o filhote de cuco que
//! empurra os outros ovos do ninho). Se as expulsões entrarem em ciclo, a
//! tabela cresce e todas as chaves são redistribuídas.
//!
//! Limitação: cada chave só tem duas posições possíveis. Se três ou mais
//! chaves distintas produzirem sempre o mesmo hash (por exemplo, um tipo com
//! uma implementação de `Hash` ruim), não existe lugar para todas. Nesse caso
//! a inserção entra em pânico com uma mensagem clara, em vez de crescer a
//! tabela sem parar. Com o `DefaultHasher` e as sementes trocadas a cada
//! redimensionamento, isso não acontece na prática.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Capacidade inicial de cada uma das duas tabelas.
const CAPACIDADE_INICIAL: usize = 8;

/// Quantas vezes a capacidade pode passar do número de chaves antes de
/// concluirmos que as chaves colidem sempre (ver a limitação no topo).
const FOLGA_MAXIMA: usize = 64;

/// Tabela hash com Cuckoo Hashing.
///
/// # Exemplo
///
/// Marcado como `ignore` porque o módulo `data_structures` ainda não é
/// exportado em `src/lib.rs`, então os testes de documentação não o alcançam.
///
/// ```ignore
/// use estruturas_de_dados_2::data_structures::cuckoo_hash::CuckooHash;
///
/// let mut idades = CuckooHash::new();
/// idades.insert("Ana", 20);
/// idades.insert("Bruno", 22);
///
/// assert_eq!(idades.get(&"Ana"), Some(&20));
/// assert_eq!(idades.remove(&"Bruno"), Some(22));
/// assert_eq!(idades.len(), 1);
/// ```
pub struct CuckooHash<K, V> {
    tabelas: [Vec<Option<(K, V)>>; 2],
    sementes: [u64; 2],
    capacidade: usize,
    tamanho: usize,
}

impl<K: Hash + Eq, V> Default for CuckooHash<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V> CuckooHash<K, V> {
    /// Cria uma tabela vazia.
    pub fn new() -> Self {
        Self::com_capacidade(CAPACIDADE_INICIAL)
    }

    /// Cria uma tabela vazia em que cada uma das duas tabelas internas tem
    /// `capacidade` posições (mínimo 1).
    pub fn com_capacidade(capacidade: usize) -> Self {
        let capacidade = capacidade.max(1);
        CuckooHash {
            tabelas: [
                Self::tabela_vazia(capacidade),
                Self::tabela_vazia(capacidade),
            ],
            sementes: [0x51_7c_c1_b7_27_22_0a_95, 0x9e_37_79_b9_7f_4a_7c_15],
            capacidade,
            tamanho: 0,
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

    /// Total de posições das duas tabelas internas.
    pub fn capacidade(&self) -> usize {
        2 * self.capacidade
    }

    /// Busca o valor da chave. Olha no máximo duas posições: O(1).
    pub fn get(&self, chave: &K) -> Option<&V> {
        (0..2).find_map(|t| match &self.tabelas[t][self.indice(t, chave)] {
            Some((k, v)) if k == chave => Some(v),
            _ => None,
        })
    }

    /// Retorna `true` se a chave está na tabela.
    pub fn contains_key(&self, chave: &K) -> bool {
        self.get(chave).is_some()
    }

    /// Insere um par. Se a chave já existia, troca o valor e devolve o antigo.
    pub fn insert(&mut self, chave: K, valor: V) -> Option<V> {
        if let Some(atual) = self.get_mut(&chave) {
            return Some(std::mem::replace(atual, valor));
        }

        // Mantém a ocupação em no máximo 50% para as expulsões terminarem rápido.
        if self.tamanho + 1 > self.capacidade {
            self.redimensionar(self.capacidade * 2);
        }

        let mut item = (chave, valor);
        loop {
            match self.tentar_inserir(item) {
                Ok(()) => {
                    self.tamanho += 1;
                    return None;
                }
                Err(sobrou) => {
                    // Ciclo de expulsões: cresce, troca as funções hash e tenta de novo.
                    item = sobrou;
                    self.redimensionar(self.capacidade * 2);
                }
            }
        }
    }

    /// Remove a chave e devolve o seu valor. Olha no máximo duas posições: O(1).
    pub fn remove(&mut self, chave: &K) -> Option<V> {
        for t in 0..2 {
            let i = self.indice(t, chave);
            if matches!(&self.tabelas[t][i], Some((k, _)) if k == chave) {
                self.tamanho -= 1;
                return self.tabelas[t][i].take().map(|(_, v)| v);
            }
        }
        None
    }

    fn tabela_vazia(capacidade: usize) -> Vec<Option<(K, V)>> {
        (0..capacidade).map(|_| None).collect()
    }

    /// Posição da chave na tabela `t`, usando a função hash daquela tabela.
    fn indice(&self, t: usize, chave: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        self.sementes[t].hash(&mut hasher);
        chave.hash(&mut hasher);
        (hasher.finish() % self.capacidade as u64) as usize
    }

    fn get_mut(&mut self, chave: &K) -> Option<&mut V> {
        let t = (0..2).find(
            |&t| matches!(&self.tabelas[t][self.indice(t, chave)], Some((k, _)) if k == chave),
        )?;
        let i = self.indice(t, chave);
        self.tabelas[t][i].as_mut().map(|(_, v)| v)
    }

    /// Limite de expulsões antes de desistir e redimensionar: cerca de 4·log2(capacidade).
    fn limite_expulsoes(&self) -> usize {
        4 * (usize::BITS - self.capacidade.leading_zeros()) as usize + 8
    }

    /// Coloca o item, expulsando ocupantes entre as duas tabelas.
    /// Devolve `Err` com o item que ficou sem lugar se houver ciclo.
    fn tentar_inserir(&mut self, mut item: (K, V)) -> Result<(), (K, V)> {
        let mut t = 0;
        for _ in 0..self.limite_expulsoes() {
            let i = self.indice(t, &item.0);
            match self.tabelas[t][i].replace(item) {
                None => return Ok(()),
                Some(expulso) => {
                    item = expulso;
                    t = 1 - t;
                }
            }
        }
        Err(item)
    }

    /// Tira todos os pares das tabelas.
    fn esvaziar(&mut self) -> Vec<(K, V)> {
        self.tabelas
            .iter_mut()
            .flat_map(|tabela| tabela.iter_mut().filter_map(Option::take))
            .collect()
    }

    /// Cria tabelas maiores, troca as funções hash e reinsere todos os pares.
    fn redimensionar(&mut self, nova_capacidade: usize) {
        let mut itens = self.esvaziar();
        let mut nova_capacidade = nova_capacidade;

        loop {
            let chaves = itens.len() + 1;
            assert!(
                nova_capacidade <= FOLGA_MAXIMA * chaves.max(CAPACIDADE_INICIAL),
                "não há posição para as chaves: várias chaves distintas têm sempre o mesmo hash"
            );
            self.capacidade = nova_capacidade;
            self.tabelas = [
                Self::tabela_vazia(nova_capacidade),
                Self::tabela_vazia(nova_capacidade),
            ];
            for semente in &mut self.sementes {
                *semente = semente.wrapping_mul(0x2545_f491_4f6c_dd1d).wrapping_add(1);
            }

            let mut pendentes = itens.into_iter();
            let mut sem_lugar = None;
            for item in pendentes.by_ref() {
                if let Err(item) = self.tentar_inserir(item) {
                    sem_lugar = Some(item);
                    break;
                }
            }

            match sem_lugar {
                None => return,
                Some(item) => {
                    // Raro: a reinserção também entrou em ciclo. Junta tudo e cresce de novo.
                    itens = pendentes.collect();
                    itens.push(item);
                    itens.extend(self.esvaziar());
                    nova_capacidade *= 2;
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tabela_nova_esta_vazia() {
        let t: CuckooHash<i32, i32> = CuckooHash::new();
        assert!(t.is_empty());
        assert_eq!(t.get(&1), None);
    }

    #[test]
    fn insere_busca_e_remove() {
        let mut t = CuckooHash::new();
        t.insert("maçã", 3);
        t.insert("banana", 5);
        assert_eq!(t.get(&"maçã"), Some(&3));
        assert_eq!(t.get(&"uva"), None);
        assert_eq!(t.remove(&"maçã"), Some(3));
        assert_eq!(t.remove(&"maçã"), None);
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn chave_repetida_substitui_valor() {
        let mut t = CuckooHash::new();
        assert_eq!(t.insert(1, "um"), None);
        assert_eq!(t.insert(1, "UM"), Some("um"));
        assert_eq!(t.get(&1), Some(&"UM"));
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn melhor_caso_chave_fica_em_uma_das_duas_posicoes() {
        // A chave sempre está na posição calculada de uma das duas tabelas.
        let mut t = CuckooHash::new();
        for i in 0..6 {
            t.insert(i, i);
        }
        for i in 0..6 {
            let na_t0 = matches!(&t.tabelas[0][t.indice(0, &i)], Some((k, _)) if *k == i);
            let na_t1 = matches!(&t.tabelas[1][t.indice(1, &i)], Some((k, _)) if *k == i);
            assert!(na_t0 || na_t1);
        }
    }

    /// Chave cujo `Hash` não escreve nada: todas as chaves têm o mesmo hash.
    #[derive(PartialEq, Eq)]
    struct ChaveComHashRuim(u32);

    impl Hash for ChaveComHashRuim {
        fn hash<H: Hasher>(&self, _: &mut H) {}
    }

    #[test]
    fn duas_chaves_com_o_mesmo_hash_cabem() {
        let mut t = CuckooHash::new();
        t.insert(ChaveComHashRuim(1), "um");
        t.insert(ChaveComHashRuim(2), "dois");
        assert_eq!(t.get(&ChaveComHashRuim(1)), Some(&"um"));
        assert_eq!(t.get(&ChaveComHashRuim(2)), Some(&"dois"));
    }

    #[test]
    #[should_panic(expected = "mesmo hash")]
    fn tres_chaves_com_o_mesmo_hash_entram_em_panico_em_vez_de_crescer_sem_fim() {
        let mut t = CuckooHash::new();
        for i in 0..3 {
            t.insert(ChaveComHashRuim(i), i);
        }
    }

    #[test]
    fn pior_caso_muitas_expulsoes_e_redimensionamentos() {
        // Começa com capacidade 1: força colisões, ciclos e vários redimensionamentos.
        let mut t = CuckooHash::com_capacidade(1);
        for i in 0..10_000 {
            assert_eq!(t.insert(i, i * 2), None);
        }
        assert_eq!(t.len(), 10_000);
        assert!(t.capacidade() >= 10_000);
        for i in 0..10_000 {
            assert_eq!(t.get(&i), Some(&(i * 2)));
        }
        for i in (0..10_000).step_by(2) {
            assert_eq!(t.remove(&i), Some(i * 2));
        }
        assert_eq!(t.len(), 5_000);
        assert!(!t.contains_key(&0));
        assert!(t.contains_key(&1));
    }
}
