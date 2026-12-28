use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path, validate_finite_weight};
use crate::graph_core::{EdgeId, Graph, NodeId};
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, NoTrace, Requirements, TargetReq, Tracer, WeightReq,
};

/// Metadados declarativos do algoritmo de Bellman-Ford para integracao com consumidores de `graph_trace`.
pub const BELLMAN_FORD_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "bellman_ford",
    name: "Bellman-Ford",
    author: "DharioNewbery",
    description: "Menor caminho aceitando pesos negativos e detectando ciclos negativos.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::Finite,
        needs_source: true,
        needs_target: TargetReq::Optional,
        distinct_endpoints: false,
        warn_undirected_negative: true,
        min_nodes: 1,
    },
    params: &[],
};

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
    bellman_ford_all_with_traced(graph, start, weight_fn, &mut NoTrace)
}

/// Variante instrumentada de [`bellman_ford_all`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn bellman_ford_all_traced<N, T>(
    graph: &Graph<N, f64>,
    start: NodeId,
    tracer: &mut T,
) -> Result<BellmanFordResult, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    bellman_ford_all_with_traced(graph, start, |w| *w, tracer)
}

/// Variante instrumentada de [`bellman_ford_all_with`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn bellman_ford_all_with_traced<N, E, F, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    weight_fn: F,
    tracer: &mut T,
) -> Result<BellmanFordResult, SearchError>
where
    F: Fn(&E) -> f64,
    T: for<'a> Tracer<GraphEvent<'a>>,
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

    if tracer.enabled() {
        tracer.emit(GraphEvent::StepBegin {
            label: "Inicializa distancias (Bellman-Ford)",
        });
        tracer.emit(GraphEvent::NodeDiscovered { node: start });
        tracer.emit(GraphEvent::NodeValue {
            node: start,
            key: "d",
            value: 0.0,
        });
    }

    let mut updated = false;
    for round in 0..n.saturating_sub(1) {
        updated = false;
        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Rodada de relaxamento",
            });
            tracer.emit(GraphEvent::Phase {
                name: "rodada",
                index: round + 1,
            });
        }
        for edge in &directed_edges {
            let dist_u = distances[edge.source.index()];
            if dist_u.is_finite() {
                let candidate = dist_u + edge.weight;
                if candidate < distances[edge.target.index()] {
                    distances[edge.target.index()] = candidate;
                    prev_node[edge.target.index()] = Some(edge.source);
                    prev_edge[edge.target.index()] = Some(edge.id);
                    updated = true;

                    if tracer.enabled() {
                        tracer.emit(GraphEvent::SubstepBegin {
                            label: "Relaxa aresta",
                        });
                        tracer.emit(GraphEvent::EdgeExamined { edge: edge.id });
                        tracer.emit(GraphEvent::EdgeRelaxed {
                            edge: edge.id,
                            new_value: candidate,
                        });
                        tracer.emit(GraphEvent::NodeDiscovered { node: edge.target });
                        tracer.emit(GraphEvent::NodeValue {
                            node: edge.target,
                            key: "d",
                            value: candidate,
                        });
                    }
                } else if tracer.enabled() {
                    tracer.emit(GraphEvent::SubstepBegin {
                        label: "Sem melhoria na aresta",
                    });
                    tracer.emit(GraphEvent::EdgeExamined { edge: edge.id });
                    tracer.emit(GraphEvent::EdgeRejected {
                        edge: edge.id,
                        reason: "sem melhoria",
                    });
                }
            }
        }
        if !updated {
            if tracer.enabled() {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Encerramento antecipado",
                });
                tracer.emit(GraphEvent::Note(
                    "Nenhuma aresta relaxada nesta rodada; encerrando antecipadamente.",
                ));
            }
            break;
        }
    }

    if updated {
        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Verifica ciclo negativo",
            });
        }
        for edge in &directed_edges {
            let dist_u = distances[edge.source.index()];
            if dist_u.is_finite() && dist_u + edge.weight < distances[edge.target.index()] {
                if tracer.enabled() {
                    tracer.emit(GraphEvent::SubstepBegin {
                        label: "Ciclo negativo detectado",
                    });
                    tracer.emit(GraphEvent::EdgeRejected {
                        edge: edge.id,
                        reason: "ciclo negativo",
                    });
                    tracer.emit(GraphEvent::NegativeCycle);
                }
                return Err(SearchError::NegativeCycle);
            }
        }
        if tracer.enabled() {
            tracer.emit(GraphEvent::SubstepBegin {
                label: "Nenhum ciclo negativo encontrado",
            });
            tracer.emit(GraphEvent::Note(
                "Verificacao concluida sem ciclo negativo.",
            ));
        }
    }

    if tracer.enabled() {
        tracer.emit(GraphEvent::StepBegin {
            label: "Distancias finais (Bellman-Ford)",
        });
        for node in graph.nodes() {
            if distances[node.index()].is_finite() {
                tracer.emit(GraphEvent::NodeFinalized { node });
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

/// Variante instrumentada de [`bellman_ford_path`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn bellman_ford_path_traced<N, T>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    tracer: &mut T,
) -> Result<Option<SearchPath>, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    bellman_ford_path_with_traced(graph, start, target, |w| *w, tracer)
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
    bellman_ford_path_with_traced(graph, start, target, weight_fn, &mut NoTrace)
}

/// Variante instrumentada de [`bellman_ford_path_with`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn bellman_ford_path_with_traced<N, E, F, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    weight_fn: F,
    tracer: &mut T,
) -> Result<Option<SearchPath>, SearchError>
where
    F: Fn(&E) -> f64,
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }
    if !graph.contains_node(target) {
        return Err(SearchError::NodeNotFound(target));
    }

    let result = bellman_ford_all_with_traced(graph, start, weight_fn, tracer)?;
    let path = result.path_to(target);
    if tracer.enabled() {
        if let Some(ref p) = path {
            tracer.emit(GraphEvent::StepBegin {
                label: "Caminho minimo encontrado (Bellman-Ford)",
            });
            tracer.emit(GraphEvent::PathFound {
                nodes: &p.nodes,
                edges: &p.edges,
                cost: p.total_cost,
            });
        } else {
            tracer.emit(GraphEvent::StepBegin {
                label: "Destino inalcancavel",
            });
            tracer.emit(GraphEvent::Note("Nao ha caminho ate o destino."));
        }
    }
    Ok(path)
}
