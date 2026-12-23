use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path, validate_non_negative_weight};
use crate::graph_core::{EdgeId, Graph, NodeId};
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, NoTrace, Requirements, TargetReq, Tracer, WeightReq,
};

/// Metadados declarativos do algoritmo de Dijkstra para integracao com consumidores de `graph_trace`.
pub const DIJKSTRA_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "dijkstra",
    name: "Dijkstra",
    author: "DharioNewbery",
    description: "Menor caminho a partir da origem para grafos com pesos >= 0.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::NonNegative,
        needs_source: true,
        needs_target: TargetReq::Optional,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 1,
    },
    params: &[],
};

#[derive(Copy, Clone, Debug)]
struct HeapEntry {
    cost: f64,
    node: NodeId,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cost.total_cmp(&other.cost) == Ordering::Equal && self.node == other.node
    }
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Inverte a comparacao para usar BinaryHeap como min-heap
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Resultado da execucao de Dijkstra a partir de um vertice de origem.
#[derive(Debug, Clone)]
pub struct DijkstraResult {
    start: NodeId,
    distances: Vec<f64>,
    prev_node: Vec<Option<NodeId>>,
    prev_edge: Vec<Option<EdgeId>>,
}

impl DijkstraResult {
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

/// Executa o algoritmo de Dijkstra a partir de `start` em um grafo com pesos `f64`.
pub fn dijkstra_all<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
) -> Result<DijkstraResult, SearchError> {
    dijkstra_all_with(graph, start, |w| *w)
}

/// Executa o algoritmo de Dijkstra a partir de `start`, extraindo o custo de cada aresta com `weight_fn`.
pub fn dijkstra_all_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    weight_fn: F,
) -> Result<DijkstraResult, SearchError>
where
    F: Fn(&E) -> f64,
{
    run_dijkstra(graph, start, None, weight_fn, &mut NoTrace)
}

/// Variante instrumentada de [`dijkstra_all`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn dijkstra_all_traced<N, T>(
    graph: &Graph<N, f64>,
    start: NodeId,
    tracer: &mut T,
) -> Result<DijkstraResult, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    run_dijkstra(graph, start, None, |w| *w, tracer)
}

/// Variante instrumentada de [`dijkstra_all_with`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn dijkstra_all_with_traced<N, E, F, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    weight_fn: F,
    tracer: &mut T,
) -> Result<DijkstraResult, SearchError>
where
    F: Fn(&E) -> f64,
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    run_dijkstra(graph, start, None, weight_fn, tracer)
}

/// Encontra o caminho minimo entre `start` e `target` em um grafo com pesos `f64`.
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
pub fn dijkstra_path<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
) -> Result<Option<SearchPath>, SearchError> {
    dijkstra_path_with(graph, start, target, |w| *w)
}

/// Variante instrumentada de [`dijkstra_path`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn dijkstra_path_traced<N, T>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    tracer: &mut T,
) -> Result<Option<SearchPath>, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    dijkstra_path_with_traced(graph, start, target, |w| *w, tracer)
}

/// Encontra o caminho minimo entre `start` e `target` extraindo custos com `weight_fn`.
/// Interrompe a busca assim que `target` e finalizado na fila de prioridade.
pub fn dijkstra_path_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    weight_fn: F,
) -> Result<Option<SearchPath>, SearchError>
where
    F: Fn(&E) -> f64,
{
    dijkstra_path_with_traced(graph, start, target, weight_fn, &mut NoTrace)
}

/// Variante instrumentada de [`dijkstra_path_with`] que emite eventos [`GraphEvent`] via `tracer`.
pub fn dijkstra_path_with_traced<N, E, F, T>(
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
    if start == target {
        let path = SearchPath::new(vec![start], Vec::new(), 0.0);
        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Origem igual ao destino",
            });
            tracer.emit(GraphEvent::PathFound {
                nodes: &path.nodes,
                edges: &path.edges,
                cost: path.total_cost,
            });
        }
        return Ok(Some(path));
    }

    let result = run_dijkstra(graph, start, Some(target), weight_fn, tracer)?;
    let path = result.path_to(target);
    if tracer.enabled() {
        if let Some(ref p) = path {
            tracer.emit(GraphEvent::StepBegin {
                label: "Caminho minimo encontrado (Dijkstra)",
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

fn run_dijkstra<N, E, F, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    stop_at: Option<NodeId>,
    weight_fn: F,
    tracer: &mut T,
) -> Result<DijkstraResult, SearchError>
where
    F: Fn(&E) -> f64,
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }

    let n = graph.node_count();
    let mut distances = vec![f64::INFINITY; n];
    let mut prev_node = vec![None; n];
    let mut prev_edge = vec![None; n];
    let mut heap = BinaryHeap::new();

    distances[start.index()] = 0.0;
    heap.push(HeapEntry {
        cost: 0.0,
        node: start,
    });

    if tracer.enabled() {
        tracer.emit(GraphEvent::StepBegin {
            label: "Inicializa Dijkstra na origem",
        });
        tracer.emit(GraphEvent::NodeDiscovered { node: start });
        tracer.emit(GraphEvent::NodeValue {
            node: start,
            key: "d",
            value: 0.0,
        });
        tracer.emit(GraphEvent::FrontierPush {
            node: start,
            priority: Some(0.0),
        });
    }

    while let Some(HeapEntry { cost, node }) = heap.pop() {
        if cost > distances[node.index()] {
            if tracer.enabled() {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Descarta entrada obsoleta da heap",
                });
                tracer.emit(GraphEvent::FrontierPop { node });
                tracer.emit(GraphEvent::Note(
                    "Entrada obsoleta na fila de prioridade descartada.",
                ));
            }
            continue;
        }

        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Expande vertice de menor distancia",
            });
            tracer.emit(GraphEvent::FrontierPop { node });
            tracer.emit(GraphEvent::NodeVisited { node });
        }

        if stop_at == Some(node) {
            if tracer.enabled() {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Destino alcancado",
                });
                tracer.emit(GraphEvent::NodeFinalized { node });
            }
            break;
        }

        for edge in graph.edges_from(node) {
            let weight = validate_non_negative_weight(edge.id(), weight_fn(edge.weight()))?;
            let next = edge.target();
            let next_cost = cost + weight;

            if next_cost < distances[next.index()] {
                distances[next.index()] = next_cost;
                prev_node[next.index()] = Some(node);
                prev_edge[next.index()] = Some(edge.id());
                heap.push(HeapEntry {
                    cost: next_cost,
                    node: next,
                });

                if tracer.enabled() {
                    tracer.emit(GraphEvent::SubstepBegin {
                        label: "Relaxa aresta (menor distancia)",
                    });
                    tracer.emit(GraphEvent::EdgeExamined { edge: edge.id() });
                    tracer.emit(GraphEvent::EdgeRelaxed {
                        edge: edge.id(),
                        new_value: next_cost,
                    });
                    tracer.emit(GraphEvent::NodeDiscovered { node: next });
                    tracer.emit(GraphEvent::NodeValue {
                        node: next,
                        key: "d",
                        value: next_cost,
                    });
                    tracer.emit(GraphEvent::FrontierPush {
                        node: next,
                        priority: Some(next_cost),
                    });
                }
            } else if tracer.enabled() {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Descarta aresta (sem melhoria)",
                });
                tracer.emit(GraphEvent::EdgeExamined { edge: edge.id() });
                tracer.emit(GraphEvent::EdgeRejected {
                    edge: edge.id(),
                    reason: "sem melhoria",
                });
            }
        }

        if tracer.enabled() {
            tracer.emit(GraphEvent::SubstepBegin {
                label: "Finaliza vertice",
            });
            tracer.emit(GraphEvent::NodeFinalized { node });
        }
    }

    Ok(DijkstraResult {
        start,
        distances,
        prev_node,
        prev_edge,
    })
}
