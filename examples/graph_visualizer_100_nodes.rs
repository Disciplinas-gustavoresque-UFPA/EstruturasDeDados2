use estruturas_de_dados2::graph_core::{Graph, NodeId};
use estruturas_de_dados2::graph_visualizer::{
    Color, GraphStyle, Layout, ViewerConfig, run_realtime,
};

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 11) as f64) / ((1_u64 << 53) as f64)
    }
}

fn main() {
    const COLS: usize = 10;
    const ROWS: usize = 10;
    const N: usize = COLS * ROWS;

    let mut rng = Lcg::new(0xC010_0100_ABCD_1234);
    let mut graph: Graph<usize, f64> = Graph::new_undirected();
    let mut nodes: Vec<NodeId> = Vec::with_capacity(N);
    let mut positions: Vec<[f32; 2]> = Vec::with_capacity(N);

    // Cria 100 vertices em malha 10x10 com leve deslocamento organico
    for r in 0..ROWS {
        for c in 0..COLS {
            let idx = r * COLS + c;
            nodes.push(graph.add_node(idx));

            let base_x = -0.84 + (c as f32 / (COLS - 1) as f32) * 1.68;
            let base_y = -0.84 + (r as f32 / (ROWS - 1) as f32) * 1.68;
            let jitter_x = (rng.next_f64() as f32 - 0.5) * 0.06;
            let jitter_y = (rng.next_f64() as f32 - 0.5) * 0.06;
            positions.push([base_x + jitter_x, base_y + jitter_y]);
        }
    }

    // Conecta vizinhos horizontais, verticais e alguns atalhos diagonais
    let dist = |a: usize, b: usize, pos: &[[f32; 2]]| -> f64 {
        let dx = f64::from(pos[a][0] - pos[b][0]);
        let dy = f64::from(pos[a][1] - pos[b][1]);
        ((dx * dx + dy * dy).sqrt() * 100.0).round() / 10.0
    };

    for r in 0..ROWS {
        for c in 0..COLS {
            let u = r * COLS + c;
            if c + 1 < COLS {
                let v = u + 1;
                let _ = graph.add_edge(nodes[u], nodes[v], dist(u, v, &positions));
            }
            if r + 1 < ROWS {
                let v = u + COLS;
                let _ = graph.add_edge(nodes[u], nodes[v], dist(u, v, &positions));
            }
            if r + 1 < ROWS && c + 1 < COLS && rng.next_f64() < 0.35 {
                let v = u + COLS + 1;
                let _ = graph.add_edge(nodes[u], nodes[v], dist(u, v, &positions));
            }
            if r + 1 < ROWS && c > 0 && rng.next_f64() < 0.20 {
                let v = u + COLS - 1;
                let _ = graph.add_edge(nodes[u], nodes[v], dist(u, v, &positions));
            }
        }
    }

    let start = nodes[0];
    let goal = nodes[N - 1];

    let mut pheromones = vec![1.0_f64; graph.edge_count()];
    let mut style = GraphStyle::for_graph(&graph);
    for id in graph.nodes() {
        if let Some(ns) = style.node_style_mut(id) {
            ns.radius = 11.0;
        }
    }
    style.highlight_node_pulsing(start, Color::EMERALD);
    style.highlight_node_pulsing(goal, Color::RED);

    let config = ViewerConfig {
        title: String::from("Graph Visualizer - Demo 100 Nos (ACO em tempo real)"),
        window_size: [1280.0, 820.0],
        layout: Layout::Custom(positions),
        show_node_labels: true,
        show_edge_labels: false,
        show_controls: true,
        ..ViewerConfig::default()
    };

    let mut acc_time = 0.0_f32;
    let mut iteration = 0_usize;
    let mut best_cost = f64::INFINITY;
    let mut best_path: Vec<NodeId> = Vec::new();

    if let Err(err) = run_realtime(graph, style, config, move |g, st, dt| {
        acc_time += dt;
        if acc_time < 0.12 {
            return;
        }
        acc_time = 0.0;
        iteration += 1;

        // Evaporacao global
        for tau in &mut pheromones {
            *tau = (*tau * 0.92).max(0.08);
        }

        // Lanca 15 formigas por iteracao da origem (0) ate o destino (99)
        for _ in 0..15 {
            let mut current = start;
            let mut visited = vec![false; g.node_count()];
            visited[current.index()] = true;
            let mut path_nodes = vec![current];
            let mut path_edges = Vec::new();
            let mut total_cost = 0.0_f64;

            for _ in 0..160 {
                if current == goal {
                    break;
                }

                let mut candidates = Vec::new();
                let mut total_score = 0.0_f64;

                for edge in g.edges_from(current) {
                    let next = edge.target();
                    if visited[next.index()] {
                        continue;
                    }
                    let tau = pheromones[edge.id().index()].powf(1.25);
                    let eta = (1.0 / (*edge.weight()).max(0.1)).powf(2.0);
                    let score = tau * eta;
                    total_score += score;
                    candidates.push((edge.id(), next, *edge.weight(), score));
                }

                if candidates.is_empty() || total_score <= 0.0 {
                    break;
                }

                let pick = rng.next_f64() * total_score;
                let mut acc = 0.0;
                let mut chosen = candidates[candidates.len() - 1];
                for cand in candidates {
                    acc += cand.3;
                    if acc >= pick {
                        chosen = cand;
                        break;
                    }
                }

                visited[chosen.1.index()] = true;
                path_edges.push(chosen.0);
                path_nodes.push(chosen.1);
                total_cost += chosen.2;
                current = chosen.1;
            }

            if current == goal && total_cost > 0.0 {
                let deposit = 40.0 / total_cost;
                for eid in &path_edges {
                    pheromones[eid.index()] += deposit;
                }
                if total_cost < best_cost {
                    best_cost = total_cost;
                    best_path = path_nodes;
                }
            }
        }

        // Atualiza mapa de calor de feromonios e destaca melhor rota encontrada
        st.apply_pheromone_map(&pheromones);
        for id in g.nodes() {
            if let Some(ns) = st.node_style_mut(id) {
                ns.radius = 10.5;
                ns.color = Color::SLATE;
                ns.glow = None;
                ns.pulse = false;
            }
        }
        for &node_id in &best_path {
            if node_id != start && node_id != goal {
                st.highlight_node(node_id, Color::AMBER);
                if let Some(ns) = st.node_style_mut(node_id) {
                    ns.radius = 11.5;
                }
            }
        }
        st.highlight_node_pulsing(start, Color::EMERALD);
        st.highlight_node_pulsing(goal, Color::RED);
        if let Some(ns) = st.node_style_mut(start) {
            ns.radius = 14.0;
        }
        if let Some(ns) = st.node_style_mut(goal) {
            ns.radius = 14.0;
        }

        let cost_label = if best_cost.is_finite() {
            format!("{best_cost:.1}")
        } else {
            String::from("--")
        };
        st.set_status(format!(
            "100 Nos | Iteracao {iteration} | Melhor custo: {cost_label}"
        ));
    }) {
        eprintln!("Erro ao abrir janela: {err}");
    }
}
