//! Analise dinamica de propriedades estruturais de um [`EditableGraph`].

use std::collections::VecDeque;

use crate::graph_core::Graph;
use crate::graph_visualizer::model::compile::CompiledGraph;
use crate::graph_visualizer::model::editable::EditableGraph;

/// Propriedades detectadas dinamicamente sobre o grafo atual.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphProperties {
    pub node_count: usize,
    pub edge_count: usize,
    /// Conexo (nao orientado) ou fracamente conexo (orientado).
    pub is_weakly_connected: bool,
    /// Aciclico (DAG se orientado; floresta se nao orientado).
    pub is_acyclic: bool,
    /// Existe pelo menos uma aresta com peso negativo (`< 0.0`).
    pub has_negative_weights: bool,
    /// Existe pelo menos uma aresta com peso nao inteiro ou negativo.
    pub has_non_integer_capacities: bool,
    /// Densidade do grafo simples (`0.0..=1.0`).
    pub density: f64,
}

impl GraphProperties {
    /// Recalcula todas as propriedades a partir de um [`EditableGraph`].
    #[must_use]
    pub fn analyze(editable: &EditableGraph) -> Self {
        let compiled = CompiledGraph::compile(editable);
        Self::analyze_compiled(&compiled.graph)
    }

    /// Recalcula todas as propriedades a partir de um `graph_core::Graph`.
    #[must_use]
    pub fn analyze_compiled<N>(graph: &Graph<N, f64>) -> Self {
        let n = graph.node_count();
        let m = graph.edge_count();

        let has_negative_weights = graph.edges().any(|e| *e.weight() < 0.0);
        let has_non_integer_capacities = graph.edges().any(|e| {
            let w = *e.weight();
            !w.is_finite() || w < 0.0 || w.fract() != 0.0
        });

        let density = if n <= 1 {
            0.0
        } else {
            let max_edges = if graph.is_directed() {
                (n * (n - 1)) as f64
            } else {
                (n * (n - 1) / 2) as f64
            };
            (m as f64) / max_edges
        };

        let is_weakly_connected = check_weakly_connected(graph);
        let is_acyclic = if graph.is_directed() {
            check_dag(graph)
        } else {
            check_forest(graph)
        };

        Self {
            node_count: n,
            edge_count: m,
            is_weakly_connected,
            is_acyclic,
            has_negative_weights,
            has_non_integer_capacities,
            density,
        }
    }
}

fn check_weakly_connected<N, E>(graph: &Graph<N, E>) -> bool {
    let n = graph.node_count();
    if n <= 1 {
        return true;
    }

    let mut adj = vec![Vec::new(); n];
    for edge in graph.edges() {
        let u = edge.source().index();
        let v = edge.target().index();
        adj[u].push(v);
        adj[v].push(u);
    }

    let mut visited = vec![false; n];
    let mut queue = VecDeque::new();
    visited[0] = true;
    queue.push_back(0);
    let mut seen = 1;

    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if !visited[v] {
                visited[v] = true;
                seen += 1;
                queue.push_back(v);
            }
        }
    }

    seen == n
}

fn check_dag<N, E>(graph: &Graph<N, E>) -> bool {
    let n = graph.node_count();
    let mut in_deg = vec![0usize; n];
    for edge in graph.edges() {
        in_deg[edge.target().index()] += 1;
    }

    let mut queue: VecDeque<usize> = (0..n).filter(|&i| in_deg[i] == 0).collect();
    let mut popped = 0;

    while let Some(u) = queue.pop_front() {
        popped += 1;
        for edge in graph.edges_from(crate::graph_core::NodeId::new(u)) {
            let v = edge.target().index();
            in_deg[v] -= 1;
            if in_deg[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    popped == n
}

fn check_forest<N, E>(graph: &Graph<N, E>) -> bool {
    let n = graph.node_count();
    let mut parent: Vec<usize> = (0..n).collect();

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }

    for edge in graph.edges() {
        let ru = find(&mut parent, edge.source().index());
        let rv = find(&mut parent, edge.target().index());
        if ru == rv {
            return false;
        }
        parent[ru] = rv;
    }

    true
}
