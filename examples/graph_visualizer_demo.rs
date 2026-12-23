use estruturas_de_dados2::graph_core::Graph;
use estruturas_de_dados2::graph_visualizer::{
    Color, GraphStyle, Layout, ViewerConfig, run_realtime,
};

fn main() {
    // Grafo simples nao direcionado de demonstracao
    let mut graph = Graph::new_undirected();
    let n0 = graph.add_node("A");
    let n1 = graph.add_node("B");
    let n2 = graph.add_node("C");
    let n3 = graph.add_node("D");
    let n4 = graph.add_node("E");
    let n5 = graph.add_node("F");
    let n6 = graph.add_node("G");
    let n7 = graph.add_node("H");

    let edges = [
        (n0, n1, 2.0_f64),
        (n0, n2, 5.0),
        (n1, n3, 2.5),
        (n1, n4, 4.0),
        (n2, n4, 1.5),
        (n2, n5, 3.0),
        (n3, n6, 2.0),
        (n4, n6, 3.5),
        (n4, n7, 4.5),
        (n5, n7, 2.0),
        (n6, n7, 1.5),
    ];

    for (u, v, w) in edges {
        graph.add_edge(u, v, w).unwrap();
    }

    // Melhor rota (A -> B -> D -> G -> H, custo 8.0) e rota alternativa
    let best_path = [n0, n1, n3, n6, n7];
    let alt_path = [n0, n2, n5, n7];

    let mut pheromones = vec![1.0_f64; graph.edge_count()];
    let mut style = GraphStyle::for_graph(&graph);
    style.highlight_node_pulsing(n0, Color::EMERALD);
    style.highlight_node_pulsing(n7, Color::RED);

    let config = ViewerConfig {
        title: String::from("Graph Visualizer - Demo Feromonios ACO"),
        layout: Layout::ForceDirected { iterations: 220 },
        ..ViewerConfig::default()
    };

    let mut acc_time = 0.0_f32;
    let mut iteration = 0_usize;

    if let Err(err) = run_realtime(graph, style, config, move |g, st, dt| {
        acc_time += dt;
        if acc_time < 0.2 {
            return;
        }
        acc_time = 0.0;
        iteration += 1;

        // Evaporacao de feromonio
        for tau in &mut pheromones {
            *tau = (*tau * 0.90).max(0.15);
        }

        // Deposito simulado de formigas (mais intenso na melhor rota)
        for pair in best_path.windows(2) {
            if let Some(eid) = g.find_edge(pair[0], pair[1]) {
                pheromones[eid.index()] += 1.4;
            }
        }
        if iteration.is_multiple_of(3) {
            for pair in alt_path.windows(2) {
                if let Some(eid) = g.find_edge(pair[0], pair[1]) {
                    pheromones[eid.index()] += 0.65;
                }
            }
        }

        // Atualiza todas as arestas pelo mapa de feromonios em uma unica chamada
        st.apply_pheromone_map(&pheromones);
        st.highlight_node_pulsing(n0, Color::EMERALD);
        st.highlight_node_pulsing(n7, Color::RED);
        st.set_status(format!(
            "ACO Demo | Iteracao {iteration} | Arraste vertices, scroll para zoom"
        ));
    }) {
        eprintln!("Erro ao abrir janela: {err}");
    }
}
