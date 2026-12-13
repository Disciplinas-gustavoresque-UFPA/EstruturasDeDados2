//! Resultado do Floyd–Warshall: a tabela de distâncias e a de predecessores.

use crate::graph_core::NodeId;

/// Menores distâncias entre todos os pares de vértices, com os caminhos.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortestPaths {
    /// Número de vértices `n` (cada tabela tem `n × n` casas).
    pub(super) node_count: usize,
    /// Tabela `n × n` guardada linha após linha: a casa `i * n + j` é a menor
    /// distância de `i` até `j` (`f64::INFINITY` quando não há caminho).
    pub(super) distances: Vec<f64>,
    /// Matriz de predecessores do livro (Π): a casa `i * n + j` é o vértice
    /// que vem logo antes de `j` no menor caminho de `i` até `j`.
    pub(super) predecessors: Vec<Option<NodeId>>,
}

impl ShortestPaths {
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    pub fn distance(&self, source: NodeId, target: NodeId) -> Option<f64> {
        let distance = *self.distances_from(source)?.get(target.index())?;
        if distance.is_finite() {
            Some(distance)
        } else {
            None
        }
    }

    pub fn path(&self, source: NodeId, target: NodeId) -> Option<Vec<NodeId>> {
        self.distance(source, target)?; // ids válidos e existe caminho
        let row = source.index() * self.node_count;
        let mut path = vec![target];
        let mut current = target;
        while current != source {
            // Proteção: um caminho simples tem no máximo n vértices.
            if path.len() >= self.node_count {
                return None;
            }
            current = self.predecessors[row + current.index()]?;
            path.push(current);
        }
        path.reverse();
        Some(path)
    }

    pub fn distances_from(&self, source: NodeId) -> Option<&[f64]> {
        let n = self.node_count;
        if source.index() >= n {
            return None;
        }
        let start = source.index() * n;
        Some(&self.distances[start..start + n])
    }
}
