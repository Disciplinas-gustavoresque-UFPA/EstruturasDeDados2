//! Geradores de topologias iniciais para o dialogo "Novo grafo".

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::graph_visualizer::layout::{Layout, compute_positions};
use crate::graph_visualizer::model::compile::CompiledGraph;
use crate::graph_visualizer::model::editable::EditableGraph;
use crate::graph_visualizer::model::kind::{GraphKind, Weighting};

/// Modelos pre-definidos disponiveis na criacao de um novo grafo.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GraphPreset {
    Empty,
    DemoSample,
    Complete,
    Cycle,
    Path,
    Grid,
    RandomTree,
    Bipartite,
    RandomGnp,
    RandomDag,
}

impl GraphPreset {
    pub const ALL: &'static [Self] = &[
        Self::Empty,
        Self::DemoSample,
        Self::Complete,
        Self::Cycle,
        Self::Path,
        Self::Grid,
        Self::RandomTree,
        Self::Bipartite,
        Self::RandomGnp,
        Self::RandomDag,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Empty => "Vazio",
            Self::DemoSample => "Exemplo padrao (8 vertices)",
            Self::Complete => "Completo (Kn)",
            Self::Cycle => "Ciclo (Cn)",
            Self::Path => "Caminho (Pn)",
            Self::Grid => "Grade (m x n)",
            Self::RandomTree => "Arvore aleatoria",
            Self::Bipartite => "Bipartido (Km,n)",
            Self::RandomGnp => "Aleatorio G(n, p)",
            Self::RandomDag => "DAG aleatorio (orientado)",
        }
    }

    /// Indica se este modelo exige grafo orientado.
    #[must_use]
    pub const fn requires_directed(self) -> bool {
        matches!(self, Self::RandomDag)
    }
}

/// Parametros para geracao de um grafo inicial.
#[derive(Clone, Debug)]
pub struct GeneratorConfig {
    pub preset: GraphPreset,
    pub n: usize,
    pub m: usize,
    pub edge_prob: f64,
    pub min_weight: f64,
    pub max_weight: f64,
    pub seed: u64,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            preset: GraphPreset::DemoSample,
            n: 6,
            m: 3,
            edge_prob: 0.35,
            min_weight: 1.0,
            max_weight: 10.0,
            seed: 42,
        }
    }
}

/// Gera um [`EditableGraph`] conforme o `kind` e `cfg`.
#[must_use]
pub fn generate_graph(kind: GraphKind, cfg: &GeneratorConfig) -> EditableGraph {
    let mut g = EditableGraph::new(kind);
    let mut rng = StdRng::seed_from_u64(cfg.seed);

    let sample_weight = |rng: &mut StdRng| -> f64 {
        match kind.weighting {
            Weighting::Unweighted => 1.0,
            Weighting::NonNegative => {
                let lo = cfg.min_weight.max(0.0);
                let hi = cfg.max_weight.max(lo);
                if (hi - lo).abs() < f64::EPSILON {
                    lo
                } else {
                    (rng.gen_range(lo..=hi) * 2.0).round() / 2.0
                }
            }
            Weighting::Signed => {
                let lo = cfg.min_weight;
                let hi = cfg.max_weight.max(lo);
                if (hi - lo).abs() < f64::EPSILON {
                    lo
                } else {
                    rng.gen_range(lo..=hi).round()
                }
            }
            Weighting::FlowCapacity => {
                let lo = cfg.min_weight.max(1.0).round() as u64;
                let hi = (cfg.max_weight.round() as u64).max(lo);
                rng.gen_range(lo..=hi) as f64
            }
        }
    };

    let n = cfg.n.clamp(1, 60);
    let m = cfg.m.clamp(1, 30);

    match cfg.preset {
        GraphPreset::Empty => return g,
        GraphPreset::DemoSample => {
            let coords = [
                [-0.75, 0.0],
                [-0.35, -0.45],
                [-0.35, 0.45],
                [0.05, -0.50],
                [0.05, 0.05],
                [0.05, 0.55],
                [0.45, -0.25],
                [0.78, 0.15],
            ];
            let keys: Vec<_> = coords.iter().map(|&p| g.add_node_auto(p)).collect();
            let raw_edges: [(usize, usize, f64); 11] = [
                (0, 1, 2.0),
                (0, 2, 5.0),
                (1, 3, 2.5),
                (1, 4, 4.0),
                (2, 4, 1.5),
                (2, 5, 3.0),
                (3, 6, 2.0),
                (4, 6, 3.5),
                (4, 7, 4.5),
                (5, 7, 2.0),
                (6, 7, 1.5),
            ];
            for (u, v, w) in raw_edges {
                let w = match kind.weighting {
                    Weighting::Unweighted => 1.0,
                    Weighting::FlowCapacity => (w * 2.0).round(),
                    Weighting::NonNegative | Weighting::Signed => w,
                };
                let _ = g.add_edge(keys[u], keys[v], w);
            }
            return g;
        }
        GraphPreset::Complete => {
            let keys: Vec<_> = (0..n).map(|_| g.add_node_auto([0.0, 0.0])).collect();
            for i in 0..n {
                for j in (i + 1)..n {
                    let _ = g.add_edge(keys[i], keys[j], sample_weight(&mut rng));
                }
            }
            apply_layout(&mut g, &Layout::Circular);
        }
        GraphPreset::Cycle => {
            let keys: Vec<_> = (0..n).map(|_| g.add_node_auto([0.0, 0.0])).collect();
            if n >= 2 {
                for i in 0..n {
                    let j = (i + 1) % n;
                    let _ = g.add_edge(keys[i], keys[j], sample_weight(&mut rng));
                }
            }
            apply_layout(&mut g, &Layout::Circular);
        }
        GraphPreset::Path => {
            let keys: Vec<_> = (0..n)
                .map(|i| {
                    let x = if n > 1 {
                        (i as f32 / (n - 1) as f32) * 1.6 - 0.8
                    } else {
                        0.0
                    };
                    g.add_node_auto([x, 0.0])
                })
                .collect();
            for pair in keys.windows(2) {
                let _ = g.add_edge(pair[0], pair[1], sample_weight(&mut rng));
            }
        }
        GraphPreset::Grid => {
            let rows = m.clamp(1, 10);
            let cols = n.clamp(1, 10);
            let mut grid = Vec::with_capacity(rows * cols);
            for r in 0..rows {
                for c in 0..cols {
                    let x = if cols > 1 {
                        (c as f32 / (cols - 1) as f32) * 1.6 - 0.8
                    } else {
                        0.0
                    };
                    let y = if rows > 1 {
                        (r as f32 / (rows - 1) as f32) * 1.4 - 0.7
                    } else {
                        0.0
                    };
                    grid.push(g.add_node_auto([x, y]));
                }
            }
            for r in 0..rows {
                for c in 0..cols {
                    let u = grid[r * cols + c];
                    if c + 1 < cols {
                        let _ = g.add_edge(u, grid[r * cols + c + 1], sample_weight(&mut rng));
                    }
                    if r + 1 < rows {
                        let _ = g.add_edge(u, grid[(r + 1) * cols + c], sample_weight(&mut rng));
                    }
                }
            }
        }
        GraphPreset::RandomTree => {
            let keys: Vec<_> = (0..n).map(|_| g.add_node_auto([0.0, 0.0])).collect();
            for i in 1..n {
                let parent = rng.gen_range(0..i);
                let _ = g.add_edge(keys[parent], keys[i], sample_weight(&mut rng));
            }
            apply_layout(&mut g, &Layout::ForceDirected { iterations: 160 });
        }
        GraphPreset::Bipartite => {
            let left_n = m.clamp(1, 15);
            let right_n = n.clamp(1, 15);
            let left: Vec<_> = (0..left_n)
                .map(|i| {
                    let y = if left_n > 1 {
                        (i as f32 / (left_n - 1) as f32) * 1.4 - 0.7
                    } else {
                        0.0
                    };
                    g.add_node_auto([-0.55, y])
                })
                .collect();
            let right: Vec<_> = (0..right_n)
                .map(|i| {
                    let y = if right_n > 1 {
                        (i as f32 / (right_n - 1) as f32) * 1.4 - 0.7
                    } else {
                        0.0
                    };
                    g.add_node_auto([0.55, y])
                })
                .collect();
            for &u in &left {
                for &v in &right {
                    let _ = g.add_edge(u, v, sample_weight(&mut rng));
                }
            }
        }
        GraphPreset::RandomGnp => {
            let p = cfg.edge_prob.clamp(0.0, 1.0);
            let keys: Vec<_> = (0..n).map(|_| g.add_node_auto([0.0, 0.0])).collect();
            for i in 0..n {
                let start_j = if kind.is_directed() { 0 } else { i + 1 };
                for j in start_j..n {
                    if i != j && rng.gen_bool(p) {
                        let _ = g.add_edge(keys[i], keys[j], sample_weight(&mut rng));
                    }
                }
            }
            apply_layout(&mut g, &Layout::ForceDirected { iterations: 160 });
        }
        GraphPreset::RandomDag => {
            let p = cfg.edge_prob.clamp(0.0, 1.0);
            let keys: Vec<_> = (0..n).map(|_| g.add_node_auto([0.0, 0.0])).collect();
            for i in 0..n {
                for j in (i + 1)..n {
                    if rng.gen_bool(p) {
                        let _ = g.add_edge(keys[i], keys[j], sample_weight(&mut rng));
                    }
                }
            }
            apply_layout(&mut g, &Layout::ForceDirected { iterations: 160 });
        }
    }

    g
}

fn apply_layout(g: &mut EditableGraph, layout: &Layout) {
    let compiled = CompiledGraph::compile(g);
    let positions = compute_positions(&compiled.graph, layout);
    g.apply_positions(&positions);
}
