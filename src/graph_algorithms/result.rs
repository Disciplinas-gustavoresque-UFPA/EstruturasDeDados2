use crate::graph_algorithms::error::SearchError;
use crate::graph_core::{EdgeId, NodeId};

/// Caminho encontrado por um algoritmo de busca entre dois vertices.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchPath {
    /// Sequencia ordenada de vertices do ponto de partida ate o destino.
    pub nodes: Vec<NodeId>,
    /// Sequencia ordenada de arestas percorridas entre vertices consecutivos.
    pub edges: Vec<EdgeId>,
    /// Custo total acumulado ao longo do caminho.
    pub total_cost: f64,
}

impl SearchPath {
    /// Cria um novo `SearchPath`.
    #[must_use]
    pub fn new(nodes: Vec<NodeId>, edges: Vec<EdgeId>, total_cost: f64) -> Self {
        Self {
            nodes,
            edges,
            total_cost,
        }
    }

    /// Retorna o primeiro vertice do caminho, se houver.
    #[inline]
    #[must_use]
    pub fn start(&self) -> Option<NodeId> {
        self.nodes.first().copied()
    }

    /// Retorna o ultimo vertice do caminho, se houver.
    #[inline]
    #[must_use]
    pub fn target(&self) -> Option<NodeId> {
        self.nodes.last().copied()
    }

    /// Retorna a quantidade de arestas (saltos) no caminho.
    #[inline]
    #[must_use]
    pub fn hop_count(&self) -> usize {
        self.edges.len()
    }

    /// Retorna `true` se o caminho nao contem vertices.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

/// Valida se um peso de aresta e finito e nao negativo.
pub(crate) fn validate_non_negative_weight(edge: EdgeId, weight: f64) -> Result<f64, SearchError> {
    if weight.is_finite() && weight >= 0.0 {
        Ok(weight)
    } else {
        Err(SearchError::InvalidWeight { edge, weight })
    }
}

/// Valida se um peso de aresta e finito (permitindo valores negativos).
pub(crate) fn validate_finite_weight(edge: EdgeId, weight: f64) -> Result<f64, SearchError> {
    if weight.is_finite() {
        Ok(weight)
    } else {
        Err(SearchError::InvalidWeight { edge, weight })
    }
}

/// Reconstroi o caminho de `start` ate `target` usando os vetores de predecessores.
pub(crate) fn reconstruct_path(
    start: NodeId,
    target: NodeId,
    prev_node: &[Option<NodeId>],
    prev_edge: &[Option<EdgeId>],
    total_cost: f64,
) -> Option<SearchPath> {
    if !total_cost.is_finite() {
        return None;
    }

    if start == target {
        return Some(SearchPath::new(vec![start], Vec::new(), 0.0));
    }

    let mut nodes = vec![target];
    let mut edges = Vec::new();
    let mut current = target;

    while current != start {
        let parent = *prev_node.get(current.index())?;
        let edge = *prev_edge.get(current.index())?;
        let (parent, edge) = (parent?, edge?);
        nodes.push(parent);
        edges.push(edge);
        current = parent;
    }

    nodes.reverse();
    edges.reverse();

    Some(SearchPath::new(nodes, edges, total_cost))
}
