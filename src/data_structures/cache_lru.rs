//! Cache LRU (Least Recently Used).
//!
//! Guarda até `capacidade` pares chave/valor. Quando está cheio e chega uma
//! chave nova, descarta a que foi usada há mais tempo.
//!
//! Combina duas estruturas:
//! - uma tabela hash (`HashMap`) que leva da chave até a posição do item;
//! - uma lista duplamente encadeada, guardada em vetores com índices no lugar
//!   de ponteiros, que mantém os itens do mais recente ao menos recente.
//!
//! Assim, buscar, inserir, atualizar, remover e descartar custam O(1).

use std::collections::HashMap;
use std::hash::Hash;

/// Índice que representa "nenhum nó" na lista encadeada.
const NENHUM: usize = usize::MAX;

/// Cache LRU com capacidade fixa.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados_2::data_structures::cache_lru::CacheLru;
///
/// let mut cache = CacheLru::new(2);
/// cache.put("a", 1);
/// cache.put("b", 2);
/// cache.get(&"a"); // "a" passa a ser o mais recente
///
/// // Cheio: "b" é o usado há mais tempo e é descartado.
/// assert_eq!(cache.put("c", 3), Some(("b", 2)));
/// assert_eq!(cache.get(&"b"), None);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// ```
pub struct CacheLru<K, V> {
    capacidade: usize,
    posicoes: HashMap<K, usize>,
    entradas: Vec<Option<(K, V)>>,
    anterior: Vec<usize>,
    proximo: Vec<usize>,
    livres: Vec<usize>,
    mais_recente: usize,
    menos_recente: usize,
}

impl<K: Hash + Eq + Clone, V> CacheLru<K, V> {
    /// Cria um cache vazio que guarda no máximo `capacidade` itens.
    ///
    /// # Panics
    ///
    /// Se `capacidade` for 0.
    pub fn new(capacidade: usize) -> Self {
        assert!(capacidade > 0, "a capacidade do cache deve ser maior que 0");
        CacheLru {
            capacidade,
            posicoes: HashMap::with_capacity(capacidade),
            entradas: Vec::with_capacity(capacidade),
            anterior: Vec::with_capacity(capacidade),
            proximo: Vec::with_capacity(capacidade),
            livres: Vec::new(),
            mais_recente: NENHUM,
            menos_recente: NENHUM,
        }
    }

    /// Quantidade de itens guardados.
    pub fn len(&self) -> usize {
        self.posicoes.len()
    }

    /// Retorna `true` se o cache está vazio.
    pub fn is_empty(&self) -> bool {
        self.posicoes.is_empty()
    }

    /// Quantidade máxima de itens.
    pub fn capacidade(&self) -> usize {
        self.capacidade
    }

    /// Busca o valor e marca a chave como a usada mais recentemente. O(1).
    pub fn get(&mut self, chave: &K) -> Option<&V> {
        let i = *self.posicoes.get(chave)?;
        self.mover_para_frente(i);
        self.entradas[i].as_ref().map(|(_, v)| v)
    }

    /// Busca o valor **sem** mudar a ordem de uso. O(1).
    pub fn peek(&self, chave: &K) -> Option<&V> {
        let i = *self.posicoes.get(chave)?;
        self.entradas[i].as_ref().map(|(_, v)| v)
    }

    /// Retorna `true` se a chave está no cache (sem mudar a ordem de uso).
    pub fn contains_key(&self, chave: &K) -> bool {
        self.posicoes.contains_key(chave)
    }

    /// Insere ou atualiza um par e o marca como o mais recente. O(1).
    ///
    /// Se o cache estava cheio e a chave é nova, descarta o item usado há mais
    /// tempo e o devolve. Caso contrário, devolve `None`.
    pub fn put(&mut self, chave: K, valor: V) -> Option<(K, V)> {
        if let Some(&i) = self.posicoes.get(&chave) {
            if let Some((_, atual)) = self.entradas[i].as_mut() {
                *atual = valor;
            }
            self.mover_para_frente(i);
            return None;
        }

        let descartado = if self.len() == self.capacidade {
            self.remover_no(self.menos_recente)
        } else {
            None
        };

        let i = self.novo_no(chave.clone(), valor);
        self.posicoes.insert(chave, i);
        self.ligar_na_frente(i);
        descartado
    }

    /// Remove a chave e devolve o seu valor. O(1).
    pub fn remove(&mut self, chave: &K) -> Option<V> {
        let i = *self.posicoes.get(chave)?;
        self.remover_no(i).map(|(_, v)| v)
    }

    /// Chaves do mais recente para o menos recente.
    pub fn chaves_por_uso(&self) -> Vec<&K> {
        let mut chaves = Vec::with_capacity(self.len());
        let mut i = self.mais_recente;
        while i != NENHUM {
            if let Some((k, _)) = &self.entradas[i] {
                chaves.push(k);
            }
            i = self.proximo[i];
        }
        chaves
    }

    /// Reaproveita uma posição livre do vetor ou cria uma nova.
    fn novo_no(&mut self, chave: K, valor: V) -> usize {
        if let Some(i) = self.livres.pop() {
            self.entradas[i] = Some((chave, valor));
            i
        } else {
            self.entradas.push(Some((chave, valor)));
            self.anterior.push(NENHUM);
            self.proximo.push(NENHUM);
            self.entradas.len() - 1
        }
    }

    /// Tira o nó `i` da lista, do mapa e devolve o par que ele guardava.
    fn remover_no(&mut self, i: usize) -> Option<(K, V)> {
        self.desligar(i);
        let (chave, valor) = self.entradas[i].take()?;
        self.posicoes.remove(&chave);
        self.livres.push(i);
        Some((chave, valor))
    }

    fn mover_para_frente(&mut self, i: usize) {
        if self.mais_recente != i {
            self.desligar(i);
            self.ligar_na_frente(i);
        }
    }

    /// Coloca o nó `i` no início da lista (mais recente).
    fn ligar_na_frente(&mut self, i: usize) {
        self.anterior[i] = NENHUM;
        self.proximo[i] = self.mais_recente;
        if self.mais_recente != NENHUM {
            self.anterior[self.mais_recente] = i;
        }
        self.mais_recente = i;
        if self.menos_recente == NENHUM {
            self.menos_recente = i;
        }
    }

    /// Tira o nó `i` da lista, ligando o anterior direto ao próximo.
    fn desligar(&mut self, i: usize) {
        let (ant, prox) = (self.anterior[i], self.proximo[i]);
        if ant != NENHUM {
            self.proximo[ant] = prox;
        } else {
            self.mais_recente = prox;
        }
        if prox != NENHUM {
            self.anterior[prox] = ant;
        } else {
            self.menos_recente = ant;
        }
        self.anterior[i] = NENHUM;
        self.proximo[i] = NENHUM;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn insere_busca_e_descarta_o_menos_recente() {
        let mut cache = CacheLru::new(2);
        assert_eq!(cache.put(1, "um"), None);
        assert_eq!(cache.put(2, "dois"), None);
        assert_eq!(cache.put(3, "tres"), Some((1, "um")));
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some(&"dois"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn get_e_put_atualizam_a_ordem_de_uso() {
        let mut cache = CacheLru::new(3);
        cache.put('a', 1);
        cache.put('b', 2);
        cache.put('c', 3);
        cache.get(&'a');
        cache.put('b', 20); // atualizar também conta como uso
        assert_eq!(cache.chaves_por_uso(), vec![&'b', &'a', &'c']);
        assert_eq!(cache.put('d', 4), Some(('c', 3)));
        assert_eq!(cache.peek(&'b'), Some(&20));
    }

    #[test]
    fn peek_e_contains_nao_mudam_a_ordem() {
        let mut cache = CacheLru::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.peek(&1), Some(&1));
        assert!(cache.contains_key(&1));
        assert_eq!(cache.put(3, 3), Some((1, 1)));
    }

    #[test]
    fn remove_libera_espaco_que_e_reaproveitado() {
        let mut cache = CacheLru::new(2);
        cache.put("x", 1);
        cache.put("y", 2);
        assert_eq!(cache.remove(&"x"), Some(1));
        assert_eq!(cache.remove(&"x"), None);
        assert_eq!(cache.put("z", 3), None); // não descarta: havia espaço
        assert_eq!(cache.chaves_por_uso(), vec![&"z", &"y"]);
        assert_eq!(cache.entradas.len(), 2); // a posição de "x" foi reaproveitada
    }

    #[test]
    fn capacidade_um() {
        let mut cache = CacheLru::new(1);
        cache.put(1, 'a');
        assert_eq!(cache.put(2, 'b'), Some((1, 'a')));
        assert_eq!(cache.get(&2), Some(&'b'));
        assert_eq!(cache.remove(&2), Some('b'));
        assert!(cache.is_empty());
    }

    #[test]
    #[should_panic(expected = "maior que 0")]
    fn capacidade_zero_entra_em_panico() {
        let _cache: CacheLru<i32, i32> = CacheLru::new(0);
    }

    #[test]
    fn melhor_caso_todas_as_buscas_acertam() {
        let mut cache = CacheLru::new(100);
        for i in 0..100 {
            cache.put(i, i);
        }
        for _ in 0..1_000 {
            for i in 0..100 {
                assert_eq!(cache.get(&i), Some(&i));
            }
        }
        assert_eq!(cache.len(), 100);
    }

    #[test]
    fn pior_caso_toda_insercao_descarta_um_item() {
        // Chaves sempre novas: cada put com o cache cheio faz um descarte.
        let mut cache = CacheLru::new(1_000);
        let mut descartes = 0;
        for i in 0..100_000 {
            if let Some((chave, _)) = cache.put(i, i) {
                assert_eq!(chave, i - 1_000);
                descartes += 1;
            }
        }
        assert_eq!(descartes, 100_000 - 1_000);
        assert_eq!(cache.len(), 1_000);
        assert_eq!(cache.entradas.len(), 1_000);
    }

    #[test]
    fn concorda_com_um_modelo_simples_em_operacoes_aleatorias() {
        // Modelo ingênuo O(n): vetor do mais recente para o menos recente.
        let mut semente: u64 = 99;
        let mut proximo = move || {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) as usize
        };
        let capacidade = 5;
        let mut cache = CacheLru::new(capacidade);
        let mut modelo: Vec<(usize, usize)> = Vec::new();

        for passo in 0..20_000 {
            let chave = proximo() % 12;
            match proximo() % 3 {
                0 => {
                    let esperado = modelo.iter().position(|&(k, _)| k == chave).map(|p| {
                        let par = modelo.remove(p);
                        modelo.insert(0, par);
                        par.1
                    });
                    assert_eq!(cache.get(&chave).copied(), esperado);
                }
                1 => {
                    let esperado = if let Some(p) = modelo.iter().position(|&(k, _)| k == chave) {
                        modelo.remove(p);
                        None
                    } else if modelo.len() == capacidade {
                        modelo.pop()
                    } else {
                        None
                    };
                    modelo.insert(0, (chave, passo));
                    assert_eq!(cache.put(chave, passo), esperado);
                }
                _ => {
                    let esperado = modelo
                        .iter()
                        .position(|&(k, _)| k == chave)
                        .map(|p| modelo.remove(p).1);
                    assert_eq!(cache.remove(&chave), esperado);
                }
            }
            let ordem: Vec<usize> = cache.chaves_por_uso().into_iter().copied().collect();
            let ordem_modelo: Vec<usize> = modelo.iter().map(|&(k, _)| k).collect();
            assert_eq!(ordem, ordem_modelo);
        }
    }
}
