use std::f32::consts::TAU;

use crate::graph_core::Graph;

/// Estrategia de posicionamento dos vertices no plano 2D (`[-1.0, 1.0]`).
#[derive(Clone, Debug)]
pub enum Layout {
    /// Distribui os vertices uniformemente ao longo de uma circunferencia.
    Circular,
    /// Distribui os vertices em uma grade regular.
    Grid,
    /// Layout dirigido por forcas (Fruchterman-Reingold), ideal para grafos gerais.
    ForceDirected { iterations: usize },
    /// Posicoes fornecidas manualmente (normalizadas automaticamente se necessario).
    Custom(Vec<[f32; 2]>),
}

impl Default for Layout {
    fn default() -> Self {
        Self::ForceDirected { iterations: 180 }
    }
}

/// Calcula posicoes 2D normalizadas em `[-0.85, 0.85]` para cada `NodeId`.
#[must_use]
pub fn compute_positions<N, E>(graph: &Graph<N, E>, layout: &Layout) -> Vec<[f32; 2]> {
    let n = graph.node_count();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![[0.0, 0.0]];
    }

    match layout {
        Layout::Circular => circular_positions(n),
        Layout::Grid => grid_positions(n),
        Layout::ForceDirected { iterations } => force_directed_positions(graph, *iterations),
        Layout::Custom(coords) => {
            let mut result = circular_positions(n);
            for (idx, &pos) in coords.iter().take(n).enumerate() {
                result[idx] = pos;
            }
            normalize_positions(&mut result);
            result
        }
    }
}

fn circular_positions(n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let angle = (i as f32 / n as f32) * TAU - std::f32::consts::FRAC_PI_2;
            [angle.cos() * 0.8, angle.sin() * 0.8]
        })
        .collect()
}

fn grid_positions(n: usize) -> Vec<[f32; 2]> {
    let cols = (n as f32).sqrt().ceil() as usize;
    let rows = n.div_ceil(cols);
    let mut positions: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let col = i % cols;
            let row = i / cols;
            let x = if cols > 1 {
                col as f32 / (cols - 1) as f32 * 1.6 - 0.8
            } else {
                0.0
            };
            let y = if rows > 1 {
                row as f32 / (rows - 1) as f32 * 1.6 - 0.8
            } else {
                0.0
            };
            [x, y]
        })
        .collect();
    normalize_positions(&mut positions);
    positions
}

fn force_directed_positions<N, E>(graph: &Graph<N, E>, iterations: usize) -> Vec<[f32; 2]> {
    let n = graph.node_count();
    let mut pos = circular_positions(n);
    if iterations == 0 {
        return pos;
    }

    let area = 4.0_f32;
    let k = (area / n as f32).sqrt();
    let mut disp = vec![[0.0_f32, 0.0_f32]; n];

    for iter in 0..iterations {
        disp.fill([0.0, 0.0]);

        // Forca repulsiva entre todos os pares de vertices
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let dist = (dx * dx + dy * dy).sqrt().max(0.01);
                let force = (k * k) / dist;
                let fx = (dx / dist) * force;
                let fy = (dy / dist) * force;
                disp[i][0] += fx;
                disp[i][1] += fy;
                disp[j][0] -= fx;
                disp[j][1] -= fy;
            }
        }

        // Forca atrativa ao longo das arestas
        for edge in graph.edges() {
            let u = edge.source().index();
            let v = edge.target().index();
            let dx = pos[u][0] - pos[v][0];
            let dy = pos[u][1] - pos[v][1];
            let dist = (dx * dx + dy * dy).sqrt().max(0.01);
            let force = (dist * dist) / k;
            let fx = (dx / dist) * force;
            let fy = (dy / dist) * force;
            disp[u][0] -= fx;
            disp[u][1] -= fy;
            disp[v][0] += fx;
            disp[v][1] += fy;
        }

        // Resfriamento gradual (simulated annealing)
        let temp = 0.25 * (1.0 - iter as f32 / iterations as f32).max(0.02);
        for i in 0..n {
            let dx = disp[i][0];
            let dy = disp[i][1];
            let len = (dx * dx + dy * dy).sqrt();
            if len > 1e-6 {
                let step = len.min(temp);
                pos[i][0] += (dx / len) * step;
                pos[i][1] += (dy / len) * step;
            }
        }
    }

    normalize_positions(&mut pos);
    pos
}

fn normalize_positions(positions: &mut [[f32; 2]]) {
    if positions.is_empty() {
        return;
    }

    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for p in positions.iter() {
        min_x = min_x.min(p[0]);
        max_x = max_x.max(p[0]);
        min_y = min_y.min(p[1]);
        max_y = max_y.max(p[1]);
    }

    let cx = f32::midpoint(min_x, max_x);
    let cy = f32::midpoint(min_y, max_y);
    let half_span = ((max_x - min_x).max(max_y - min_y) * 0.5).max(1e-4);

    for p in positions.iter_mut() {
        p[0] = ((p[0] - cx) / half_span) * 0.82;
        p[1] = ((p[1] - cy) / half_span) * 0.82;
    }
}
