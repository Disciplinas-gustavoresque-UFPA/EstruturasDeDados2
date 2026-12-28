use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, validate_non_negative_weight};
use crate::graph_core::{EdgeId, Graph, NodeId};
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, NoTrace, ParamSpec, Requirements, TargetReq, Tracer,
    WeightReq,
};

const MIN_COST_EPSILON: f64 = 1e-9;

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

/// Metadados declarativos do algoritmo ACO para integracao com consumidores de `graph_trace`.
pub const ACO_INFO: AlgorithmInfo = AlgorithmInfo {
    id: "aco",
    name: "ACO (Colonia de Formigas)",
    author: "DharioNewbery",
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

/// Parametros de configuracao do algoritmo Ant Colony Optimization (ACO).
#[derive(Debug, Clone, PartialEq)]
pub struct AcoConfig {
    /// Numero de formigas lancadas por iteracao.
    pub num_ants: usize,
    /// Numero maximo de iteracoes da colonia.
    pub iterations: usize,
    /// Influencia do feromonio na escolha de arestas (alpha >= 0).
    pub alpha: f64,
    /// Influencia da heuristica 1/custo na escolha de arestas (beta >= 0).
    pub beta: f64,
    /// Taxa de evaporacao de feromonio a cada iteracao (0 < rho < 1).
    pub evaporation_rate: f64,
    /// Constante de deposito de feromonio Q (> 0).
    pub q: f64,
    /// Nivel inicial de feromonio em cada aresta (> 0).
    pub initial_pheromone: f64,
    /// Limite minimo de feromonio para evitar estagnacao numerica (> 0).
    pub min_pheromone: f64,
    /// Seed opcional para execucao deterministica.
    pub seed: Option<u64>,
}

impl Default for AcoConfig {
    fn default() -> Self {
        Self {
            num_ants: 20,
            iterations: 100,
            alpha: 1.0,
            beta: 2.0,
            evaporation_rate: 0.5,
            q: 100.0,
            initial_pheromone: 1.0,
            min_pheromone: 1e-6,
            seed: None,
        }
    }
}

impl AcoConfig {
    /// Valida todos os parametros da configuracao.
    pub fn validate(&self) -> Result<(), SearchError> {
        if self.num_ants == 0 {
            return Err(SearchError::InvalidParameter(
                "num_ants deve ser maior que zero",
            ));
        }
        if self.iterations == 0 {
            return Err(SearchError::InvalidParameter(
                "iterations deve ser maior que zero",
            ));
        }
        if !self.alpha.is_finite() || self.alpha < 0.0 {
            return Err(SearchError::InvalidParameter(
                "alpha deve ser finito e nao negativo",
            ));
        }
        if !self.beta.is_finite() || self.beta < 0.0 {
            return Err(SearchError::InvalidParameter(
                "beta deve ser finito e nao negativo",
            ));
        }
        if !self.evaporation_rate.is_finite()
            || self.evaporation_rate <= 0.0
            || self.evaporation_rate >= 1.0
        {
            return Err(SearchError::InvalidParameter(
                "evaporation_rate deve estar no intervalo (0.0, 1.0)",
            ));
        }
        if !self.q.is_finite() || self.q <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "q deve ser finito e maior que zero",
            ));
        }
        if !self.initial_pheromone.is_finite() || self.initial_pheromone <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "initial_pheromone deve ser finito e maior que zero",
            ));
        }
        if !self.min_pheromone.is_finite() || self.min_pheromone <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "min_pheromone deve ser finito e maior que zero",
            ));
        }
        Ok(())
    }
}

/// Resultado completo da execucao do ACO.
#[derive(Debug, Clone)]
pub struct AcoResult {
    best_path: Option<SearchPath>,
    pheromones: Vec<f64>,
    iterations_run: usize,
    best_cost_history: Vec<Option<f64>>,
}

impl AcoResult {
    /// Retorna o melhor caminho encontrado pela colonia, se o destino foi alcancado.
    #[inline]
    #[must_use]
    pub fn best_path(&self) -> Option<&SearchPath> {
        self.best_path.as_ref()
    }

    /// Consome o resultado retornando o melhor caminho encontrado.
    #[inline]
    #[must_use]
    pub fn into_best_path(self) -> Option<SearchPath> {
        self.best_path
    }

    /// Retorna o vetor final de feromonios indexado por `EdgeId::index()`.
    #[inline]
    #[must_use]
    pub fn pheromones(&self) -> &[f64] {
        &self.pheromones
    }

    /// Retorna o nivel final de feromonio da aresta `edge`, se valida.
    #[inline]
    #[must_use]
    pub fn pheromone(&self, edge: EdgeId) -> Option<f64> {
        self.pheromones.get(edge.index()).copied()
    }

    /// Retorna quantas iteracoes foram executadas.
    #[inline]
    #[must_use]
    pub fn iterations_run(&self) -> usize {
        self.iterations_run
    }

    /// Retorna o historico do melhor custo acumulado ao fim de cada iteracao.
    #[inline]
    #[must_use]
    pub fn best_cost_history(&self) -> &[Option<f64>] {
        &self.best_cost_history
    }
}

/// Executa o ACO entre `start` e `target` em um grafo com pesos `f64`, retornando o resultado completo.
pub fn aco_search<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
) -> Result<AcoResult, SearchError> {
    aco_search_with(graph, start, target, config, |w| *w)
}

/// Executa o ACO entre `start` e `target` extraindo o custo de cada aresta com `weight_fn`.
pub fn aco_search_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
    weight_fn: F,
) -> Result<AcoResult, SearchError>
where
    F: Fn(&E) -> f64,
{
    aco_search_with_traced(graph, start, target, config, weight_fn, &mut NoTrace)
}

/// Variante instrumentada de [`aco_search`] que emite eventos [`GraphEvent`] a cada iteracao.
pub fn aco_search_traced<N, T>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
    tracer: &mut T,
) -> Result<AcoResult, SearchError>
where
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    aco_search_with_traced(graph, start, target, config, |w| *w, tracer)
}

/// Variante instrumentada de [`aco_search_with`] que emite eventos [`GraphEvent`] a cada iteracao.
pub fn aco_search_with_traced<N, E, F, T>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
    weight_fn: F,
    tracer: &mut T,
) -> Result<AcoResult, SearchError>
where
    F: Fn(&E) -> f64,
    T: for<'a> Tracer<GraphEvent<'a>>,
{
    config.validate()?;

    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }
    if !graph.contains_node(target) {
        return Err(SearchError::NodeNotFound(target));
    }

    let edge_count = graph.edge_count();
    let mut costs = vec![0.0_f64; edge_count];
    for edge in graph.edges() {
        let weight = validate_non_negative_weight(edge.id(), weight_fn(edge.weight()))?;
        costs[edge.id().index()] = weight;
    }

    let mut pheromones = vec![config.initial_pheromone; edge_count];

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
        return Ok(AcoResult {
            best_path: Some(path),
            pheromones,
            iterations_run: 0,
            best_cost_history: Vec::new(),
        });
    }

    if tracer.enabled() {
        tracer.emit(GraphEvent::StepBegin {
            label: "Inicializa feromonios (ACO)",
        });
        tracer.emit(GraphEvent::NodeDiscovered { node: start });
        tracer.emit(GraphEvent::NodeDiscovered { node: target });
        tracer.emit(GraphEvent::EdgeValues {
            key: "feromonio",
            values: &pheromones,
        });
    }

    let mut rng = match config.seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => StdRng::from_entropy(),
    };

    let mut best_path: Option<SearchPath> = None;
    let mut best_cost_history = Vec::with_capacity(config.iterations);
    let mut deposits = vec![0.0_f64; edge_count];

    for iter in 0..config.iterations {
        deposits.fill(0.0);
        let mut iter_best: Option<SearchPath> = None;

        for _ in 0..config.num_ants {
            if let Some(path) = construct_ant_path(
                graph,
                start,
                target,
                &costs,
                &pheromones,
                config.alpha,
                config.beta,
                &mut rng,
            ) {
                let deposit = config.q / path.total_cost.max(MIN_COST_EPSILON);
                for &edge_id in &path.edges {
                    deposits[edge_id.index()] += deposit;
                }

                if tracer.enabled()
                    && iter_best
                        .as_ref()
                        .is_none_or(|b| path.total_cost < b.total_cost)
                {
                    iter_best = Some(path.clone());
                }

                let is_better = best_path
                    .as_ref()
                    .is_none_or(|best| path.total_cost < best.total_cost);
                if is_better {
                    best_path = Some(path);
                }
            }
        }

        // Evaporacao global e aplicacao dos depositos da iteracao
        let keep_factor = 1.0 - config.evaporation_rate;
        for idx in 0..edge_count {
            let updated = pheromones[idx] * keep_factor + deposits[idx];
            pheromones[idx] = updated.max(config.min_pheromone);
        }

        best_cost_history.push(best_path.as_ref().map(|p| p.total_cost));

        if tracer.enabled() {
            tracer.emit(GraphEvent::StepBegin {
                label: "Iteracao ACO",
            });
            tracer.emit(GraphEvent::Phase {
                name: "iteracao",
                index: iter + 1,
            });

            tracer.emit(GraphEvent::SubstepBegin {
                label: "Melhor rota da iteracao",
            });
            if let Some(ref local_best) = iter_best {
                tracer.emit(GraphEvent::PathFound {
                    nodes: &local_best.nodes,
                    edges: &local_best.edges,
                    cost: local_best.total_cost,
                });
            } else {
                tracer.emit(GraphEvent::Note(
                    "Nenhuma formiga alcancou o destino nesta iteracao.",
                ));
            }

            tracer.emit(GraphEvent::SubstepBegin {
                label: "Evaporacao e deposito de feromonios",
            });
            tracer.emit(GraphEvent::EdgeValues {
                key: "feromonio",
                values: &pheromones,
            });

            if let Some(ref best) = best_path {
                tracer.emit(GraphEvent::SubstepBegin {
                    label: "Melhor rota global acumulada",
                });
                tracer.emit(GraphEvent::PathFound {
                    nodes: &best.nodes,
                    edges: &best.edges,
                    cost: best.total_cost,
                });
            }
        }
    }

    Ok(AcoResult {
        best_path,
        pheromones,
        iterations_run: config.iterations,
        best_cost_history,
    })
}

/// Encontra um caminho entre `start` e `target` via ACO em um grafo com pesos `f64`.
pub fn aco_path<N>(
    graph: &Graph<N, f64>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
) -> Result<Option<SearchPath>, SearchError> {
    aco_path_with(graph, start, target, config, |w| *w)
}

/// Encontra um caminho entre `start` e `target` via ACO extraindo custos com `weight_fn`.
pub fn aco_path_with<N, E, F>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    config: &AcoConfig,
    weight_fn: F,
) -> Result<Option<SearchPath>, SearchError>
where
    F: Fn(&E) -> f64,
{
    let result = aco_search_with(graph, start, target, config, weight_fn)?;
    Ok(result.into_best_path())
}

#[allow(clippy::too_many_arguments)]
fn construct_ant_path<N, E>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
    costs: &[f64],
    pheromones: &[f64],
    alpha: f64,
    beta: f64,
    rng: &mut StdRng,
) -> Option<SearchPath> {
    let n = graph.node_count();
    let mut visited = vec![false; n];
    let mut nodes = vec![start];
    let mut edges = Vec::new();
    let mut total_cost = 0.0_f64;
    let mut current = start;
    visited[start.index()] = true;

    let mut candidates: Vec<(EdgeId, NodeId, f64, f64)> = Vec::new();

    for _ in 0..n {
        if current == target {
            return Some(SearchPath::new(nodes, edges, total_cost));
        }

        candidates.clear();
        let mut total_score = 0.0_f64;

        for edge in graph.edges_from(current) {
            let next = edge.target();
            if visited[next.index()] {
                continue;
            }

            let edge_idx = edge.id().index();
            let cost = costs[edge_idx];
            let tau = pheromones[edge_idx].powf(alpha);
            let eta = (1.0 / cost.max(MIN_COST_EPSILON)).powf(beta);
            let score = tau * eta;

            if score.is_finite() && score > 0.0 {
                total_score += score;
                candidates.push((edge.id(), next, cost, score));
            }
        }

        if candidates.is_empty() {
            return None;
        }

        let (chosen_edge, chosen_node, chosen_cost) =
            select_candidate(&candidates, total_score, rng);

        visited[chosen_node.index()] = true;
        nodes.push(chosen_node);
        edges.push(chosen_edge);
        total_cost += chosen_cost;
        current = chosen_node;
    }

    if current == target {
        Some(SearchPath::new(nodes, edges, total_cost))
    } else {
        None
    }
}

fn select_candidate(
    candidates: &[(EdgeId, NodeId, f64, f64)],
    total_score: f64,
    rng: &mut StdRng,
) -> (EdgeId, NodeId, f64) {
    let pick = rng.gen_range(0.0..total_score);
    let mut acc = 0.0_f64;

    for &(edge_id, node_id, cost, score) in candidates {
        acc += score;
        if acc >= pick {
            return (edge_id, node_id, cost);
        }
    }

    let last = candidates[candidates.len() - 1];
    (last.0, last.1, last.2)
}
