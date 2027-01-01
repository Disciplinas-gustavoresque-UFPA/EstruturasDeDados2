//! Conjuntos disjuntos com histórico reversível, sem compressão de caminhos.
//!
//! União por tamanho limita a altura a O(log n). Construção e espaço: O(n).
//! `find`, `connected`, `component_size` e `union`: O(log n); snapshot: O(1);
//! rollback: O(k), para k uniões efetivamente desfeitas. Índices inválidos
//! retornam `None`, sem modificar a estrutura.
//!
//! ```
//! use estruturas_de_dados2::rollback_dsu::RollbackDsu;
//! let mut dsu = RollbackDsu::new(4);
//! dsu.union(0, 1);
//! let checkpoint = dsu.snapshot();
//! dsu.union(1, 2);
//! assert_eq!(dsu.component_size(0), Some(3));
//! assert!(dsu.rollback(checkpoint));
//! assert_eq!(dsu.connected(0, 2), Some(false));
//! ```

#[derive(Clone, Debug)]
struct Change {
    child: usize,
    parent: usize,
    old_size: usize,
}

/// Partição reversível dos vértices `0..len()`.
#[derive(Debug)]
pub struct RollbackDsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    history: Vec<Change>,
    components: usize,
}

// Mantém também na cópia a reserva que impede realocações durante union.
impl Clone for RollbackDsu {
    fn clone(&self) -> Self {
        let mut copy = Self::new(self.len());
        copy.parent.clone_from(&self.parent);
        copy.size.clone_from(&self.size);
        copy.history.extend_from_slice(&self.history);
        copy.components = self.components;
        copy
    }
}

impl RollbackDsu {
    /// Cria `n` conjuntos unitários. Aceita `n == 0`.
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            // Há no máximo n-1 uniões bem-sucedidas no histórico ativo.
            // A reserva evita uma realocação O(n) durante uma union isolada.
            history: Vec::with_capacity(n.saturating_sub(1)),
            components: n,
        }
    }
    /// Quantidade de vértices, em O(1).
    pub fn len(&self) -> usize {
        self.parent.len()
    }
    /// Informa se não há vértices, em O(1).
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }
    /// Número atual de componentes, em O(1).
    pub fn components(&self) -> usize {
        self.components
    }

    /// Encontra a raiz em O(log n), preservando o histórico.
    pub fn find(&self, mut vertex: usize) -> Option<usize> {
        if vertex >= self.len() {
            return None;
        }
        while self.parent[vertex] != vertex {
            vertex = self.parent[vertex];
        }
        Some(vertex)
    }
    /// Testa se dois vértices pertencem ao mesmo conjunto.
    pub fn connected(&self, a: usize, b: usize) -> Option<bool> {
        Some(self.find(a)? == self.find(b)?)
    }
    /// Tamanho do componente de um vértice.
    pub fn component_size(&self, vertex: usize) -> Option<usize> {
        Some(self.size[self.find(vertex)?])
    }
    /// Une dois conjuntos; `Some(false)` indica uma união redundante.
    /// Uniões redundantes não ocupam uma posição no histórico.
    pub fn union(&mut self, a: usize, b: usize) -> Option<bool> {
        let (mut a, mut b) = (self.find(a)?, self.find(b)?);
        if a == b {
            return Some(false);
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.history.push(Change {
            child: b,
            parent: a,
            old_size: self.size[a],
        });
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.components -= 1;
        Some(true)
    }
    /// Comprimento do histórico de uniões bem-sucedidas, em O(1).
    ///
    /// É uma posição na história atual, não uma versão persistente: depois de
    /// desfazer uniões e criar outra história, o mesmo número pode representar
    /// outro estado. Use checkpoints pertencentes ao prefixo ainda preservado.
    pub fn snapshot(&self) -> usize {
        self.history.len()
    }

    /// Restaura o prefixo atual com `checkpoint` uniões bem-sucedidas.
    /// Retorna `false`, sem efeitos, se o checkpoint exceder o histórico atual.
    pub fn rollback(&mut self, checkpoint: usize) -> bool {
        if checkpoint > self.history.len() {
            return false;
        }
        while self.history.len() > checkpoint {
            let change = self.history.pop().expect("histórico não vazio");
            self.parent[change.child] = change.child;
            self.size[change.parent] = change.old_size;
            self.components += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::RollbackDsu;
    use std::collections::HashSet;

    #[test]
    fn cloned_histories_are_independent() {
        let mut original = RollbackDsu::new(5);
        original.union(0, 1);
        let checkpoint = original.snapshot();
        let mut copy = original.clone();
        copy.union(1, 2);
        assert_eq!(copy.component_size(2), Some(3));
        assert_eq!(original.component_size(2), Some(1));
        assert!(copy.rollback(0));
        assert_eq!(original.snapshot(), checkpoint);
        assert_eq!(original.component_size(0), Some(2));
        assert_eq!(copy.components(), 5);
    }

    #[test]
    fn empty_invalid_and_redundant_operations() {
        let mut empty = RollbackDsu::new(0);
        assert!(empty.is_empty());
        assert_eq!(empty.find(0), None);
        assert_eq!(empty.union(0, 0), None);
        assert!(empty.rollback(0));
        assert!(!empty.rollback(1));
        let mut d = RollbackDsu::new(3);
        assert_eq!(d.union(0, 1), Some(true));
        let before = d.snapshot();
        assert_eq!(d.union(1, 0), Some(false));
        assert_eq!(d.union(1, 3), None);
        assert_eq!(d.snapshot(), before);
        assert!(!d.rollback(usize::MAX));
        assert_eq!(d.component_size(0), Some(2));
    }

    #[test]
    fn nested_undo_and_alternative_history() {
        let mut d = RollbackDsu::new(5);
        d.union(0, 1);
        let first = d.snapshot();
        d.union(2, 3);
        let second = d.snapshot();
        d.union(1, 2);
        assert_eq!(d.component_size(3), Some(4));
        assert!(d.rollback(second));
        assert_eq!(d.connected(0, 3), Some(false));
        assert!(d.rollback(first));
        d.union(1, 4);
        assert_eq!(d.component_size(4), Some(3));
        assert_eq!(d.component_size(2), Some(1));
        assert!(d.rollback(0));
        assert_eq!(d.components(), 5);
    }

    #[test]
    fn deterministic_operations_against_partition_snapshots() {
        let n = 16;
        let mut d = RollbackDsu::new(n);
        let mut states: Vec<Vec<usize>> = vec![(0..n).collect()];
        let mut seed = 301u64;
        for step in 0..4000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if step % 5 == 0 {
                let checkpoint = (seed >> 32) as usize % states.len();
                assert!(d.rollback(checkpoint));
                states.truncate(checkpoint + 1);
            } else {
                let a = (seed >> 32) as usize % n;
                let b = (seed >> 40) as usize % n;
                let mut next = states.last().unwrap().clone();
                let different = next[a] != next[b];
                assert_eq!(d.union(a, b), Some(different));
                if different {
                    let (from, to) = (next[b], next[a]);
                    for label in &mut next {
                        if *label == from {
                            *label = to;
                        }
                    }
                    states.push(next);
                }
            }
            let expected = states.last().unwrap();
            assert_eq!(d.snapshot(), states.len() - 1);
            assert_eq!(
                d.components(),
                expected.iter().collect::<HashSet<_>>().len()
            );
            for a in 0..n {
                assert_eq!(
                    d.component_size(a),
                    Some(expected.iter().filter(|&&x| x == expected[a]).count())
                );
                for b in 0..n {
                    assert_eq!(d.connected(a, b), Some(expected[a] == expected[b]));
                }
            }
        }
    }

    #[test]
    fn large_balanced_unions_and_complete_rollback() {
        let n = 65_536;
        let mut d = RollbackDsu::new(n);
        let mut width = 1;
        while width < n {
            for a in (0..n).step_by(width * 2) {
                d.union(a, a + width);
            }
            width *= 2;
        }
        assert_eq!(d.components(), 1);
        assert_eq!(d.component_size(n - 1), Some(n));
        assert!(d.rollback(0));
        for v in 0..n {
            assert_eq!(d.find(v), Some(v));
        }
    }
}
