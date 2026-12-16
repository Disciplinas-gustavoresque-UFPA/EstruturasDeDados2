//! Tabela hash com endereçamento aberto e Robin Hood Hashing.
//!
//! Como na sondagem linear, cada chave começa na sua posição "de casa"
//! (hash mod capacidade) e, se ela estiver ocupada, segue para as próximas.
//! A diferença está na regra de quem fica com a posição: cada item guarda a
//! sua **distância** até a posição de casa. Ao inserir, se o item que chega
//! está mais longe de casa do que o ocupante, ele "rouba" a posição (tira do
//! rico para dar ao pobre) e o ocupante continua a procura.
//!
//! Isso deixa as distâncias parecidas entre si e traz duas vantagens:
//! - a busca de uma chave ausente pode parar cedo: ao achar um item mais
//!   perto de casa do que a distância percorrida, a chave não está na tabela;
//! - a remoção não precisa de marcas de "removido": os itens seguintes voltam
//!   uma posição (remoção com deslocamento para trás).
//!
//! Complexidade esperada: O(1) para inserir, buscar e remover, com fator de
//! carga até 85%. Pior caso: O(n), quando muitas chaves têm o mesmo hash.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Capacidade inicial da tabela.
const CAPACIDADE_INICIAL: usize = 8;

/// Fração máxima de posições ocupadas antes de dobrar a capacidade.
const FATOR_CARGA_MAXIMO: f64 = 0.85;

/// Item guardado numa posição: chave, valor e distância até a posição de casa.
struct Item<K, V> {
    chave: K,
    valor: V,
    distancia: usize,
}

/// Tabela hash com Robin Hood Hashing.
///
/// # Exemplo
///
/// Marcado como `ignore` porque o módulo `data_structures` ainda não é
/// exportado em `src/lib.rs`, então os testes de documentação não o alcançam.
///
/// ```ignore
/// use estruturas_de_dados_2::data_structures::robin_hood::RobinHoodHash;
///
/// let mut notas = RobinHoodHash::new();
/// notas.insert("Ana", 9.5);
/// notas.insert("Bruno", 7.0);
///
/// assert_eq!(notas.get(&"Ana"), Some(&9.5));
/// assert_eq!(notas.remove(&"Bruno"), Some(7.0));
/// assert_eq!(notas.len(), 1);
/// ```
pub struct RobinHoodHash<K, V> {
    posicoes: Vec<Option<Item<K, V>>>,
    tamanho: usize,
}

impl<K: Hash + Eq, V> Default for RobinHoodHash<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq, V> RobinHoodHash<K, V> {
    /// Cria uma tabela vazia.
    pub fn new() -> Self {
        Self::com_capacidade(CAPACIDADE_INICIAL)
    }

    /// Cria uma tabela vazia com a capacidade informada (mínimo 1).
    pub fn com_capacidade(capacidade: usize) -> Self {
        RobinHoodHash {
            posicoes: Self::posicoes_vazias(capacidade.max(1)),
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

    /// Número total de posições do vetor interno.
    pub fn capacidade(&self) -> usize {
        self.posicoes.len()
    }

    /// Maior distância de um item até a sua posição de casa. Com Robin Hood
    /// ela fica pequena mesmo com a tabela bem cheia.
    pub fn maior_distancia(&self) -> usize {
        self.posicoes
            .iter()
            .flatten()
            .map(|item| item.distancia)
            .max()
            .unwrap_or(0)
    }

    /// Busca o valor associado à chave.
    pub fn get(&self, chave: &K) -> Option<&V> {
        let i = self.encontrar(chave)?;
        self.posicoes[i].as_ref().map(|item| &item.valor)
    }

    /// Retorna `true` se a chave está na tabela.
    pub fn contains_key(&self, chave: &K) -> bool {
        self.encontrar(chave).is_some()
    }

    /// Insere um par. Se a chave já existia, troca o valor e devolve o antigo.
    pub fn insert(&mut self, chave: K, valor: V) -> Option<V> {
        if let Some(i) = self.encontrar(&chave) {
            let item = self.posicoes[i]
                .as_mut()
                .expect("posição encontrada está ocupada");
            return Some(std::mem::replace(&mut item.valor, valor));
        }
        if (self.tamanho + 1) as f64 > FATOR_CARGA_MAXIMO * self.capacidade() as f64 {
            self.redimensionar(self.capacidade() * 2);
        }
        self.colocar(Item {
            chave,
            valor,
            distancia: 0,
        });
        self.tamanho += 1;
        None
    }

    /// Remove a chave e devolve o seu valor. Os itens seguintes voltam uma
    /// posição, então não sobram marcas de "removido".
    pub fn remove(&mut self, chave: &K) -> Option<V> {
        let mut i = self.encontrar(chave)?;
        let removido = self.posicoes[i]
            .take()
            .expect("posição encontrada está ocupada");
        self.tamanho -= 1;

        // Deslocamento para trás: puxa os vizinhos que não estão em casa.
        let cap = self.capacidade();
        loop {
            let proximo = (i + 1) % cap;
            match self.posicoes[proximo].take() {
                Some(mut item) if item.distancia > 0 => {
                    item.distancia -= 1;
                    self.posicoes[i] = Some(item);
                    i = proximo;
                }
                outro => {
                    self.posicoes[proximo] = outro;
                    break;
                }
            }
        }
        Some(removido.valor)
    }

    fn posicoes_vazias(capacidade: usize) -> Vec<Option<Item<K, V>>> {
        (0..capacidade).map(|_| None).collect()
    }

    /// Posição de casa da chave: hash(chave) mod capacidade.
    fn casa(&self, chave: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        chave.hash(&mut hasher);
        (hasher.finish() % self.capacidade() as u64) as usize
    }

    /// Índice da posição que guarda a chave, se ela existir.
    fn encontrar(&self, chave: &K) -> Option<usize> {
        let cap = self.capacidade();
        let mut i = self.casa(chave);
        for distancia in 0..cap {
            match &self.posicoes[i] {
                None => return None,
                // Um item mais perto de casa do que a nossa distância indica
                // que a chave teria tomado esta posição: ela não existe.
                Some(item) if item.distancia < distancia => return None,
                Some(item) if item.chave == *chave => return Some(i),
                Some(_) => {}
            }
            i = (i + 1) % cap;
        }
        None
    }

    /// Coloca um item cuja chave ainda não está na tabela, aplicando a regra
    /// de Robin Hood. Supõe que existe pelo menos uma posição livre.
    fn colocar(&mut self, mut item: Item<K, V>) {
        let cap = self.capacidade();
        let mut i = self.casa(&item.chave);
        item.distancia = 0;
        loop {
            match &mut self.posicoes[i] {
                vazio @ None => {
                    *vazio = Some(item);
                    return;
                }
                Some(ocupante) => {
                    if ocupante.distancia < item.distancia {
                        // O que chega está mais longe de casa: fica com a posição.
                        std::mem::swap(ocupante, &mut item);
                    }
                }
            }
            item.distancia += 1;
            i = (i + 1) % cap;
        }
    }

    /// Reinsere todos os itens numa tabela com a nova capacidade.
    fn redimensionar(&mut self, nova_capacidade: usize) {
        let antigas = std::mem::replace(&mut self.posicoes, Self::posicoes_vazias(nova_capacidade));
        for item in antigas.into_iter().flatten() {
            self.colocar(item);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    /// Confere a invariante: cada distância guardada é a distância real até a casa,
    /// e nenhum item está mais de uma posição "à frente" do vizinho anterior.
    fn confere_invariantes<K: Hash + Eq, V>(t: &RobinHoodHash<K, V>) {
        let cap = t.capacidade();
        let mut contados = 0;
        for i in 0..cap {
            if let Some(item) = &t.posicoes[i] {
                contados += 1;
                let casa = t.casa(&item.chave);
                assert_eq!(item.distancia, (i + cap - casa) % cap);
                if item.distancia > 0 {
                    let anterior = t.posicoes[(i + cap - 1) % cap].as_ref();
                    assert!(anterior.is_some_and(|a| a.distancia + 1 >= item.distancia));
                }
            }
        }
        assert_eq!(contados, t.len());
    }

    #[test]
    fn insere_busca_e_remove() {
        let mut t = RobinHoodHash::new();
        assert_eq!(t.insert("maçã", 3), None);
        assert_eq!(t.insert("banana", 5), None);
        assert_eq!(t.get(&"maçã"), Some(&3));
        assert_eq!(t.get(&"uva"), None);
        assert_eq!(t.remove(&"maçã"), Some(3));
        assert_eq!(t.remove(&"maçã"), None);
        assert_eq!(t.len(), 1);
        assert!(t.contains_key(&"banana"));
    }

    #[test]
    fn chave_repetida_substitui_valor() {
        let mut t = RobinHoodHash::new();
        assert_eq!(t.insert(1, "um"), None);
        assert_eq!(t.insert(1, "UM"), Some("um"));
        assert_eq!(t.get(&1), Some(&"UM"));
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn remocao_com_deslocamento_mantem_as_outras_chaves() {
        let mut t = RobinHoodHash::com_capacidade(16);
        for i in 0..12 {
            t.insert(i, i * 10);
        }
        for i in (0..12).step_by(3) {
            assert_eq!(t.remove(&i), Some(i * 10));
            confere_invariantes(&t);
        }
        for i in 0..12 {
            let esperado = if i % 3 == 0 { None } else { Some(i * 10) };
            assert_eq!(t.get(&i).copied(), esperado);
        }
    }

    #[test]
    fn melhor_caso_tabela_folgada_quase_sem_deslocamentos() {
        let mut t = RobinHoodHash::com_capacidade(1 << 16);
        for i in 0..100 {
            t.insert(i, i);
        }
        assert!(t.maior_distancia() <= 2);
        for i in 0..100 {
            assert_eq!(t.get(&i), Some(&i));
        }
    }

    #[test]
    fn tabela_cheia_mantem_distancias_pequenas() {
        // Muitas inserções com o fator de carga chegando a 85%.
        let mut t = RobinHoodHash::new();
        for i in 0..100_000 {
            t.insert(i, i);
        }
        assert!(t.len() as f64 <= FATOR_CARGA_MAXIMO * t.capacidade() as f64);
        assert!(
            t.maior_distancia() < 64,
            "maior distância: {}",
            t.maior_distancia()
        );
        for i in 0..100_000 {
            assert_eq!(t.get(&i), Some(&i));
        }
        assert_eq!(t.get(&-1), None);
    }

    /// Chave cujo `Hash` não escreve nada: todas caem na mesma posição de casa.
    #[derive(PartialEq, Eq, Debug)]
    struct ChaveComHashRuim(u32);

    impl Hash for ChaveComHashRuim {
        fn hash<H: Hasher>(&self, _: &mut H) {}
    }

    #[test]
    fn pior_caso_todas_as_chaves_com_o_mesmo_hash() {
        // Tudo vira uma fila só: continua correto, mas cada operação é O(n).
        let mut t = RobinHoodHash::new();
        for i in 0..300 {
            t.insert(ChaveComHashRuim(i), i);
        }
        confere_invariantes(&t);
        assert_eq!(t.maior_distancia(), 299);
        for i in 0..300 {
            assert_eq!(t.get(&ChaveComHashRuim(i)), Some(&i));
        }
        assert_eq!(t.remove(&ChaveComHashRuim(0)), Some(0));
        assert_eq!(t.get(&ChaveComHashRuim(299)), Some(&299));
    }

    #[test]
    fn concorda_com_o_hashmap_em_operacoes_aleatorias() {
        let mut semente: u64 = 314;
        let mut proximo = move || {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) as usize
        };
        let mut t = RobinHoodHash::com_capacidade(4);
        let mut modelo = HashMap::new();
        for passo in 0..20_000 {
            let chave = proximo() % 500;
            match proximo() % 3 {
                0 => assert_eq!(t.insert(chave, passo), modelo.insert(chave, passo)),
                1 => assert_eq!(t.remove(&chave), modelo.remove(&chave)),
                _ => assert_eq!(t.get(&chave), modelo.get(&chave)),
            }
            assert_eq!(t.len(), modelo.len());
            if passo % 1_000 == 0 {
                confere_invariantes(&t);
            }
        }
        confere_invariantes(&t);
    }
}
