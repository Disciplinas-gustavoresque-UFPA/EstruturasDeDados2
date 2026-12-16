use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path, validate_non_negative_weight};
use crate::graph_core::{Graph, NodeId};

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

/// Executa o algoritmo A* entre `start` e `target` em um grafo com pesos `f64`.
///
/// A funcao `heuristic(node, target)` deve retornar uma estimativa finita e nao negativa
/// do custo restante ate `target`. Para garantia de otimalidade, a heuristica deve ser admissivel
/// (nunca superestimar o custo real restante).
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta explorada tiver peso negativo, NaN ou infinito.
/// [`SearchError::InvalidParameter`] se `heuristic` retornar valor negativo, NaN ou infinito.
pub fn astar_search<N, H>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    heuristic: H,
) -> Result<AStarResult, SearchError>
where
    H: Fn(NodeId, NodeId) -> f64,
{
    astar_search_with(graph, start, target, |w| *w, heuristic)
}

/// Executa o algoritmo A* entre `start` e `target`, extraindo o custo de cada aresta com `weight_fn`.
///
/// A funcao `heuristic(node, target)` deve retornar uma estimativa finita e nao negativa
/// do custo restante ate `target`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta explorada tiver peso negativo, NaN ou infinito.
/// [`SearchError::InvalidParameter`] se `heuristic` retornar valor negativo, NaN ou infinito.
pub fn astar_search_with<N, E, F, H>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    weight_fn: F,
    heuristic: H,
) -> Result<AStarResult, SearchError>
where
    F: Fn(&E) -> f64,
    H: Fn(NodeId, NodeId) -> f64,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }
    if !graph.contains_node(target) {
        return Err(SearchError::NodeNotFound(target));
    }

    let start_h = validate_heuristic(heuristic(start, target))?;
    let n = graph.node_count();
    let mut g_scores = vec![f64::INFINITY; n];
    g_scores[start.index()] = 0.0;

    if start == target {
        return Ok(AStarResult {
            start,
            target,
            path: Some(SearchPath::new(vec![start], Vec::new(), 0.0)),
            expanded_nodes: 0,
            g_scores,
        });
    }

    let mut prev_node = vec![None; n];
    let mut prev_edge = vec![None; n];
    let mut heap = BinaryHeap::new();
    let mut expanded_nodes = 0usize;

    heap.push(HeapEntry {
        f_score: start_h,
        g_score: 0.0,
        node: start,
    });

    while let Some(HeapEntry { g_score, node, .. }) = heap.pop() {
        if g_score > g_scores[node.index()] {
            continue;
        }

        expanded_nodes += 1;

        if node == target {
            break;
        }

        for edge in graph.edges_from(node) {
            let weight = validate_non_negative_weight(edge.id(), weight_fn(edge.weight()))?;
            let next = edge.target();
            let tentative_g = g_score + weight;

            if tentative_g < g_scores[next.index()] {
                let h = validate_heuristic(heuristic(next, target))?;
                g_scores[next.index()] = tentative_g;
                prev_node[next.index()] = Some(node);
                prev_edge[next.index()] = Some(edge.id());
                heap.push(HeapEntry {
                    f_score: tentative_g + h,
                    g_score: tentative_g,
                    node: next,
                });
            }
        }
    }

    let path = reconstruct_path(
        start,
        target,
        &prev_node,
        &prev_edge,
        g_scores[target.index()],
    );

    Ok(AStarResult {
        start,
        target,
        path,
        expanded_nodes,
        g_scores,
    })
}

/// Encontra o caminho minimo entre `start` e `target` em um grafo com pesos `f64` usando A*.
///
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
pub fn astar_path<N, H>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    heuristic: H,
) -> Result<Option<SearchPath>, SearchError>
where
    H: Fn(NodeId, NodeId) -> f64,
{
    Ok(astar_search(graph, start, target, heuristic)?.into_path())
}

/// Encontra o caminho minimo entre `start` e `target` extraindo custos com `weight_fn` usando A*.
///
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
pub fn astar_path_with<N, E, F, H>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    weight_fn: F,
    heuristic: H,
) -> Result<Option<SearchPath>, SearchError>
where
    F: Fn(&E) -> f64,
    H: Fn(NodeId, NodeId) -> f64,
{
    Ok(astar_search_with(graph, start, target, weight_fn, heuristic)?.into_path())
}
