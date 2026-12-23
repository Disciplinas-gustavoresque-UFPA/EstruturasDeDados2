use std::collections::VecDeque;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path};
use crate::graph_core::{EdgeId, Graph, NodeId};
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, NoTrace, Requirements, TargetReq, Tracer, WeightReq,
};

/// Metadados declarativos do algoritmo BFS para integracao com consumidores de `graph_trace`.
pub const BFS_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "bfs",
    name: "BFS (Busca em Largura)",
    author: "DharioNewbery",
    description: "Explora o grafo em camadas a partir da origem; menor numero de saltos.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::Ignored,
        needs_source: true,
        needs_target: TargetReq::Optional,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 1,
    },
    params: &[],
};

/// Resultado da execucao de BFS (Busca em Largura) a partir de um vertice de origem.
#[derive(Debug, Clone)]
pub struct BfsResult {
    start: NodeId,
    visit_order: Vec<NodeId>,
    depths: Vec<Option<usize>>,
    prev_node: Vec<Option<NodeId>>,
    prev_edge: Vec<Option<EdgeId>>,
}

impl BfsResult {
    /// Retorna o vertice de origem usado na busca.
    #[inline]
    #[must_use]
    pub fn start(&self) -> NodeId {
        self.start
    }

    /// Retorna os vertices na ordem em que foram visitados pela busca em largura.
    #[inline]
    #[must_use]
    pub fn visit_order(&self) -> &[NodeId] {
        &self.visit_order
    }

    /// Retorna o slice completo de profundidades (numero de saltos) indexado por `NodeId::index()`.
    /// Vertices inalcancaveis possuem `None`.
    #[inline]
    #[must_use]
    pub fn depths(&self) -> &[Option<usize>] {
        &self.depths
    }

    /// Retorna a profundidade (menor numero de saltos) ate `target`, ou `None` se for inalcancavel ou invalido.
    #[must_use]
    pub fn depth(&self, target: NodeId) -> Option<usize> {
        *self.depths.get(target.index())?
    }

    /// Retorna `true` se `target` e alcancavel a partir do vertice de origem.
    #[inline]
    #[must_use]
    pub fn is_reachable(&self, target: NodeId) -> bool {
        self.depth(target).is_some()
    }

    /// Reconstroi o caminho minimo em numero de saltos da origem ate `target`, se alcancavel.
    ///
    /// O campo `total_cost` do [`SearchPath`] retornado representa o numero de saltos (`depth as f64`).
    #[must_use]
    pub fn path_to(&self, target: NodeId) -> Option<SearchPath> {
        let depth = self.depth(target)?;
        reconstruct_path(
            self.start,
            target,
            &self.prev_node,
            &self.prev_edge,
            depth as f64,
        )
    }
}

/// Executa a busca em largura (BFS) a partir de `start` em um grafo qualquer.
///
/// Explora todos os vertices alcancaveis por camadas, calculando a menor profundidade
/// (numero de saltos) e os predecessores para reconstrucao de caminhos minimos.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` nao existir no grafo.
pub fn bfs_all<N, E>(graph: &Graph<N, E>, start: NodeId) -> Result<BfsResult, SearchError> {
    run_bfs(graph, start, None, &mut NoTrace)
}

/// Variante instrumentada de [`bfs_all`] que emite eventos [`GraphEvent`] via `tracer`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` nao existir no grafo.
pub fn bfs_all_traced<N, E, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    tracer: &mut T,
) -> Result<BfsResult, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    run_bfs(graph, start, None, tracer)
}

/// Encontra o caminho minimo em numero de saltos entre `start` e `target` usando BFS.
///
/// Interrompe a busca antecipadamente assim que `target` e descoberto.
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
pub fn bfs_path<N, E>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
) -> Result<Option<SearchPath>, SearchError> {
    bfs_path_traced(graph, start, target, &mut NoTrace)
}

/// Variante instrumentada de [`bfs_path`] que emite eventos [`GraphEvent`] via `tracer`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
pub fn bfs_path_traced<N, E, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    tracer: &mut T,
) -> Result<Option<SearchPath>, SearchError>
where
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

    let result = run_bfs(graph, start, Some(target), tracer)?;
    let path = result.path_to(target);
    if tracer.enabled() {
        if let Some(ref p) = path {
            tracer.emit(GraphEvent::StepBegin {
                label: "Caminho minimo encontrado",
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

fn run_bfs<N, E, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    stop_at: Option<NodeId>,
    tracer: &mut T,
) -> Result<BfsResult, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }

    let n = graph.node_count();
    let mut visit_order = Vec::new();
    let mut depths = vec![None; n];
    let mut prev_node = vec![None; n];
    let mut prev_edge = vec![None; n];
    let mut queue = VecDeque::new();

    depths[start.index()] = Some(0);
    queue.push_back((start, 0));

    if tracer.enabled() {
        tracer.emit(GraphEvent::StepBegin {
            label: "Inicializa fila na origem",
        });
        tracer.emit(GraphEvent::NodeDiscovered { node: start });
        tracer.emit(GraphEvent::NodeValue {
            node: start,
            key: "nivel",
            value: 0.0,
        });
        tracer.emit(GraphEvent::FrontierPush {
            node: start,
            priority: Some(0.0),
        });
    }

    'bfs: while let Some((node, current_depth)) = queue.pop_front() {
        visit_order.push(node);

        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Expande vertice da fila",
            });
            tracer.emit(GraphEvent::FrontierPop { node });
            tracer.emit(GraphEvent::NodeVisited { node });
        }

        for edge in graph.edges_from(node) {
            let next = edge.target();
            if depths[next.index()].is_none() {
                let next_depth = current_depth + 1;
                depths[next.index()] = Some(next_depth);
                prev_node[next.index()] = Some(node);
                prev_edge[next.index()] = Some(edge.id());

                if tracer.enabled() {
                    tracer.emit(GraphEvent::SubstepBegin {
                        label: "Descobre vizinho",
                    });
                    tracer.emit(GraphEvent::EdgeExamined { edge: edge.id() });
                    tracer.emit(GraphEvent::EdgeAccepted { edge: edge.id() });
                    tracer.emit(GraphEvent::NodeDiscovered { node: next });
                    tracer.emit(GraphEvent::NodeValue {
                        node: next,
                        key: "nivel",
                        value: next_depth as f64,
                    });
                }

                if stop_at == Some(next) {
                    visit_order.push(next);
                    if tracer.enabled() {
                        tracer.emit(GraphEvent::SubstepBegin {
                            label: "Destino encontrado",
                        });
                        tracer.emit(GraphEvent::NodeFinalized { node });
                        tracer.emit(GraphEvent::NodeFinalized { node: next });
                    }
                    break 'bfs;
                }

                queue.push_back((next, next_depth));
                if tracer.enabled() {
                    tracer.emit(GraphEvent::FrontierPush {
                        node: next,
                        priority: Some(next_depth as f64),
                    });
                }
            } else if tracer.enabled() {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Vizinho ja visitado",
                });
                tracer.emit(GraphEvent::EdgeExamined { edge: edge.id() });
                tracer.emit(GraphEvent::EdgeRejected {
                    edge: edge.id(),
                    reason: "ja visitado",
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

    Ok(BfsResult {
        start,
        visit_order,
        depths,
        prev_node,
        prev_edge,
    })
}
