use crate::graph_algorithms::result::{SearchPath, reconstruct_path};
use crate::graph_core::{EdgeId, NodeId};

/// Resultado da execucao do algoritmo de Bellman-Ford a partir de um vertice de origem.
#[derive(Debug, Clone)]
pub struct BellmanFordResult {
    start: NodeId,
    distances: Vec<f64>,
    prev_node: Vec<Option<NodeId>>,
    prev_edge: Vec<Option<EdgeId>>,
}

impl BellmanFordResult {
    /// Retorna o vertice de origem usado na busca.
    #[inline]
    #[must_use]
    pub fn start(&self) -> NodeId {
        self.start
    }

    /// Retorna o slice completo de distancias indexado por `NodeId::index()`.
    /// Vertices inalcancaveis possuem `f64::INFINITY`.
    #[inline]
    #[must_use]
    pub fn distances(&self) -> &[f64] {
        &self.distances
    }

    /// Retorna a distancia minima ate `target`, ou `None` se for inalcancavel ou invalido.
    #[must_use]
    pub fn distance(&self, target: NodeId) -> Option<f64> {
        let dist = *self.distances.get(target.index())?;
        if dist.is_finite() { Some(dist) } else { None }
    }

    /// Reconstroi o caminho minimo da origem ate `target`, se alcancavel.
    #[must_use]
    pub fn path_to(&self, target: NodeId) -> Option<SearchPath> {
        let dist = self.distance(target)?;
        reconstruct_path(self.start, target, &self.prev_node, &self.prev_edge, dist)
    }
}
