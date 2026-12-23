use std::collections::HashSet;
use std::error::Error;

use crate::graph_algorithms::{
    AcoConfig, SearchError, SearchPath, aco_path, aco_path_with, aco_search, aco_search_with,
    astar_path, astar_path_with, astar_search, astar_search_with, bellman_ford_all,
    bellman_ford_all_with, bellman_ford_path, bellman_ford_path_with, bfs_all, bfs_path,
    dijkstra_all, dijkstra_all_with, dijkstra_path, dijkstra_path_with,
};
use crate::graph_core::{Direction, Graph, NodeId};

fn assert_valid_path<N>(
    graph: &Graph<N, f64>,
    path: &SearchPath,
    expected_start: NodeId,
    expected_target: NodeId,
) {
    assert!(!path.is_empty());
    assert_eq!(path.start(), Some(expected_start));
    assert_eq!(path.target(), Some(expected_target));
    assert_eq!(path.nodes.len(), path.edges.len() + 1);
    assert_eq!(path.hop_count(), path.edges.len());

    let mut seen = HashSet::new();
    let mut summed_cost = 0.0_f64;

    for (idx, pair) in path.nodes.windows(2).enumerate() {
        let u = pair[0];
        let v = pair[1];
        assert!(seen.insert(u), "caminho contem ciclo no vertice {u}");
        let edge_id = path.edges[idx];
        assert_eq!(graph.find_edge(u, v), Some(edge_id));
        summed_cost += *graph.edge_weight(edge_id).unwrap();
    }
    assert!(seen.insert(expected_target));
    assert!((summed_cost - path.total_cost).abs() < 1e-9);
}

#[test]
fn search_error_display_and_error_trait() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let e = g.add_edge(a, b, 1.0_f64).unwrap();

    let err_node = SearchError::NodeNotFound(a);
    let err_weight = SearchError::InvalidWeight {
        edge: e,
        weight: -2.5,
    };
    let err_param = SearchError::InvalidParameter("parametro invalido de teste");

    assert!(err_node.to_string().contains("NodeId(0)"));
    assert!(err_weight.to_string().contains("EdgeId(0)"));
    assert!(err_weight.to_string().contains("-2.5"));
    assert!(
        err_param
            .to_string()
            .contains("parametro invalido de teste")
    );

    let dyn_err: &dyn Error = &err_weight;
    assert!(dyn_err.source().is_none());
}

#[test]
fn search_path_accessors() {
    let empty = SearchPath::new(Vec::new(), Vec::new(), 0.0);
    assert!(empty.is_empty());
    assert_eq!(empty.start(), None);
    assert_eq!(empty.target(), None);
    assert_eq!(empty.hop_count(), 0);

    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let e = g.add_edge(a, b, 3.5).unwrap();

    let single = SearchPath::new(vec![a], Vec::new(), 0.0);
    assert!(!single.is_empty());
    assert_eq!(single.start(), Some(a));
    assert_eq!(single.target(), Some(a));
    assert_eq!(single.hop_count(), 0);

    let hop = SearchPath::new(vec![a, b], vec![e], 3.5);
    assert_eq!(hop.start(), Some(a));
    assert_eq!(hop.target(), Some(b));
    assert_eq!(hop.hop_count(), 1);
    assert_eq!(hop.total_cost, 3.5);
}

#[test]
fn dijkstra_single_node_and_same_start_target() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g: Graph<&str, f64> = Graph::new(dir);
        let a = g.add_node("A");

        let path = dijkstra_path(&g, a, a).unwrap().unwrap();
        assert_eq!(path.nodes, vec![a]);
        assert!(path.edges.is_empty());
        assert_eq!(path.total_cost, 0.0);

        let all = dijkstra_all(&g, a).unwrap();
        assert_eq!(all.start(), a);
        assert_eq!(all.distance(a), Some(0.0));
        assert_eq!(all.distances(), &[0.0]);
        assert_eq!(all.path_to(a), Some(path));
    }
}

#[test]
fn dijkstra_unreachable_target_and_disconnected_graph() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, 4.0).unwrap();

    assert_eq!(dijkstra_path(&g, a, c).unwrap(), None);
    assert_eq!(dijkstra_path(&g, b, a).unwrap(), None);

    let all = dijkstra_all(&g, a).unwrap();
    assert_eq!(all.distance(a), Some(0.0));
    assert_eq!(all.distance(b), Some(4.0));
    assert_eq!(all.distance(c), None);
    assert_eq!(all.path_to(c), None);
    assert!(all.distances()[c.index()].is_infinite());
}

#[test]
fn dijkstra_directed_shortest_path_and_all_distances() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");

    let e_ab = g.add_edge(a, b, 2.0).unwrap();
    let _e_ad = g.add_edge(a, d, 10.0).unwrap();
    let e_bc = g.add_edge(b, c, 3.0).unwrap();
    let e_cd = g.add_edge(c, d, 1.5).unwrap();
    let e_de = g.add_edge(d, e, 2.5).unwrap();
    let _e_be = g.add_edge(b, e, 20.0).unwrap();

    let path = dijkstra_path(&g, a, e).unwrap().unwrap();
    assert_valid_path(&g, &path, a, e);
    assert_eq!(path.nodes, vec![a, b, c, d, e]);
    assert_eq!(path.edges, vec![e_ab, e_bc, e_cd, e_de]);
    assert!((path.total_cost - 9.0).abs() < 1e-9);

    let all = dijkstra_all(&g, a).unwrap();
    assert_eq!(all.distance(a), Some(0.0));
    assert_eq!(all.distance(b), Some(2.0));
    assert_eq!(all.distance(c), Some(5.0));
    assert_eq!(all.distance(d), Some(6.5));
    assert_eq!(all.distance(e), Some(9.0));
    assert_eq!(all.path_to(e), Some(path));
}

#[test]
fn dijkstra_undirected_bidirectional_symmetry() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");

    g.add_edge(a, b, 3.0).unwrap();
    g.add_edge(b, c, 4.0).unwrap();
    g.add_edge(c, d, 2.0).unwrap();
    g.add_edge(a, d, 15.0).unwrap();

    let forward = dijkstra_path(&g, a, d).unwrap().unwrap();
    let backward = dijkstra_path(&g, d, a).unwrap().unwrap();

    assert_valid_path(&g, &forward, a, d);
    assert_valid_path(&g, &backward, d, a);
    assert!((forward.total_cost - 9.0).abs() < 1e-9);
    assert!((backward.total_cost - 9.0).abs() < 1e-9);

    let mut reversed_nodes = backward.nodes.clone();
    reversed_nodes.reverse();
    assert_eq!(forward.nodes, reversed_nodes);

    let mut reversed_edges = backward.edges.clone();
    reversed_edges.reverse();
    assert_eq!(forward.edges, reversed_edges);
}

#[test]
fn dijkstra_zero_weight_edges() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");

    g.add_edge(a, b, 0.0).unwrap();
    g.add_edge(b, c, 0.0).unwrap();
    g.add_edge(a, c, 1.0).unwrap();

    let path = dijkstra_path(&g, a, c).unwrap().unwrap();
    assert_valid_path(&g, &path, a, c);
    assert_eq!(path.nodes, vec![a, b, c]);
    assert_eq!(path.total_cost, 0.0);
}

#[test]
fn dijkstra_rejects_invalid_nodes_and_weights() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");

    let mut other: Graph<&str, f64> = Graph::new_directed();
    let _ = other.add_node("0");
    let _ = other.add_node("1");
    let foreign = other.add_node("2");

    assert_eq!(
        dijkstra_all(&g, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        dijkstra_path(&g, foreign, a).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        dijkstra_path(&g, a, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );

    for bad_weight in [-0.1_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad_graph = Graph::new_directed();
        let n0 = bad_graph.add_node("0");
        let n1 = bad_graph.add_node("1");
        let eid = bad_graph.add_edge(n0, n1, bad_weight).unwrap();

        let err = dijkstra_path(&bad_graph, n0, n1).unwrap_err();
        match err {
            SearchError::InvalidWeight { edge, weight } => {
                assert_eq!(edge, eid);
                if bad_weight.is_nan() {
                    assert!(weight.is_nan());
                } else {
                    assert_eq!(weight, bad_weight);
                }
            }
            other_err => panic!("esperado InvalidWeight, obtido {other_err:?}"),
        }
    }

    // Vertice fora do intervalo em DijkstraResult retorna None
    let res = dijkstra_all(&g, a).unwrap();
    assert_eq!(res.distance(foreign), None);
    assert_eq!(res.path_to(foreign), None);
    assert_eq!(res.distance(b), None);
}

#[test]
fn dijkstra_custom_edge_struct_with_weight_fn() {
    struct Road {
        distance_km: f64,
        toll_cost: f64,
    }

    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");

    // A -> C direto e mais curto, mas tem pedagio caro
    g.add_edge(
        a,
        c,
        Road {
            distance_km: 10.0,
            toll_cost: 50.0,
        },
    )
    .unwrap();
    // A -> B -> C e mais longo, mas quase sem pedagio
    g.add_edge(
        a,
        b,
        Road {
            distance_km: 8.0,
            toll_cost: 2.0,
        },
    )
    .unwrap();
    g.add_edge(
        b,
        c,
        Road {
            distance_km: 9.0,
            toll_cost: 3.0,
        },
    )
    .unwrap();

    let shortest = dijkstra_path_with(&g, a, c, |r| r.distance_km)
        .unwrap()
        .unwrap();
    assert_eq!(shortest.nodes, vec![a, c]);
    assert_eq!(shortest.total_cost, 10.0);

    let cheapest = dijkstra_path_with(&g, a, c, |r| r.toll_cost)
        .unwrap()
        .unwrap();
    assert_eq!(cheapest.nodes, vec![a, b, c]);
    assert_eq!(cheapest.total_cost, 5.0);

    let all_tolls = dijkstra_all_with(&g, a, |r| r.toll_cost).unwrap();
    assert_eq!(all_tolls.distance(b), Some(2.0));
    assert_eq!(all_tolls.distance(c), Some(5.0));
}

#[test]
fn dijkstra_best_case_sparse_chain_and_worst_case_complete_graph() {
    // Melhor caso / esparso: cadeia linear de 200 vertices
    let n_sparse = 200;
    let mut chain = Graph::with_capacity(Direction::Directed, n_sparse, n_sparse - 1);
    let nodes: Vec<_> = (0..n_sparse).map(|i| chain.add_node(i)).collect();
    for pair in nodes.windows(2) {
        chain.add_edge(pair[0], pair[1], 1.5_f64).unwrap();
    }

    let chain_path = dijkstra_path(&chain, nodes[0], nodes[n_sparse - 1])
        .unwrap()
        .unwrap();
    assert_valid_path(&chain, &chain_path, nodes[0], nodes[n_sparse - 1]);
    assert_eq!(chain_path.hop_count(), n_sparse - 1);
    assert!((chain_path.total_cost - (n_sparse - 1) as f64 * 1.5).abs() < 1e-9);

    // Pior caso / denso: grafo completo direcionado D_40
    let n_dense = 40;
    let mut dense = Graph::with_capacity(Direction::Directed, n_dense, n_dense * (n_dense - 1));
    let d_nodes: Vec<_> = (0..n_dense).map(|i| dense.add_node(i)).collect();
    let relay = d_nodes[1];
    let start = d_nodes[0];
    let goal = d_nodes[n_dense - 1];

    for i in 0..n_dense {
        for j in 0..n_dense {
            if i != j {
                let w = if (d_nodes[i] == start && d_nodes[j] == relay)
                    || (d_nodes[i] == relay && d_nodes[j] == goal)
                {
                    2.0
                } else {
                    100.0 + (i + j) as f64
                };
                dense.add_edge(d_nodes[i], d_nodes[j], w).unwrap();
            }
        }
    }

    let dense_path = dijkstra_path(&dense, start, goal).unwrap().unwrap();
    assert_valid_path(&dense, &dense_path, start, goal);
    assert_eq!(dense_path.nodes, vec![start, relay, goal]);
    assert!((dense_path.total_cost - 4.0).abs() < 1e-9);
}

#[test]
fn aco_config_validation_rejects_invalid_parameters() {
    assert!(AcoConfig::default().validate().is_ok());

    let invalid_cases = [
        AcoConfig {
            num_ants: 0,
            ..AcoConfig::default()
        },
        AcoConfig {
            iterations: 0,
            ..AcoConfig::default()
        },
        AcoConfig {
            alpha: -1.0,
            ..AcoConfig::default()
        },
        AcoConfig {
            alpha: f64::NAN,
            ..AcoConfig::default()
        },
        AcoConfig {
            beta: -0.5,
            ..AcoConfig::default()
        },
        AcoConfig {
            evaporation_rate: 0.0,
            ..AcoConfig::default()
        },
        AcoConfig {
            evaporation_rate: 1.0,
            ..AcoConfig::default()
        },
        AcoConfig {
            evaporation_rate: f64::INFINITY,
            ..AcoConfig::default()
        },
        AcoConfig {
            q: 0.0,
            ..AcoConfig::default()
        },
        AcoConfig {
            initial_pheromone: -1.0,
            ..AcoConfig::default()
        },
        AcoConfig {
            min_pheromone: 0.0,
            ..AcoConfig::default()
        },
    ];

    for cfg in invalid_cases {
        assert!(matches!(
            cfg.validate(),
            Err(SearchError::InvalidParameter(_))
        ));
    }
}

#[test]
fn aco_rejects_invalid_nodes_and_weights() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    g.add_edge(a, b, 1.0).unwrap();

    let mut other: Graph<&str, f64> = Graph::new_undirected();
    let _ = other.add_node("0");
    let _ = other.add_node("1");
    let foreign = other.add_node("2");

    let cfg = AcoConfig {
        seed: Some(1),
        ..AcoConfig::default()
    };

    assert_eq!(
        aco_search(&g, foreign, b, &cfg).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        aco_search(&g, a, foreign, &cfg).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );

    // Peso negativo mesmo em componente desconexo deve ser rejeitado
    let c = g.add_node("C");
    let d = g.add_node("D");
    let bad_edge = g.add_edge(c, d, -5.0).unwrap();
    assert_eq!(
        aco_search(&g, a, b, &cfg).unwrap_err(),
        SearchError::InvalidWeight {
            edge: bad_edge,
            weight: -5.0
        }
    );
}

#[test]
fn aco_same_start_and_target() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let e = g.add_edge(a, b, 3.0).unwrap();

    let cfg = AcoConfig {
        initial_pheromone: 2.5,
        seed: Some(7),
        ..AcoConfig::default()
    };

    let res = aco_search(&g, a, a, &cfg).unwrap();
    let path = res.best_path().unwrap();
    assert_eq!(path.nodes, vec![a]);
    assert!(path.edges.is_empty());
    assert_eq!(path.total_cost, 0.0);
    assert_eq!(res.iterations_run(), 0);
    assert!(res.best_cost_history().is_empty());
    assert_eq!(res.pheromone(e), Some(2.5));
}

#[test]
fn aco_unreachable_target_returns_none_and_evaporates_to_min() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let e_ab = g.add_edge(a, b, 2.0).unwrap();

    let cfg = AcoConfig {
        num_ants: 8,
        iterations: 30,
        evaporation_rate: 0.5,
        initial_pheromone: 1.0,
        min_pheromone: 1e-4,
        seed: Some(11),
        ..AcoConfig::default()
    };

    let res = aco_search(&g, a, c, &cfg).unwrap();
    assert!(res.best_path().is_none());
    assert_eq!(res.iterations_run(), 30);
    assert_eq!(res.best_cost_history().len(), 30);
    assert!(res.best_cost_history().iter().all(Option::is_none));
    assert_eq!(res.pheromone(e_ab), Some(cfg.min_pheromone));
}

#[test]
fn aco_finds_optimal_path_and_concentrates_pheromones_undirected() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");

    // Rota otima: A - B - D - E (custo 4.0)
    let e_ab = g.add_edge(a, b, 1.0).unwrap();
    let e_bd = g.add_edge(b, d, 1.5).unwrap();
    let e_de = g.add_edge(d, e, 1.5).unwrap();

    // Rota alternativa cara: A - C - E (custo 30.0)
    let e_ac = g.add_edge(a, c, 15.0).unwrap();
    let e_ce = g.add_edge(c, e, 15.0).unwrap();

    let cfg = AcoConfig {
        num_ants: 20,
        iterations: 60,
        alpha: 1.0,
        beta: 2.0,
        evaporation_rate: 0.4,
        q: 100.0,
        initial_pheromone: 1.0,
        min_pheromone: 1e-6,
        seed: Some(42),
    };

    let res = aco_search(&g, a, e, &cfg).unwrap();
    let path = res.best_path().unwrap();
    assert_valid_path(&g, path, a, e);

    let optimal = dijkstra_path(&g, a, e).unwrap().unwrap();
    assert!((path.total_cost - optimal.total_cost).abs() < 1e-9);
    assert_eq!(path.nodes, vec![a, b, d, e]);
    assert_eq!(path.edges, vec![e_ab, e_bd, e_de]);

    // Feromonio na rota otima deve superar largamente a rota cara
    assert_eq!(res.pheromones().len(), g.edge_count());
    assert!(res.pheromone(e_ab).unwrap() > res.pheromone(e_ac).unwrap());
    assert!(res.pheromone(e_bd).unwrap() > res.pheromone(e_ce).unwrap());

    // Historico de melhor custo nunca piora
    let history = res.best_cost_history();
    assert_eq!(history.len(), cfg.iterations);
    for pair in history.windows(2) {
        if let (Some(prev), Some(curr)) = (pair[0], pair[1]) {
            assert!(curr <= prev + 1e-12);
        }
    }
}

#[test]
fn aco_directed_graph_respects_edge_direction_and_asymmetric_pheromones() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");

    let e_ab = g.add_edge(a, b, 2.0).unwrap();
    let e_ba = g.add_edge(b, a, 2.0).unwrap();
    let e_bc = g.add_edge(b, c, 3.0).unwrap();
    let e_cb = g.add_edge(c, b, 3.0).unwrap();

    let cfg = AcoConfig {
        num_ants: 10,
        iterations: 25,
        seed: Some(99),
        ..AcoConfig::default()
    };

    let res = aco_search(&g, a, c, &cfg).unwrap();
    let path = res.best_path().unwrap();
    assert_valid_path(&g, path, a, c);
    assert_eq!(path.nodes, vec![a, b, c]);
    assert_eq!(path.edges, vec![e_ab, e_bc]);

    // Arestas no sentido direto recebem deposito; inversas apenas evaporam
    assert!(res.pheromone(e_ab).unwrap() > res.pheromone(e_ba).unwrap());
    assert!(res.pheromone(e_bc).unwrap() > res.pheromone(e_cb).unwrap());
}

#[test]
fn aco_deterministic_with_same_seed() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    g.add_edge(a, b, 2.0).unwrap();
    g.add_edge(a, c, 3.0).unwrap();
    g.add_edge(b, d, 4.0).unwrap();
    g.add_edge(c, d, 2.5).unwrap();
    g.add_edge(b, c, 1.0).unwrap();

    let cfg = AcoConfig {
        num_ants: 15,
        iterations: 40,
        seed: Some(12345),
        ..AcoConfig::default()
    };

    let r1 = aco_search(&g, a, d, &cfg).unwrap();
    let r2 = aco_search(&g, a, d, &cfg).unwrap();

    assert_eq!(r1.best_path(), r2.best_path());
    assert_eq!(r1.pheromones(), r2.pheromones());
    assert_eq!(r1.best_cost_history(), r2.best_cost_history());
}

#[test]
fn aco_custom_edge_struct_and_zero_weight_edges() {
    struct Link {
        latency_ms: f64,
    }

    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, Link { latency_ms: 0.0 }).unwrap();
    g.add_edge(b, c, Link { latency_ms: 0.0 }).unwrap();
    g.add_edge(a, c, Link { latency_ms: 10.0 }).unwrap();

    let cfg = AcoConfig {
        num_ants: 10,
        iterations: 20,
        seed: Some(77),
        ..AcoConfig::default()
    };

    let res = aco_search_with(&g, a, c, &cfg, |l| l.latency_ms).unwrap();
    assert!(res.pheromones().iter().all(|p| p.is_finite() && *p > 0.0));

    let path = aco_path_with(&g, a, c, &cfg, |l| l.latency_ms)
        .unwrap()
        .unwrap();
    assert_eq!(path.nodes, vec![a, b, c]);
    assert_eq!(path.total_cost, 0.0);
}

#[test]
fn aco_vs_dijkstra_consistency_on_grid_graph() {
    // Malha 6x6 (36 vertices) nao direcionada ponderada
    let side = 6;
    let mut g = Graph::new_undirected();
    let mut nodes = Vec::with_capacity(side * side);
    for i in 0..(side * side) {
        nodes.push(g.add_node(i));
    }

    for r in 0..side {
        for c in 0..side {
            let u = r * side + c;
            if c + 1 < side {
                let v = u + 1;
                let w = 1.0 + ((r + c) % 4) as f64;
                g.add_edge(nodes[u], nodes[v], w).unwrap();
            }
            if r + 1 < side {
                let v = u + side;
                let w = 1.0 + ((r * 2 + c) % 4) as f64;
                g.add_edge(nodes[u], nodes[v], w).unwrap();
            }
        }
    }

    let start = nodes[0];
    let goal = nodes[side * side - 1];

    let exact = dijkstra_path(&g, start, goal).unwrap().unwrap();
    assert_valid_path(&g, &exact, start, goal);

    let cfg = AcoConfig {
        num_ants: 25,
        iterations: 80,
        alpha: 1.0,
        beta: 2.5,
        evaporation_rate: 0.4,
        q: 100.0,
        initial_pheromone: 1.0,
        min_pheromone: 1e-6,
        seed: Some(2026),
    };

    let heuristic = aco_path(&g, start, goal, &cfg).unwrap().unwrap();
    assert_valid_path(&g, &heuristic, start, goal);

    // Dijkstra e o limite inferior exato; ACO deve encontrar solucao proxima ou igual ao otimo
    assert!(heuristic.total_cost + 1e-9 >= exact.total_cost);
    assert!(heuristic.total_cost <= exact.total_cost * 1.25);
}

fn assert_valid_bfs_path<N, E>(
    graph: &Graph<N, E>,
    path: &SearchPath,
    expected_start: NodeId,
    expected_target: NodeId,
) {
    assert!(!path.is_empty());
    assert_eq!(path.start(), Some(expected_start));
    assert_eq!(path.target(), Some(expected_target));
    assert_eq!(path.nodes.len(), path.edges.len() + 1);
    assert_eq!(path.hop_count(), path.edges.len());
    assert_eq!(path.total_cost, path.edges.len() as f64);

    let mut seen = HashSet::new();
    for (idx, pair) in path.nodes.windows(2).enumerate() {
        let u = pair[0];
        let v = pair[1];
        assert!(seen.insert(u), "caminho contem ciclo no vertice {u}");
        let edge_id = path.edges[idx];
        assert_eq!(graph.find_edge(u, v), Some(edge_id));
    }
    assert!(seen.insert(expected_target));
}

#[test]
fn bfs_single_node_and_same_start_target() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g: Graph<&str, ()> = Graph::new(dir);
        let a = g.add_node("A");

        let path = bfs_path(&g, a, a).unwrap().unwrap();
        assert_valid_bfs_path(&g, &path, a, a);
        assert_eq!(path.nodes, vec![a]);
        assert!(path.edges.is_empty());
        assert_eq!(path.total_cost, 0.0);

        let all = bfs_all(&g, a).unwrap();
        assert_eq!(all.start(), a);
        assert_eq!(all.visit_order(), &[a]);
        assert_eq!(all.depth(a), Some(0));
        assert_eq!(all.depths(), &[Some(0)]);
        assert!(all.is_reachable(a));
        assert_eq!(all.path_to(a), Some(path));
    }
}

#[test]
fn bfs_unreachable_target_and_disconnected_graph() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, ()).unwrap();

    assert_eq!(bfs_path(&g, a, c).unwrap(), None);
    assert_eq!(bfs_path(&g, b, a).unwrap(), None);

    let all = bfs_all(&g, a).unwrap();
    assert_eq!(all.visit_order(), &[a, b]);
    assert_eq!(all.depth(a), Some(0));
    assert_eq!(all.depth(b), Some(1));
    assert_eq!(all.depth(c), None);
    assert!(all.is_reachable(a));
    assert!(all.is_reachable(b));
    assert!(!all.is_reachable(c));
    assert_eq!(all.path_to(c), None);
    assert_eq!(all.depths(), &[Some(0), Some(1), None]);
}

#[test]
fn bfs_level_order_traversal_and_shortest_hop_path_directed() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");
    let f = g.add_node("F");

    // Caminho com menos saltos: A -> C -> F (2 saltos, mesmo com peso alto)
    // Caminho com mais saltos: A -> B -> D -> E -> F (4 saltos, peso baixo)
    let _e_ab = g.add_edge(a, b, 1.0).unwrap();
    let e_ac = g.add_edge(a, c, 100.0).unwrap();
    let _e_bd = g.add_edge(b, d, 1.0).unwrap();
    let e_cf = g.add_edge(c, f, 100.0).unwrap();
    let _e_de = g.add_edge(d, e, 1.0).unwrap();
    let _e_ef = g.add_edge(e, f, 1.0).unwrap();

    let path = bfs_path(&g, a, f).unwrap().unwrap();
    assert_valid_bfs_path(&g, &path, a, f);
    assert_eq!(path.nodes, vec![a, c, f]);
    assert_eq!(path.edges, vec![e_ac, e_cf]);
    assert_eq!(path.hop_count(), 2);

    let all = bfs_all(&g, a).unwrap();
    assert_eq!(all.visit_order(), &[a, b, c, d, f, e]);
    assert_eq!(all.depth(a), Some(0));
    assert_eq!(all.depth(b), Some(1));
    assert_eq!(all.depth(c), Some(1));
    assert_eq!(all.depth(d), Some(2));
    assert_eq!(all.depth(f), Some(2));
    assert_eq!(all.depth(e), Some(3));
    assert_eq!(all.path_to(f), Some(path));

    // Profundidades em visit_order devem ser monotonicamente nao decrescentes
    let visited_depths: Vec<usize> = all
        .visit_order()
        .iter()
        .map(|&node| all.depth(node).unwrap())
        .collect();
    for pair in visited_depths.windows(2) {
        assert!(pair[0] <= pair[1]);
    }
}

#[test]
fn bfs_undirected_symmetry_and_cycles() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");

    // Cria ciclos A-B-C-A e B-C-D-E-B
    g.add_edge(a, b, ()).unwrap();
    g.add_edge(b, c, ()).unwrap();
    g.add_edge(c, a, ()).unwrap();
    g.add_edge(c, d, ()).unwrap();
    g.add_edge(d, e, ()).unwrap();
    g.add_edge(e, b, ()).unwrap();

    let all = bfs_all(&g, a).unwrap();
    assert_eq!(all.visit_order().len(), g.node_count());
    let unique: HashSet<NodeId> = all.visit_order().iter().copied().collect();
    assert_eq!(unique.len(), g.node_count());

    let forward = bfs_path(&g, a, d).unwrap().unwrap();
    let backward = bfs_path(&g, d, a).unwrap().unwrap();
    assert_valid_bfs_path(&g, &forward, a, d);
    assert_valid_bfs_path(&g, &backward, d, a);
    assert_eq!(forward.hop_count(), 2);
    assert_eq!(backward.hop_count(), 2);
}

#[test]
fn bfs_rejects_invalid_nodes_and_handles_out_of_bounds_queries() {
    let mut g: Graph<&str, ()> = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");

    let mut other: Graph<&str, ()> = Graph::new_directed();
    let _ = other.add_node("0");
    let _ = other.add_node("1");
    let foreign = other.add_node("2");

    assert_eq!(
        bfs_all(&g, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        bfs_path(&g, foreign, a).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        bfs_path(&g, a, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );

    let res = bfs_all(&g, a).unwrap();
    assert_eq!(res.depth(foreign), None);
    assert!(!res.is_reachable(foreign));
    assert_eq!(res.path_to(foreign), None);
    assert_eq!(res.depth(b), None);
    assert!(!res.is_reachable(b));
}

#[test]
fn bfs_works_with_custom_non_numeric_edge_weights() {
    struct Relation {
        label: &'static str,
    }

    let mut g = Graph::new_directed();
    let alice = g.add_node(String::from("Alice"));
    let bob = g.add_node(String::from("Bob"));
    let carol = g.add_node(String::from("Carol"));

    let e1 = g.add_edge(alice, bob, Relation { label: "segue" }).unwrap();
    let e2 = g.add_edge(bob, carol, Relation { label: "segue" }).unwrap();

    let path = bfs_path(&g, alice, carol).unwrap().unwrap();
    assert_valid_bfs_path(&g, &path, alice, carol);
    assert_eq!(path.nodes, vec![alice, bob, carol]);
    assert_eq!(path.edges, vec![e1, e2]);
    assert_eq!(g.edge_weight(path.edges[0]).unwrap().label, "segue");
}

#[test]
fn bfs_sparse_chain_complete_graph_and_dijkstra_unit_weight_consistency() {
    // Caso esparso: cadeia linear de 200 vertices
    let n_sparse = 200;
    let mut chain = Graph::with_capacity(Direction::Directed, n_sparse, n_sparse - 1);
    let nodes: Vec<_> = (0..n_sparse).map(|i| chain.add_node(i)).collect();
    for pair in nodes.windows(2) {
        chain.add_edge(pair[0], pair[1], ()).unwrap();
    }

    let chain_path = bfs_path(&chain, nodes[0], nodes[n_sparse - 1])
        .unwrap()
        .unwrap();
    assert_valid_bfs_path(&chain, &chain_path, nodes[0], nodes[n_sparse - 1]);
    assert_eq!(chain_path.hop_count(), n_sparse - 1);

    // Caso denso: grafo completo direcionado D_40
    let n_dense = 40;
    let mut dense = Graph::with_capacity(Direction::Directed, n_dense, n_dense * (n_dense - 1));
    let d_nodes: Vec<_> = (0..n_dense).map(|i| dense.add_node(i)).collect();
    for i in 0..n_dense {
        for j in 0..n_dense {
            if i != j {
                dense.add_edge(d_nodes[i], d_nodes[j], ()).unwrap();
            }
        }
    }

    let dense_path = bfs_path(&dense, d_nodes[0], d_nodes[n_dense - 1])
        .unwrap()
        .unwrap();
    assert_valid_bfs_path(&dense, &dense_path, d_nodes[0], d_nodes[n_dense - 1]);
    assert_eq!(dense_path.hop_count(), 1);

    // Consistencia com Dijkstra em malha 6x6 com pesos unitarios
    let side = 6;
    let mut grid = Graph::new_undirected();
    let grid_nodes: Vec<_> = (0..(side * side)).map(|i| grid.add_node(i)).collect();
    for r in 0..side {
        for c in 0..side {
            let u = r * side + c;
            if c + 1 < side {
                grid.add_edge(grid_nodes[u], grid_nodes[u + 1], 1.0)
                    .unwrap();
            }
            if r + 1 < side {
                grid.add_edge(grid_nodes[u], grid_nodes[u + side], 1.0)
                    .unwrap();
            }
        }
    }

    let start = grid_nodes[0];
    let goal = grid_nodes[side * side - 1];
    let bfs_p = bfs_path(&grid, start, goal).unwrap().unwrap();
    let dij_p = dijkstra_path(&grid, start, goal).unwrap().unwrap();

    assert_valid_bfs_path(&grid, &bfs_p, start, goal);
    assert_eq!(bfs_p.hop_count(), dij_p.hop_count());
    assert!((bfs_p.total_cost - dij_p.total_cost).abs() < 1e-9);
    assert_eq!(bfs_p.hop_count(), 2 * (side - 1));
}

#[test]
fn bfs_diamond_equal_hop_paths_is_deterministic_without_revisiting() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");

    let e_ab = g.add_edge(a, b, ()).unwrap();
    let _e_ac = g.add_edge(a, c, ()).unwrap();
    let e_bd = g.add_edge(b, d, ()).unwrap();
    let _e_cd = g.add_edge(c, d, ()).unwrap();

    let all = bfs_all(&g, a).unwrap();
    assert_eq!(all.visit_order(), &[a, b, c, d]);
    assert_eq!(all.depth(d), Some(2));

    let path = bfs_path(&g, a, d).unwrap().unwrap();
    assert_valid_bfs_path(&g, &path, a, d);
    assert_eq!(path.nodes, vec![a, b, d]);
    assert_eq!(path.edges, vec![e_ab, e_bd]);
    assert_eq!(all.path_to(d), Some(path));
}

#[test]
fn bellman_ford_single_node_and_same_start_target() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g: Graph<&str, f64> = Graph::new(dir);
        let a = g.add_node("A");

        let path = bellman_ford_path(&g, a, a).unwrap().unwrap();
        assert_eq!(path.nodes, vec![a]);
        assert!(path.edges.is_empty());
        assert_eq!(path.total_cost, 0.0);

        let all = bellman_ford_all(&g, a).unwrap();
        assert_eq!(all.start(), a);
        assert_eq!(all.distance(a), Some(0.0));
        assert_eq!(all.distances(), &[0.0]);
        assert_eq!(all.path_to(a), Some(path));
    }
}

#[test]
fn bellman_ford_unreachable_target_and_disconnected_graph() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, 4.0).unwrap();

    assert_eq!(bellman_ford_path(&g, a, c).unwrap(), None);
    assert_eq!(bellman_ford_path(&g, b, a).unwrap(), None);

    let all = bellman_ford_all(&g, a).unwrap();
    assert_eq!(all.distance(a), Some(0.0));
    assert_eq!(all.distance(b), Some(4.0));
    assert_eq!(all.distance(c), None);
    assert_eq!(all.path_to(c), None);
    assert!(all.distances()[c.index()].is_infinite());
}

#[test]
fn bellman_ford_negative_edge_weights_without_negative_cycle() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");
    let e = g.add_node("E");

    g.add_edge(a, b, 4.0).unwrap();
    let e_ac = g.add_edge(a, c, 5.0).unwrap();
    let e_cb = g.add_edge(c, b, -3.0).unwrap();
    let e_bd = g.add_edge(b, d, 2.0).unwrap();
    let e_de = g.add_edge(d, e, -6.0).unwrap();
    g.add_edge(a, e, 10.0).unwrap();

    let path = bellman_ford_path(&g, a, e).unwrap().unwrap();
    assert_valid_path(&g, &path, a, e);
    assert_eq!(path.nodes, vec![a, c, b, d, e]);
    assert_eq!(path.edges, vec![e_ac, e_cb, e_bd, e_de]);
    assert!((path.total_cost - (-2.0)).abs() < 1e-9);

    let all = bellman_ford_all(&g, a).unwrap();
    assert_eq!(all.distance(a), Some(0.0));
    assert_eq!(all.distance(c), Some(5.0));
    assert_eq!(all.distance(b), Some(2.0));
    assert_eq!(all.distance(d), Some(4.0));
    assert_eq!(all.distance(e), Some(-2.0));
    assert_eq!(all.path_to(e), Some(path));
}

#[test]
fn bellman_ford_detects_reachable_negative_cycle_and_ignores_unreachable_one() {
    // Ciclo negativo alcancavel em grafo direcionado: B -> C (-3) -> B (1)
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, 1.0).unwrap();
    g.add_edge(b, c, -3.0).unwrap();
    g.add_edge(c, b, 1.0).unwrap();

    let err = bellman_ford_all(&g, a).unwrap_err();
    assert_eq!(err, SearchError::NegativeCycle);
    assert!(err.to_string().contains("ciclo negativo"));
    assert_eq!(
        bellman_ford_path(&g, a, a).unwrap_err(),
        SearchError::NegativeCycle
    );
    assert_eq!(
        bellman_ford_path(&g, a, c).unwrap_err(),
        SearchError::NegativeCycle
    );

    // Ciclo negativo em componente desconexo nao alcancavel a partir de A deve ser ignorado
    let mut disconnected = Graph::new_directed();
    let s = disconnected.add_node("S");
    let t = disconnected.add_node("T");
    let x = disconnected.add_node("X");
    let y = disconnected.add_node("Y");
    disconnected.add_edge(s, t, 3.0).unwrap();
    disconnected.add_edge(x, y, -2.0).unwrap();
    disconnected.add_edge(y, x, -2.0).unwrap();

    let res = bellman_ford_all(&disconnected, s).unwrap();
    assert_eq!(res.distance(t), Some(3.0));
    assert_eq!(res.distance(x), None);
    assert_eq!(res.distance(y), None);

    // Aresta negativa alcancavel em grafo nao direcionado forma ciclo negativo (u -> v -> u)
    let mut undirected = Graph::new_undirected();
    let u = undirected.add_node("U");
    let v = undirected.add_node("V");
    undirected.add_edge(u, v, -1.0).unwrap();

    assert_eq!(
        bellman_ford_all(&undirected, u).unwrap_err(),
        SearchError::NegativeCycle
    );
}

#[test]
fn bellman_ford_zero_weight_cycle_is_allowed() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");

    g.add_edge(a, b, 2.0).unwrap();
    g.add_edge(b, c, -2.0).unwrap();
    g.add_edge(c, a, 0.0).unwrap();

    let all = bellman_ford_all(&g, a).unwrap();
    assert_eq!(all.distance(a), Some(0.0));
    assert_eq!(all.distance(b), Some(2.0));
    assert_eq!(all.distance(c), Some(0.0));
}

#[test]
fn bellman_ford_undirected_positive_weights_matches_dijkstra() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");

    g.add_edge(a, b, 3.0).unwrap();
    g.add_edge(b, c, 4.0).unwrap();
    g.add_edge(c, d, 2.0).unwrap();
    g.add_edge(a, d, 15.0).unwrap();

    let forward = bellman_ford_path(&g, a, d).unwrap().unwrap();
    let backward = bellman_ford_path(&g, d, a).unwrap().unwrap();
    let dij = dijkstra_path(&g, a, d).unwrap().unwrap();

    assert_valid_path(&g, &forward, a, d);
    assert_valid_path(&g, &backward, d, a);
    assert!((forward.total_cost - dij.total_cost).abs() < 1e-9);
    assert!((backward.total_cost - dij.total_cost).abs() < 1e-9);
}

#[test]
fn bellman_ford_rejects_invalid_nodes_and_non_finite_weights() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");

    let mut other: Graph<&str, f64> = Graph::new_directed();
    let _ = other.add_node("0");
    let _ = other.add_node("1");
    let foreign = other.add_node("2");

    assert_eq!(
        bellman_ford_all(&g, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        bellman_ford_path(&g, foreign, a).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        bellman_ford_path(&g, a, foreign).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );

    let res = bellman_ford_all(&g, a).unwrap();
    assert_eq!(res.distance(foreign), None);
    assert_eq!(res.path_to(foreign), None);
    assert_eq!(res.distance(b), None);

    for bad_weight in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad_graph = Graph::new_directed();
        let n0 = bad_graph.add_node("0");
        let n1 = bad_graph.add_node("1");
        let eid = bad_graph.add_edge(n0, n1, bad_weight).unwrap();

        let err = bellman_ford_path(&bad_graph, n0, n1).unwrap_err();
        match err {
            SearchError::InvalidWeight { edge, weight } => {
                assert_eq!(edge, eid);
                if bad_weight.is_nan() {
                    assert!(weight.is_nan());
                } else {
                    assert_eq!(weight, bad_weight);
                }
            }
            other_err => panic!("esperado InvalidWeight, obtido {other_err:?}"),
        }
    }
}

#[test]
fn bellman_ford_custom_edge_struct_and_reverse_order_chain() {
    struct Step {
        cost_delta: f64,
    }

    // Cadeia de 50 vertices com arestas inseridas em ordem reversa (pior caso: exige todas V-1 passagens)
    let n = 50usize;
    let mut chain = Graph::with_capacity(Direction::Directed, n, n - 1);
    let nodes: Vec<_> = (0..n).map(|i| chain.add_node(i)).collect();
    for i in (0..(n - 1)).rev() {
        let delta = if i % 2 == 0 { -1.0 } else { 2.0 };
        chain
            .add_edge(nodes[i], nodes[i + 1], Step { cost_delta: delta })
            .unwrap();
    }

    let path = bellman_ford_path_with(&chain, nodes[0], nodes[n - 1], |s| s.cost_delta)
        .unwrap()
        .unwrap();
    assert_eq!(path.nodes, nodes);
    assert_eq!(path.hop_count(), n - 1);

    let all = bellman_ford_all_with(&chain, nodes[0], |s| s.cost_delta).unwrap();
    let expected_total: f64 = (0..(n - 1))
        .map(|i| if i % 2 == 0 { -1.0 } else { 2.0 })
        .sum();
    assert!((path.total_cost - expected_total).abs() < 1e-9);
    assert!((all.distance(nodes[n - 1]).unwrap() - expected_total).abs() < 1e-9);
}

#[test]
fn astar_single_node_and_same_start_target() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g: Graph<&str, f64> = Graph::new(dir);
        let a = g.add_node("A");

        let res = astar_search(&g, a, a, |_, _| 0.0).unwrap();
        assert_eq!(res.start(), a);
        assert_eq!(res.target(), a);
        assert_eq!(res.expanded_nodes(), 0);
        assert_eq!(res.cost(a), Some(0.0));
        assert_eq!(res.g_scores(), &[0.0]);

        let expected = SearchPath::new(vec![a], Vec::new(), 0.0);
        assert_eq!(res.path(), Some(&expected));
        assert_eq!(res.into_path(), Some(expected.clone()));
        assert_eq!(astar_path(&g, a, a, |_, _| 0.0).unwrap(), Some(expected));
    }
}

#[test]
fn astar_unreachable_target_and_disconnected_graph() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    g.add_edge(a, b, 4.0).unwrap();

    assert_eq!(astar_path(&g, a, c, |_, _| 0.0).unwrap(), None);
    assert_eq!(astar_path(&g, b, a, |_, _| 0.0).unwrap(), None);

    let res = astar_search(&g, a, c, |_, _| 0.0).unwrap();
    assert!(res.path().is_none());
    assert_eq!(res.cost(a), Some(0.0));
    assert_eq!(res.cost(b), Some(4.0));
    assert_eq!(res.cost(c), None);
    assert!(res.g_scores()[c.index()].is_infinite());
    assert_eq!(res.expanded_nodes(), 2);
}

#[test]
fn astar_directed_and_undirected_matches_dijkstra() {
    let mut directed = Graph::new_directed();
    let a = directed.add_node("A");
    let b = directed.add_node("B");
    let c = directed.add_node("C");
    let d = directed.add_node("D");
    let e = directed.add_node("E");

    let e_ab = directed.add_edge(a, b, 2.0).unwrap();
    directed.add_edge(a, d, 10.0).unwrap();
    let e_bc = directed.add_edge(b, c, 3.0).unwrap();
    let e_cd = directed.add_edge(c, d, 1.5).unwrap();
    let e_de = directed.add_edge(d, e, 2.5).unwrap();
    directed.add_edge(b, e, 20.0).unwrap();

    let astar_p = astar_path(&directed, a, e, |_, _| 0.0).unwrap().unwrap();
    let dij_p = dijkstra_path(&directed, a, e).unwrap().unwrap();
    assert_valid_path(&directed, &astar_p, a, e);
    assert_eq!(astar_p.nodes, vec![a, b, c, d, e]);
    assert_eq!(astar_p.edges, vec![e_ab, e_bc, e_cd, e_de]);
    assert!((astar_p.total_cost - dij_p.total_cost).abs() < 1e-9);

    let mut undirected = Graph::new_undirected();
    let u0 = undirected.add_node("0");
    let u1 = undirected.add_node("1");
    let u2 = undirected.add_node("2");
    let u3 = undirected.add_node("3");
    undirected.add_edge(u0, u1, 3.0).unwrap();
    undirected.add_edge(u1, u2, 4.0).unwrap();
    undirected.add_edge(u2, u3, 2.0).unwrap();
    undirected.add_edge(u0, u3, 15.0).unwrap();

    let forward = astar_path(&undirected, u0, u3, |_, _| 0.0)
        .unwrap()
        .unwrap();
    let backward = astar_path(&undirected, u3, u0, |_, _| 0.0)
        .unwrap()
        .unwrap();
    assert_valid_path(&undirected, &forward, u0, u3);
    assert_valid_path(&undirected, &backward, u3, u0);
    assert!((forward.total_cost - 9.0).abs() < 1e-9);
    assert!((backward.total_cost - 9.0).abs() < 1e-9);
}

#[test]
fn astar_zero_weight_edges_and_stale_heap_entries() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");

    // A -> C direto (10.0) entra no heap primeiro; depois A -> B -> C (0.0) relaxa C novamente
    g.add_edge(a, c, 10.0).unwrap();
    g.add_edge(a, b, 0.0).unwrap();
    g.add_edge(b, c, 0.0).unwrap();
    g.add_edge(c, d, 1.0).unwrap();

    let res = astar_search(&g, a, d, |_, _| 0.0).unwrap();
    let path = res.path().unwrap();
    assert_valid_path(&g, path, a, d);
    assert_eq!(path.nodes, vec![a, b, c, d]);
    assert!((path.total_cost - 1.0).abs() < 1e-9);
    assert_eq!(res.cost(c), Some(0.0));
    assert_eq!(res.cost(d), Some(1.0));
}

#[test]
fn astar_rejects_invalid_nodes_weights_and_heuristics() {
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    g.add_edge(a, b, 2.0).unwrap();

    let mut other: Graph<&str, f64> = Graph::new_directed();
    let _ = other.add_node("0");
    let _ = other.add_node("1");
    let foreign = other.add_node("2");

    assert_eq!(
        astar_search(&g, foreign, b, |_, _| 0.0).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );
    assert_eq!(
        astar_search(&g, a, foreign, |_, _| 0.0).unwrap_err(),
        SearchError::NodeNotFound(foreign)
    );

    let res = astar_search(&g, a, b, |_, _| 0.0).unwrap();
    assert_eq!(res.cost(foreign), None);

    for bad_weight in [-0.1_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad_graph = Graph::new_directed();
        let n0 = bad_graph.add_node("0");
        let n1 = bad_graph.add_node("1");
        let eid = bad_graph.add_edge(n0, n1, bad_weight).unwrap();

        let err = astar_path(&bad_graph, n0, n1, |_, _| 0.0).unwrap_err();
        match err {
            SearchError::InvalidWeight { edge, weight } => {
                assert_eq!(edge, eid);
                if bad_weight.is_nan() {
                    assert!(weight.is_nan());
                } else {
                    assert_eq!(weight, bad_weight);
                }
            }
            other_err => panic!("esperado InvalidWeight, obtido {other_err:?}"),
        }
    }

    for bad_h in [-1.0_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        // Heuristica invalida no vertice inicial
        assert!(matches!(
            astar_search(&g, a, a, |_, _| bad_h),
            Err(SearchError::InvalidParameter(_))
        ));
        // Heuristica invalida em vizinho relaxado
        assert!(matches!(
            astar_search(&g, a, b, |node, _| if node == a { 0.0 } else { bad_h }),
            Err(SearchError::InvalidParameter(_))
        ));
    }
}

#[test]
fn astar_custom_edge_struct_and_euclidean_heuristic() {
    struct Road {
        distance_km: f64,
        toll_cost: f64,
    }

    let mut g = Graph::new_directed();
    let a = g.add_node((0.0_f64, 0.0_f64));
    let b = g.add_node((3.0_f64, 4.0_f64));
    let c = g.add_node((6.0_f64, 8.0_f64));

    g.add_edge(
        a,
        c,
        Road {
            distance_km: 12.0,
            toll_cost: 40.0,
        },
    )
    .unwrap();
    g.add_edge(
        a,
        b,
        Road {
            distance_km: 5.0,
            toll_cost: 2.0,
        },
    )
    .unwrap();
    g.add_edge(
        b,
        c,
        Road {
            distance_km: 5.0,
            toll_cost: 3.0,
        },
    )
    .unwrap();

    let euclidean = |u: NodeId, v: NodeId| {
        let (x1, y1) = *g.node_weight(u).unwrap();
        let (x2, y2) = *g.node_weight(v).unwrap();
        (x1 - x2).hypot(y1 - y2)
    };

    let shortest = astar_path_with(&g, a, c, |r| r.distance_km, euclidean)
        .unwrap()
        .unwrap();
    assert_eq!(shortest.nodes, vec![a, b, c]);
    assert!((shortest.total_cost - 10.0).abs() < 1e-9);

    let cheapest_res = astar_search_with(&g, a, c, |r| r.toll_cost, |_, _| 0.0).unwrap();
    let cheapest = cheapest_res.path().unwrap();
    assert_eq!(cheapest.nodes, vec![a, b, c]);
    assert!((cheapest.total_cost - 5.0).abs() < 1e-9);
}

#[test]
fn astar_inconsistent_admissible_heuristic_still_finds_optimal_path() {
    // Grafo classico onde heuristica admissivel mas inconsistente forca reabertura de B:
    // A -> B (custo 4), A -> C (custo 1), C -> B (custo 1), B -> D (custo 10)
    // Caminho otimo: A -> C -> B -> D (custo 12)
    // h(A)=0, h(B)=1, h(C)=9, h(D)=0 (admissivel, mas h(C) > w(C,B) + h(B) = 2)
    let mut g = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let c = g.add_node("C");
    let d = g.add_node("D");

    g.add_edge(a, b, 4.0).unwrap();
    g.add_edge(a, c, 1.0).unwrap();
    g.add_edge(c, b, 1.0).unwrap();
    g.add_edge(b, d, 10.0).unwrap();

    let h = |node: NodeId, _target: NodeId| match node {
        n if n == a => 0.0,
        n if n == b => 1.0,
        n if n == c => 9.0,
        _ => 0.0,
    };

    let astar_p = astar_path(&g, a, d, h).unwrap().unwrap();
    let dij_p = dijkstra_path(&g, a, d).unwrap().unwrap();
    assert_valid_path(&g, &astar_p, a, d);
    assert_eq!(astar_p.nodes, vec![a, c, b, d]);
    assert!((astar_p.total_cost - dij_p.total_cost).abs() < 1e-9);
    assert!((astar_p.total_cost - 12.0).abs() < 1e-9);
}

#[test]
fn astar_grid_with_manhattan_heuristic_expands_fewer_nodes_than_zero_heuristic() {
    // Malha 10x10 nao direcionada com pesos unitarios e obstaculo central
    let side = 10usize;
    let mut g = Graph::new_undirected();
    let mut nodes = Vec::with_capacity(side * side);
    for r in 0..side {
        for c in 0..side {
            nodes.push(g.add_node((r, c)));
        }
    }

    let is_wall = |r: usize, c: usize| c == 5 && (1..8).contains(&r);

    for r in 0..side {
        for c in 0..side {
            if is_wall(r, c) {
                continue;
            }
            let u = r * side + c;
            if c + 1 < side && !is_wall(r, c + 1) {
                g.add_edge(nodes[u], nodes[u + 1], 1.0).unwrap();
            }
            if r + 1 < side && !is_wall(r + 1, c) {
                g.add_edge(nodes[u], nodes[u + side], 1.0).unwrap();
            }
        }
    }

    let start = nodes[0];
    let goal = nodes[side * side - 1];

    let manhattan = |u: NodeId, v: NodeId| {
        let (r1, c1) = *g.node_weight(u).unwrap();
        let (r2, c2) = *g.node_weight(v).unwrap();
        (r1.abs_diff(r2) + c1.abs_diff(c2)) as f64
    };

    let informed = astar_search(&g, start, goal, manhattan).unwrap();
    let uninformed = astar_search(&g, start, goal, |_, _| 0.0).unwrap();
    let exact = dijkstra_path(&g, start, goal).unwrap().unwrap();

    let informed_path = informed.path().unwrap();
    let uninformed_path = uninformed.path().unwrap();

    assert_valid_path(&g, informed_path, start, goal);
    assert_valid_path(&g, uninformed_path, start, goal);
    assert!((informed_path.total_cost - exact.total_cost).abs() < 1e-9);
    assert!((uninformed_path.total_cost - exact.total_cost).abs() < 1e-9);
    assert!(
        informed.expanded_nodes() < uninformed.expanded_nodes(),
        "esperado menos expansoes com heuristica Manhattan ({}) do que h=0 ({})",
        informed.expanded_nodes(),
        uninformed.expanded_nodes()
    );
}
