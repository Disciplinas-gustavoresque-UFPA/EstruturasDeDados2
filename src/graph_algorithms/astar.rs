use std::cmp::Ordering;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::SearchPath;
use crate::graph_core::NodeId;

#[derive(Copy, Clone, Debug)]
struct HeapEntry {
    f_score: f64,
    g_score: f64,
    node: NodeId,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.f_score.total_cmp(&other.f_score) == Ordering::Equal
            && self.g_score.total_cmp(&other.g_score) == Ordering::Equal
            && self.node == other.node
    }
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Inverte f_score para min-heap; em empate prefere maior g_score (menor h)
        other
            .f_score
            .total_cmp(&self.f_score)
            .then_with(|| self.g_score.total_cmp(&other.g_score))
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Resultado da execucao do algoritmo A* entre um vertice de origem e um destino.
#[derive(Debug, Clone)]
pub struct AStarResult {
    start: NodeId,
    target: NodeId,
    path: Option<SearchPath>,
    expanded_nodes: usize,
    g_scores: Vec<f64>,
}

impl AStarResult {
    /// Retorna o vertice de origem usado na busca.
    #[inline]
    #[must_use]
    pub fn start(&self) -> NodeId {
        self.start
    }

    /// Retorna o vertice de destino usado na busca.
    #[inline]
    #[must_use]
    pub fn target(&self) -> NodeId {
        self.target
    }

    /// Retorna referencia ao caminho minimo encontrado ate `target`, se alcancavel.
    #[inline]
    #[must_use]
    pub fn path(&self) -> Option<&SearchPath> {
        self.path.as_ref()
    }

    /// Consome o resultado e retorna o caminho minimo encontrado, se houver.
    #[inline]
    #[must_use]
    pub fn into_path(self) -> Option<SearchPath> {
        self.path
    }

    /// Retorna a quantidade de vertices expandidos (retirados da fila de prioridade) durante a busca.
    #[inline]
    #[must_use]
    pub fn expanded_nodes(&self) -> usize {
        self.expanded_nodes
    }

    /// Retorna o slice completo de custos acumulados `g(n)` indexado por `NodeId::index()`.
    /// Vertices nao alcancados possuem `f64::INFINITY`.
    #[inline]
    #[must_use]
    pub fn g_scores(&self) -> &[f64] {
        &self.g_scores
    }

    /// Retorna o custo acumulado `g(node)` calculado durante a busca, ou `None` se nao alcancado ou invalido.
    #[must_use]
    pub fn cost(&self, node: NodeId) -> Option<f64> {
        let g = *self.g_scores.get(node.index())?;
        if g.is_finite() { Some(g) } else { None }
    }
}

fn validate_heuristic(value: f64) -> Result<f64, SearchError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(SearchError::InvalidParameter(
            "heuristica deve ser finita e nao negativa",
        ))
    }
}
