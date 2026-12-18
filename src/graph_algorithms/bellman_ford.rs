use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path, validate_finite_weight};
use crate::graph_core::{EdgeId, Graph, NodeId};

#[derive(Copy, Clone)]
struct DirectedEdge {
    id: EdgeId,
    source: NodeId,
    target: NodeId,
    weight: f64,
}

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

/// Executa o algoritmo de Bellman-Ford a partir de `start` em um grafo com pesos `f64`.
///
/// Suporta pesos negativos e detecta ciclos negativos alcancaveis a partir de `start`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` nao existir no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta tiver peso NaN ou infinito.
/// [`SearchError::NegativeCycle`] se houver ciclo de peso total negativo alcancavel a partir de `start`.
pub fn bellman_ford_all<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
) -> Result<BellmanFordResult, SearchError> {
    bellman_ford_all_with(graph, start, |w| *w)
}

/// Executa o algoritmo de Bellman-Ford a partir de `start`, extraindo o custo de cada aresta com `weight_fn`.
///
/// Suporta pesos negativos e detecta ciclos negativos alcancaveis a partir de `start`.
/// Em grafos nao direcionados, cada aresta fisica e relaxada nos dois sentidos.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` nao existir no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta tiver peso NaN ou infinito.
/// [`SearchError::NegativeCycle`] se houver ciclo de peso total negativo alcancavel a partir de `start`.
pub fn bellman_ford_all_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    weight_fn: F,
) -> Result<BellmanFordResult, SearchError>
where
    F: Fn(&E) -> f64,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }

    let is_directed = graph.is_directed();
    let capacity = if is_directed {
        graph.edge_count()
    } else {
        graph.edge_count() * 2
    };
    let mut directed_edges = Vec::with_capacity(capacity);

    for edge in graph.edges() {
        let weight = validate_finite_weight(edge.id(), weight_fn(edge.weight()))?;
        directed_edges.push(DirectedEdge {
            id: edge.id(),
            source: edge.source(),
            target: edge.target(),
            weight,
        });
        if !is_directed {
            directed_edges.push(DirectedEdge {
                id: edge.id(),
                source: edge.target(),
                target: edge.source(),
                weight,
            });
        }
    }

    let n = graph.node_count();
    let mut distances = vec![f64::INFINITY; n];
    let mut prev_node = vec![None; n];
    let mut prev_edge = vec![None; n];
    distances[start.index()] = 0.0;

    let mut updated = false;
    for _ in 0..n.saturating_sub(1) {
        updated = false;
        for edge in &directed_edges {
            let dist_u = distances[edge.source.index()];
            if dist_u.is_finite() {
                let candidate = dist_u + edge.weight;
                if candidate < distances[edge.target.index()] {
                    distances[edge.target.index()] = candidate;
                    prev_node[edge.target.index()] = Some(edge.source);
                    prev_edge[edge.target.index()] = Some(edge.id);
                    updated = true;
                }
            }
        }
        if !updated {
            break;
        }
    }

    if updated {
        for edge in &directed_edges {
            let dist_u = distances[edge.source.index()];
            if dist_u.is_finite() && dist_u + edge.weight < distances[edge.target.index()] {
                return Err(SearchError::NegativeCycle);
            }
        }
    }

    Ok(BellmanFordResult {
        start,
        distances,
        prev_node,
        prev_edge,
    })
}

/// Encontra o caminho minimo entre `start` e `target` em um grafo com pesos `f64` usando Bellman-Ford.
///
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta tiver peso NaN ou infinito.
/// [`SearchError::NegativeCycle`] se houver ciclo negativo alcancavel a partir de `start`.
pub fn bellman_ford_path<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
) -> Result<Option<SearchPath>, SearchError> {
    bellman_ford_path_with(graph, start, target, |w| *w)
}

/// Encontra o caminho minimo entre `start` e `target` extraindo custos com `weight_fn` usando Bellman-Ford.
///
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
/// [`SearchError::InvalidWeight`] se alguma aresta tiver peso NaN ou infinito.
/// [`SearchError::NegativeCycle`] se houver ciclo negativo alcancavel a partir de `start`.
pub fn bellman_ford_path_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    weight_fn: F,
) -> Result<Option<SearchPath>, SearchError>
where
    F: Fn(&E) -> f64,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }
    if !graph.contains_node(target) {
        return Err(SearchError::NodeNotFound(target));
    }

    let result = bellman_ford_all_with(graph, start, weight_fn)?;
    Ok(result.path_to(target))
}
