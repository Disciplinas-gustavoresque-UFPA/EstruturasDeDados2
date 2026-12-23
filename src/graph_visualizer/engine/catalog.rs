//! Catalogo de algoritmos registrados no visualizador.
//!
//! Cada entrada associa uma ficha declarativa [`AlgorithmInfo`] a uma funcao
//! executora que produz um [`AlgorithmOutcome`] com passos [`TraceStep`].

use crate::floyd_warshall::floyd_warshall;
use crate::graph_algorithms::{
    AcoConfig, aco_search, astar_search, bellman_ford_all, bellman_ford_path, bfs_all, bfs_path,
    dijkstra_all, dijkstra_path, dinic, edmonds_karp, kruskal, prim,
};
use crate::graph_core::{Graph, NodeId};
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, ParamSpec, Requirements, TargetReq, TraceRecorder,
    TraceStep, Tracer, WeightReq,
};
use crate::graph_visualizer::engine::params::RunParams;

/// Resultado da execucao de um algoritmo no visualizador.
#[derive(Clone, Debug)]
pub struct AlgorithmOutcome {
    pub summary: String,
    pub steps: Vec<TraceStep>,
    pub is_error: bool,
}

impl AlgorithmOutcome {
    #[must_use]
    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            summary: msg.into(),
            steps: Vec::new(),
            is_error: true,
        }
    }
}

/// Funcao executora registrada para um algoritmo.
pub type AlgorithmRunner = fn(&Graph<String, f64>, &[[f32; 2]], &RunParams) -> AlgorithmOutcome;

/// Entrada individual do catalogo de algoritmos.
#[derive(Copy, Clone)]
pub struct AlgorithmEntry {
    pub info: &'static AlgorithmInfo,
    pub runner: AlgorithmRunner,
}

/// Catalogo de algoritmos disponiveis no aplicativo.
pub struct AlgorithmCatalog {
    entries: Vec<AlgorithmEntry>,
}

impl AlgorithmCatalog {
    /// Cria o catalogo padrao com todos os algoritmos de grafo do repositorio.
    #[must_use]
    pub fn builtin() -> Self {
        Self {
            entries: vec![
                AlgorithmEntry {
                    info: &BFS_INFO,
                    runner: run_bfs,
                },
                AlgorithmEntry {
                    info: &DIJKSTRA_INFO,
                    runner: run_dijkstra,
                },
                AlgorithmEntry {
                    info: &BELLMAN_FORD_INFO,
                    runner: run_bellman_ford,
                },
                AlgorithmEntry {
                    info: &ASTAR_INFO,
                    runner: run_astar,
                },
                AlgorithmEntry {
                    info: &ACO_INFO,
                    runner: run_aco,
                },
                AlgorithmEntry {
                    info: &PRIM_INFO,
                    runner: run_prim,
                },
                AlgorithmEntry {
                    info: &KRUSKAL_INFO,
                    runner: run_kruskal,
                },
                AlgorithmEntry {
                    info: &EDMONDS_KARP_INFO,
                    runner: run_edmonds_karp,
                },
                AlgorithmEntry {
                    info: &DINIC_INFO,
                    runner: run_dinic,
                },
                AlgorithmEntry {
                    info: &FLOYD_WARSHALL_INFO,
                    runner: run_floyd_warshall,
                },
            ],
        }
    }

    #[must_use]
    pub fn entries(&self) -> &[AlgorithmEntry] {
        &self.entries
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<&AlgorithmEntry> {
        self.entries.iter().find(|e| e.info.id == id)
    }
}

impl Default for AlgorithmCatalog {
    fn default() -> Self {
        Self::builtin()
    }
}

// ============================================================================
// Fichas declarativas dos algoritmos
// ============================================================================

const BFS_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "bfs",
    name: "BFS (Busca em Largura)",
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

const DIJKSTRA_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "dijkstra",
    name: "Dijkstra",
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

const BELLMAN_FORD_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "bellman_ford",
    name: "Bellman-Ford",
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

const ASTAR_HEURISTICS: &[&str] = &["Euclidiana (tela)", "Manhattan (tela)", "Zero (Dijkstra)"];
const ASTAR_PARAMS: &[ParamSpec] = &[
    ParamSpec::Choice {
        id: "heuristic",
        label: "Heuristica",
        options: ASTAR_HEURISTICS,
        default: 0,
    },
    ParamSpec::Float {
        id: "scale",
        label: "Escala da heuristica",
        min: 0.0,
        max: 20.0,
        default: 1.0,
    },
];

const ASTAR_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "astar",
    name: "A* (Busca Informada)",
    description: "Busca heuristica entre origem e destino em grafos com pesos >= 0.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::NonNegative,
        needs_source: true,
        needs_target: TargetReq::Required,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 1,
    },
    params: ASTAR_PARAMS,
};

const ACO_PARAMS: &[ParamSpec] = &[
    ParamSpec::Int {
        id: "num_ants",
        label: "Formigas",
        min: 1,
        max: 200,
        default: 20,
    },
    ParamSpec::Int {
        id: "iterations",
        label: "Iteracoes",
        min: 1,
        max: 300,
        default: 40,
    },
    ParamSpec::Float {
        id: "alpha",
        label: "Alpha (feromonio)",
        min: 0.0,
        max: 5.0,
        default: 1.0,
    },
    ParamSpec::Float {
        id: "beta",
        label: "Beta (heuristica)",
        min: 0.0,
        max: 5.0,
        default: 2.0,
    },
    ParamSpec::Float {
        id: "evaporation_rate",
        label: "Evaporacao",
        min: 0.05,
        max: 0.95,
        default: 0.5,
    },
    ParamSpec::Float {
        id: "q",
        label: "Deposito Q",
        min: 1.0,
        max: 500.0,
        default: 100.0,
    },
    ParamSpec::Seed {
        id: "seed",
        label: "Semente",
    },
];

const ACO_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "aco",
    name: "ACO (Colonia de Formigas)",
    description: "Metaheuristica probabilistica baseada em trilhas de feromonio.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::NonNegative,
        needs_source: true,
        needs_target: TargetReq::Required,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 2,
    },
    params: ACO_PARAMS,
};

const PRIM_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "prim",
    name: "Prim (MST)",
    description: "Arvore (ou floresta) geradora minima em grafos nao orientados.",
    requirements: Requirements {
        direction: DirectionReq::UndirectedOnly,
        weights: WeightReq::Finite,
        needs_source: false,
        needs_target: TargetReq::None,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 1,
    },
    params: &[],
};

const KRUSKAL_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "kruskal",
    name: "Kruskal (MST)",
    description: "Arvore (ou floresta) geradora minima ordenando arestas por peso.",
    requirements: Requirements {
        direction: DirectionReq::UndirectedOnly,
        weights: WeightReq::Finite,
        needs_source: false,
        needs_target: TargetReq::None,
        distinct_endpoints: false,
        warn_undirected_negative: false,
        min_nodes: 1,
    },
    params: &[],
};

const EDMONDS_KARP_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "edmonds_karp",
    name: "Edmonds-Karp (Fluxo Maximo)",
    description: "Fluxo maximo e corte minimo via caminhos de aumento BFS.",
    requirements: Requirements {
        direction: DirectionReq::DirectedOnly,
        weights: WeightReq::IntegerCapacity,
        needs_source: true,
        needs_target: TargetReq::Required,
        distinct_endpoints: true,
        warn_undirected_negative: false,
        min_nodes: 2,
    },
    params: &[],
};

const DINIC_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "dinic",
    name: "Dinic (Fluxo Maximo)",
    description: "Fluxo maximo e corte minimo via grafo de niveis e fluxo bloqueante.",
    requirements: Requirements {
        direction: DirectionReq::DirectedOnly,
        weights: WeightReq::IntegerCapacity,
        needs_source: true,
        needs_target: TargetReq::Required,
        distinct_endpoints: true,
        warn_undirected_negative: false,
        min_nodes: 2,
    },
    params: &[],
};

const FLOYD_WARSHALL_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "floyd_warshall",
    name: "Floyd-Warshall (Todos os Pares)",
    description: "Menores distancias entre todos os pares de vertices.",
    requirements: Requirements {
        direction: DirectionReq::Any,
        weights: WeightReq::Finite,
        needs_source: false,
        needs_target: TargetReq::Optional,
        distinct_endpoints: false,
        warn_undirected_negative: true,
        min_nodes: 1,
    },
    params: &[],
};

// ============================================================================
// Executores (conectam cada modulo oficial ao TraceRecorder)
// ============================================================================

fn run_bfs(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let Some(start) = params.source else {
        return AlgorithmOutcome::error("Selecione um vertice de origem.");
    };

    let mut rec = TraceRecorder::new();

    if let Some(target) = params.target {
        match bfs_path(graph, start, target) {
            Ok(Some(path)) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Resultado BFS",
                });
                rec.emit(GraphEvent::PathFound {
                    nodes: &path.nodes,
                    edges: &path.edges,
                    cost: path.total_cost,
                });
                AlgorithmOutcome {
                    summary: format!("Caminho encontrado com {} salto(s).", path.hop_count()),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Ok(None) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Destino inalcancavel",
                });
                rec.emit(GraphEvent::NodeFinalized { node: start });
                rec.emit(GraphEvent::Note("Nao ha caminho ate o destino."));
                AlgorithmOutcome {
                    summary: String::from("Destino inalcancavel a partir da origem."),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Err(err) => AlgorithmOutcome::error(err.to_string()),
        }
    } else {
        match bfs_all(graph, start) {
            Ok(res) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Resultado BFS",
                });
                for &node in res.visit_order() {
                    rec.emit(GraphEvent::NodeFinalized { node });
                    if let Some(d) = res.depth(node) {
                        rec.emit(GraphEvent::NodeValue {
                            node,
                            key: "nivel",
                            value: d as f64,
                        });
                    }
                }
                AlgorithmOutcome {
                    summary: format!(
                        "{} vertice(s) alcancavel(is) a partir da origem.",
                        res.visit_order().len()
                    ),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Err(err) => AlgorithmOutcome::error(err.to_string()),
        }
    }
}

fn run_dijkstra(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let Some(start) = params.source else {
        return AlgorithmOutcome::error("Selecione um vertice de origem.");
    };

    let mut rec = TraceRecorder::new();

    if let Some(target) = params.target {
        match dijkstra_path(graph, start, target) {
            Ok(Some(path)) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Caminho minimo (Dijkstra)",
                });
                rec.emit(GraphEvent::PathFound {
                    nodes: &path.nodes,
                    edges: &path.edges,
                    cost: path.total_cost,
                });
                AlgorithmOutcome {
                    summary: format!(
                        "Menor custo: {:.2} ({} aresta(s)).",
                        path.total_cost,
                        path.hop_count()
                    ),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Ok(None) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Destino inalcancavel",
                });
                rec.emit(GraphEvent::NodeFinalized { node: start });
                AlgorithmOutcome {
                    summary: String::from("Destino inalcancavel."),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Err(err) => AlgorithmOutcome::error(err.to_string()),
        }
    } else {
        match dijkstra_all(graph, start) {
            Ok(res) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Distancias minimas (Dijkstra)",
                });
                let mut reachable = 0;
                for node in graph.nodes() {
                    if let Some(d) = res.distance(node)
                        && d.is_finite()
                    {
                        reachable += 1;
                        rec.emit(GraphEvent::NodeFinalized { node });
                        rec.emit(GraphEvent::NodeValue {
                            node,
                            key: "d",
                            value: d,
                        });
                    }
                }
                AlgorithmOutcome {
                    summary: format!("Distancias calculadas para {reachable} vertice(s)."),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Err(err) => AlgorithmOutcome::error(err.to_string()),
        }
    }
}

fn run_bellman_ford(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let Some(start) = params.source else {
        return AlgorithmOutcome::error("Selecione um vertice de origem.");
    };

    let mut rec = TraceRecorder::new();

    if let Some(target) = params.target {
        match bellman_ford_path(graph, start, target) {
            Ok(Some(path)) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Caminho minimo (Bellman-Ford)",
                });
                rec.emit(GraphEvent::PathFound {
                    nodes: &path.nodes,
                    edges: &path.edges,
                    cost: path.total_cost,
                });
                AlgorithmOutcome {
                    summary: format!("Menor custo: {:.2}.", path.total_cost),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Ok(None) => AlgorithmOutcome {
                summary: String::from("Destino inalcancavel."),
                steps: Vec::new(),
                is_error: false,
            },
            Err(err) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Erro Bellman-Ford",
                });
                rec.emit(GraphEvent::NegativeCycle);
                AlgorithmOutcome {
                    summary: err.to_string(),
                    steps: rec.into_steps(),
                    is_error: true,
                }
            }
        }
    } else {
        match bellman_ford_all(graph, start) {
            Ok(res) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Distancias (Bellman-Ford)",
                });
                for node in graph.nodes() {
                    if let Some(d) = res.distance(node)
                        && d.is_finite()
                    {
                        rec.emit(GraphEvent::NodeFinalized { node });
                        rec.emit(GraphEvent::NodeValue {
                            node,
                            key: "d",
                            value: d,
                        });
                    }
                }
                AlgorithmOutcome {
                    summary: String::from("Bellman-Ford concluido sem ciclos negativos."),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
            Err(err) => {
                rec.emit(GraphEvent::StepBegin {
                    label: "Ciclo negativo",
                });
                rec.emit(GraphEvent::NegativeCycle);
                AlgorithmOutcome {
                    summary: err.to_string(),
                    steps: rec.into_steps(),
                    is_error: true,
                }
            }
        }
    }
}

fn run_astar(
    graph: &Graph<String, f64>,
    positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let (Some(start), Some(target)) = (params.source, params.target) else {
        return AlgorithmOutcome::error("Selecione origem e destino para o A*.");
    };

    let heuristic_kind = params.get_choice("heuristic", 0);
    let scale = params.get_float("scale", 1.0).max(0.0);

    let heuristic = |a: NodeId, b: NodeId| -> f64 {
        if heuristic_kind == 2 {
            return 0.0;
        }
        let pa = positions.get(a.index()).copied().unwrap_or([0.0, 0.0]);
        let pb = positions.get(b.index()).copied().unwrap_or([0.0, 0.0]);
        let dx = f64::from(pa[0] - pb[0]);
        let dy = f64::from(pa[1] - pb[1]);
        let raw = if heuristic_kind == 1 {
            dx.abs() + dy.abs()
        } else {
            (dx * dx + dy * dy).sqrt()
        };
        raw * scale
    };

    let mut rec = TraceRecorder::new();
    match astar_search(graph, start, target, heuristic) {
        Ok(res) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Resultado A*",
            });
            for (idx, &g) in res.g_scores().iter().enumerate() {
                if g.is_finite() {
                    let node = NodeId::new(idx);
                    rec.emit(GraphEvent::NodeDiscovered { node });
                    rec.emit(GraphEvent::NodeValue {
                        node,
                        key: "g",
                        value: g,
                    });
                }
            }
            if let Some(path) = res.path() {
                rec.emit(GraphEvent::PathFound {
                    nodes: &path.nodes,
                    edges: &path.edges,
                    cost: path.total_cost,
                });
                AlgorithmOutcome {
                    summary: format!(
                        "Custo: {:.2} | nos expandidos: {}.",
                        path.total_cost,
                        res.expanded_nodes()
                    ),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            } else {
                AlgorithmOutcome {
                    summary: format!(
                        "Destino inalcancavel (expandidos: {}).",
                        res.expanded_nodes()
                    ),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
        }
        Err(err) => AlgorithmOutcome::error(err.to_string()),
    }
}

fn run_aco(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let (Some(start), Some(target)) = (params.source, params.target) else {
        return AlgorithmOutcome::error("Selecione origem e destino para o ACO.");
    };

    let config = AcoConfig {
        num_ants: params.get_int("num_ants", 20).max(1) as usize,
        iterations: params.get_int("iterations", 40).max(1) as usize,
        alpha: params.get_float("alpha", 1.0),
        beta: params.get_float("beta", 2.0),
        evaporation_rate: params.get_float("evaporation_rate", 0.5),
        q: params.get_float("q", 100.0),
        seed: params.get_seed("seed"),
        ..AcoConfig::default()
    };

    let mut rec = TraceRecorder::new();
    match aco_search(graph, start, target, &config) {
        Ok(res) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Mapa de feromonios e melhor rota (ACO)",
            });
            rec.emit(GraphEvent::EdgeValues {
                key: "feromonio",
                values: res.pheromones(),
            });
            if let Some(path) = res.best_path() {
                rec.emit(GraphEvent::PathFound {
                    nodes: &path.nodes,
                    edges: &path.edges,
                    cost: path.total_cost,
                });
                AlgorithmOutcome {
                    summary: format!(
                        "Melhor custo: {:.2} em {} iteracoes.",
                        path.total_cost,
                        res.iterations_run()
                    ),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            } else {
                AlgorithmOutcome {
                    summary: String::from("Nenhuma formiga alcancou o destino."),
                    steps: rec.into_steps(),
                    is_error: false,
                }
            }
        }
        Err(err) => AlgorithmOutcome::error(err.to_string()),
    }
}

fn run_prim(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    _params: &RunParams,
) -> AlgorithmOutcome {
    run_mst(graph, prim(graph), "Prim")
}

fn run_kruskal(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    _params: &RunParams,
) -> AlgorithmOutcome {
    run_mst(graph, kruskal(graph), "Kruskal")
}

fn run_mst(
    graph: &Graph<String, f64>,
    result: Result<crate::graph_algorithms::SpanningForest, crate::graph_algorithms::SearchError>,
    name: &str,
) -> AlgorithmOutcome {
    let mut rec = TraceRecorder::new();
    match result {
        Ok(forest) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Floresta geradora minima",
            });
            for &edge in &forest.edges {
                rec.emit(GraphEvent::EdgeAccepted { edge });
                if let Some((u, v)) = graph.edge_endpoints(edge) {
                    rec.emit(GraphEvent::NodeFinalized { node: u });
                    rec.emit(GraphEvent::NodeFinalized { node: v });
                }
            }
            let kind = if forest.is_spanning_tree() {
                "Arvore"
            } else {
                "Floresta"
            };
            AlgorithmOutcome {
                summary: format!(
                    "{name}: {kind} com {} aresta(s), custo total {:.2}, {} componente(s).",
                    forest.edge_count(),
                    forest.total_cost,
                    forest.components
                ),
                steps: rec.into_steps(),
                is_error: false,
            }
        }
        Err(err) => AlgorithmOutcome::error(err.to_string()),
    }
}

fn run_edmonds_karp(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    run_flow(graph, params, "Edmonds-Karp", false)
}

fn run_dinic(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    run_flow(graph, params, "Dinic", true)
}

fn run_flow(
    graph: &Graph<String, f64>,
    params: &RunParams,
    name: &str,
    use_dinic: bool,
) -> AlgorithmOutcome {
    let (Some(source), Some(sink)) = (params.source, params.target) else {
        return AlgorithmOutcome::error("Selecione fonte e sumidouro.");
    };

    let mut cap_graph =
        Graph::with_capacity(graph.direction(), graph.node_count(), graph.edge_count());
    for node in graph.nodes() {
        let label = graph
            .node_weight(node)
            .cloned()
            .unwrap_or_else(|| node.index().to_string());
        cap_graph.add_node(label);
    }
    for edge in graph.edges() {
        let cap = (*edge.weight()).round().max(0.0) as u64;
        let _ = cap_graph.add_edge(edge.source(), edge.target(), cap);
    }

    let result = if use_dinic {
        dinic(&cap_graph, source, sink)
    } else {
        edmonds_karp(&cap_graph, source, sink)
    };

    let mut rec = TraceRecorder::new();
    match result {
        Ok(flow) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Fluxo maximo e corte minimo",
            });
            for edge in cap_graph.edges() {
                if let Some(f) = flow.edge_flow(edge.id()) {
                    rec.emit(GraphEvent::EdgeValue {
                        edge: edge.id(),
                        key: "fluxo",
                        value: f as f64,
                    });
                    if f > 0 {
                        rec.emit(GraphEvent::EdgeAccepted { edge: edge.id() });
                    }
                }
            }
            for &cut_edge in flow.min_cut_edges() {
                rec.emit(GraphEvent::EdgeRejected {
                    edge: cut_edge,
                    reason: "corte minimo",
                });
            }
            for node in flow.min_cut_source_side() {
                rec.emit(GraphEvent::NodeFinalized { node });
            }
            AlgorithmOutcome {
                summary: format!(
                    "{name}: fluxo maximo = {} | {} aresta(s) no corte minimo.",
                    flow.value(),
                    flow.min_cut_edges().len()
                ),
                steps: rec.into_steps(),
                is_error: false,
            }
        }
        Err(err) => AlgorithmOutcome::error(err.to_string()),
    }
}

fn run_floyd_warshall(
    graph: &Graph<String, f64>,
    _positions: &[[f32; 2]],
    params: &RunParams,
) -> AlgorithmOutcome {
    let mut rec = TraceRecorder::new();
    match floyd_warshall(graph) {
        Ok(paths) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Matriz de menores distancias (Floyd-Warshall)",
            });
            for i in graph.nodes() {
                for j in graph.nodes() {
                    if let Some(d) = paths.distance(i, j) {
                        rec.emit(GraphEvent::MatrixCell {
                            row: i,
                            col: j,
                            value: d,
                        });
                    }
                }
            }
            if let (Some(u), Some(v)) = (params.source, params.target)
                && let Some(nodes) = paths.path(u, v)
                && let Some(cost) = paths.distance(u, v)
            {
                let edges: Vec<_> = nodes
                    .windows(2)
                    .filter_map(|p| graph.find_edge(p[0], p[1]))
                    .collect();
                rec.emit(GraphEvent::PathFound {
                    nodes: &nodes,
                    edges: &edges,
                    cost,
                });
            }
            AlgorithmOutcome {
                summary: format!(
                    "Matriz {}x{} calculada sem ciclos negativos.",
                    paths.node_count(),
                    paths.node_count()
                ),
                steps: rec.into_steps(),
                is_error: false,
            }
        }
        Err(err) => {
            rec.emit(GraphEvent::StepBegin {
                label: "Erro Floyd-Warshall",
            });
            rec.emit(GraphEvent::NegativeCycle);
            AlgorithmOutcome {
                summary: err.to_string(),
                steps: rec.into_steps(),
                is_error: true,
            }
        }
    }
}
