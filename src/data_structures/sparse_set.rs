//! Conjunto de inteiros de universo fixo com representação densa e esparsa.

use std::collections::TryReserveError;

/// Conjunto de inteiros de um universo fixo `0..universe_size`.
pub struct SparseSet {
    dense: Vec<usize>,
    sparse: Vec<usize>,
}

impl SparseSet {
    /// Cria um conjunto vazio, reservando espaço para todo o universo em O(U).
    ///
    /// # Panics
    ///
    /// Entra em pânico se a reserva falhar. Para tratar o erro, use [`Self::try_new`].
    pub fn new(universe_size: usize) -> Self {
        Self::try_new(universe_size).expect("falha ao reservar o universo do SparseSet")
    }

    /// Cria um conjunto vazio. Um universo de tamanho zero é válido.
    ///
    /// # Errors
    ///
    /// Retorna erro se a capacidade exceder o limite de um vetor ou se o
    /// alocador recusar uma das reservas.
    pub fn try_new(universe_size: usize) -> Result<Self, TryReserveError> {
        let mut sparse = Vec::new();
        sparse.try_reserve_exact(universe_size)?;
        sparse.resize(universe_size, 0);

        let mut dense = Vec::new();
        dense.try_reserve_exact(universe_size)?;
        Ok(Self { dense, sparse })
    }

    /// Retorna o limite superior exclusivo dos valores aceitos.
    pub fn universe_size(&self) -> usize {
        self.sparse.len()
    }

    /// Retorna a quantidade de elementos presentes.
    pub fn len(&self) -> usize {
        self.dense.len()
    }

    /// Indica se o conjunto está vazio.
    pub fn is_empty(&self) -> bool {
        self.dense.is_empty()
    }

    // Uma posição antiga só volta a ser válida quando aponta para o próprio valor.
    fn position(&self, value: usize) -> Option<usize> {
        let &index = self.sparse.get(value)?;
        (self.dense.get(index) == Some(&value)).then_some(index)
    }

    /// Consulta o pertencimento em O(1). Valores fora do universo retornam `false`.
    pub fn contains(&self, value: usize) -> bool {
        self.position(value).is_some()
    }

    /// Insere em O(1). Retorna `true` somente se o conjunto mudar.
    /// Uma duplicata ou um valor fora do universo preserva o estado.
    pub fn insert(&mut self, value: usize) -> bool {
        if value >= self.universe_size() || self.contains(value) {
            return false;
        }
        self.sparse[value] = self.dense.len();
        self.dense.push(value);
        true
    }

    /// Remove em O(1). Retorna `false` se o valor estiver ausente ou fora do universo.
    /// O último elemento pode mudar de posição na iteração.
    pub fn remove(&mut self, value: usize) -> bool {
        let Some(index) = self.position(value) else {
            return false;
        };
        self.dense.swap_remove(index);
        if let Some(&moved) = self.dense.get(index) {
            self.sparse[moved] = index;
        }
        true
    }

    /// Esvazia o conjunto em O(1), preservando o universo e a memória reservada.
    pub fn clear(&mut self) {
        self.dense.clear();
    }

    /// Percorre os elementos presentes por valor, sem repetição, em O(n).
    /// A ordem pode mudar após uma remoção.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.dense.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::SparseSet;
    use std::collections::BTreeSet;

    fn check_state(set: &SparseSet, universe: usize, model: &BTreeSet<usize>) {
        assert_eq!(set.universe_size(), universe);
        assert!(set.dense.capacity() >= universe);
        assert_eq!(set.len(), model.len());
        assert_eq!(set.is_empty(), model.is_empty());
        assert_eq!(set.iter().len(), model.len());
        assert_eq!(set.iter().collect::<BTreeSet<_>>(), *model);
        for (index, &value) in set.dense.iter().enumerate() {
            assert!(value < universe);
            assert_eq!(set.sparse[value], index);
        }
        for value in 0..universe {
            assert_eq!(set.contains(value), model.contains(&value));
        }
    }

    #[test]
    fn empty_singleton_and_invalid_values() {
        for universe in [0, 1] {
            let mut set = SparseSet::new(universe);
            for value in [universe, usize::MAX] {
                assert!(!set.contains(value));
                assert!(!set.remove(value));
                assert!(!set.insert(value));
            }
            check_state(&set, universe, &BTreeSet::new());
            if universe == 1 {
                assert!(set.insert(0));
                assert!(!set.insert(0));
                check_state(&set, universe, &BTreeSet::from([0]));
                assert!(set.remove(0));
                assert!(!set.remove(0));
                check_state(&set, universe, &BTreeSet::new());
            }
        }
    }

    #[test]
    fn impossible_capacity_returns_error() {
        assert!(SparseSet::try_new(usize::MAX).is_err());
    }

    #[test]
    fn full_universe_and_middle_removal() {
        let universe = 128;
        let mut set = SparseSet::new(universe);
        let mut model = BTreeSet::new();
        for value in 0..universe {
            assert!(set.insert(value));
            model.insert(value);
            check_state(&set, universe, &model);
        }
        let before: Vec<_> = set.iter().collect();
        assert!(!set.insert(64));
        assert!(set.iter().eq(before));
        for value in [64, 127, 125, 0] {
            assert!(set.remove(value));
            model.remove(&value);
            check_state(&set, universe, &model);
        }
        assert!(set.insert(64));
        model.insert(64);
        check_state(&set, universe, &model);
    }

    #[test]
    fn clear_and_reuse_positions() {
        let mut set = SparseSet::new(8);
        for value in [7, 3, 5] {
            assert!(set.insert(value));
        }
        set.clear();
        set.clear();
        check_state(&set, 8, &BTreeSet::new());
        assert!(set.insert(5));
        assert!(set.insert(1));
        // Os índices antigos de 7 e 3 voltaram a caber no vetor denso.
        assert!(!set.remove(7));
        assert!(set.insert(3));
        check_state(&set, 8, &BTreeSet::from([1, 3, 5]));
    }

    #[test]
    fn all_four_step_sequences_match_an_ordered_set() {
        // Base nove: inserir 0..=3, remover 0..=3 ou limpar. O 3 é inválido.
        let universe = 3;
        for sequence in 0..9_usize.pow(4) {
            let mut set = SparseSet::new(universe);
            let mut model = BTreeSet::new();
            let mut digits = sequence;
            for _ in 0..4 {
                match digits % 9 {
                    value @ 0..=3 => {
                        assert_eq!(set.insert(value), value < universe && model.insert(value));
                    }
                    op @ 4..=7 => assert_eq!(set.remove(op - 4), model.remove(&(op - 4))),
                    _ => {
                        set.clear();
                        model.clear();
                    }
                }
                check_state(&set, universe, &model);
                digits /= 9;
            }
        }
    }
}
