use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::kruskal::DisjointSets;
use super::{SpanningForest, kruskal, kruskal_with, prim, prim_with};
use crate::graph_algorithms::error::SearchError;
use crate::graph_core::{Graph, NodeId};

/// Grafo classico de 6 vertices cuja MST custa 14.
fn sample_graph() -> Graph<&'static str, f64> {
    let mut g = Graph::new_undirected();
    let n: Vec<NodeId> = ["A", "B", "C", "D", "E", "F"]
        .into_iter()
        .map(|name| g.add_node(name))
        .collect();
    let edges = [
        (0, 1, 4.0),
        (0, 2, 4.0),
        (1, 2, 2.0),
        (2, 3, 3.0),
        (2, 5, 2.0),
        (2, 4, 4.0),
        (3, 4, 3.0),
        (5, 4, 3.0),
    ];
    for (u, v, w) in edges {
        g.add_edge(n[u], n[v], w).unwrap();
    }
    g
}

/// Valida que `forest` e acíclica, usa arestas do grafo e tem o custo informado.
fn assert_valid_forest<N>(graph: &Graph<N, f64>, forest: &SpanningForest) {
    let mut sets = DisjointSets::new(graph.node_count());
    let mut cost = 0.0;
    for &id in &forest.edges {
        let (u, v) = graph.edge_endpoints(id).expect("aresta inexistente");
        assert!(sets.union(u.index(), v.index()), "a floresta contem ciclo");
        cost += *graph.edge_weight(id).unwrap();
    }
    assert!((cost - forest.total_cost).abs() < 1e-9);
    assert_eq!(forest.components, graph.node_count() - forest.edge_count());
}

fn component_count<N, E>(graph: &Graph<N, E>) -> usize {
    let mut sets = DisjointSets::new(graph.node_count());
    for edge in graph.edges() {
        sets.union(edge.source().index(), edge.target().index());
    }
    (0..graph.node_count())
        .filter(|&i| sets.find(i) == i)
        .count()
}

/// Menor custo entre todas as florestas geradoras, por forca bruta.
fn brute_force_cost(graph: &Graph<(), f64>) -> f64 {
    let edges: Vec<(usize, usize, f64)> = graph
        .edges()
        .map(|e| (e.source().index(), e.target().index(), *e.weight()))
        .collect();
    let needed = graph.node_count() - component_count(graph);
    let mut best = f64::INFINITY;

    for mask in 0u32..(1 << edges.len()) {
        if mask.count_ones() as usize != needed {
            continue;
        }
        let mut sets = DisjointSets::new(graph.node_count());
        let mut cost = 0.0;
        let mut acyclic = true;
        for (i, &(u, v, w)) in edges.iter().enumerate() {
            if mask & (1 << i) != 0 {
                if !sets.union(u, v) {
                    acyclic = false;
                    break;
                }
                cost += w;
            }
        }
        if acyclic && cost < best {
            best = cost;
        }
    }
    best
}

#[test]
fn grafo_simples_tem_custo_conhecido() {
    let g = sample_graph();
    for forest in [kruskal(&g).unwrap(), prim(&g).unwrap()] {
        assert!(forest.is_spanning_tree());
        assert_eq!(forest.edge_count(), 5);
        assert!((forest.total_cost - 14.0).abs() < 1e-9);
        assert_valid_forest(&g, &forest);
    }
}

#[test]
fn grafo_desconexo_gera_floresta() {
    let mut g = Graph::new_undirected();
    let n: Vec<NodeId> = (0..6).map(|_| g.add_node(())).collect();
    g.add_edge(n[0], n[1], 1.0).unwrap();
    g.add_edge(n[1], n[2], 2.0).unwrap();
    g.add_edge(n[0], n[2], 5.0).unwrap();
    g.add_edge(n[3], n[4], 7.0).unwrap();
    // n[5] fica isolado

    for forest in [kruskal(&g).unwrap(), prim(&g).unwrap()] {
        assert_eq!(forest.components, 3);
        assert!(!forest.is_spanning_tree());
        assert_eq!(forest.edge_count(), 3);
        assert!((forest.total_cost - 10.0).abs() < 1e-9);
        assert_valid_forest(&g, &forest);
    }
}

#[test]
fn grafo_vazio_e_vertice_unico() {
    let empty: Graph<(), f64> = Graph::new_undirected();
    for forest in [kruskal(&empty).unwrap(), prim(&empty).unwrap()] {
        assert_eq!(forest.components, 0);
        assert!(forest.edges.is_empty());
        assert_eq!(forest.total_cost, 0.0);
    }

    let mut single: Graph<(), f64> = Graph::new_undirected();
    single.add_node(());
    for forest in [kruskal(&single).unwrap(), prim(&single).unwrap()] {
        assert!(forest.is_spanning_tree());
        assert!(forest.edges.is_empty());
    }
}

#[test]
fn aceita_pesos_negativos() {
    let mut g = Graph::new_undirected();
    let n: Vec<NodeId> = (0..3).map(|_| g.add_node(())).collect();
    g.add_edge(n[0], n[1], -5.0).unwrap();
    g.add_edge(n[1], n[2], 2.0).unwrap();
    g.add_edge(n[0], n[2], -1.0).unwrap();

    for forest in [kruskal(&g).unwrap(), prim(&g).unwrap()] {
        assert!((forest.total_cost - -6.0).abs() < 1e-9);
    }
}

#[test]
fn empates_sao_resolvidos_de_forma_deterministica() {
    let mut g = Graph::new_undirected();
    let n: Vec<NodeId> = (0..3).map(|_| g.add_node(())).collect();
    let e0 = g.add_edge(n[0], n[1], 1.0).unwrap();
    let e1 = g.add_edge(n[1], n[2], 1.0).unwrap();
    g.add_edge(n[0], n[2], 1.0).unwrap();

    let a = kruskal(&g).unwrap();
    assert_eq!(a.edges, vec![e0, e1]);
    assert_eq!(a, kruskal(&g).unwrap());
    assert_eq!(prim(&g).unwrap(), prim(&g).unwrap());
}

#[test]
fn rejeita_grafo_direcionado() {
    let mut g = Graph::new_directed();
    let a = g.add_node(());
    let b = g.add_node(());
    g.add_edge(a, b, 1.0).unwrap();

    assert!(matches!(kruskal(&g), Err(SearchError::InvalidParameter(_))));
    assert!(matches!(prim(&g), Err(SearchError::InvalidParameter(_))));
}

#[test]
fn rejeita_pesos_nao_finitos() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut g = Graph::new_undirected();
        let a = g.add_node(());
        let b = g.add_node(());
        let edge = g.add_edge(a, b, bad).unwrap();

        for result in [kruskal(&g), prim(&g)] {
            match result {
                Err(SearchError::InvalidWeight { edge: e, .. }) => assert_eq!(e, edge),
                other => panic!("esperado InvalidWeight, obtido {other:?}"),
            }
        }
    }
}

#[test]
fn funcao_de_peso_customizada() {
    let mut g: Graph<(), (u32, &str)> = Graph::new_undirected();
    let n: Vec<NodeId> = (0..3).map(|_| g.add_node(())).collect();
    g.add_edge(n[0], n[1], (3, "x")).unwrap();
    g.add_edge(n[1], n[2], (1, "y")).unwrap();
    g.add_edge(n[0], n[2], (2, "z")).unwrap();

    let k = kruskal_with(&g, |&(w, _)| f64::from(w)).unwrap();
    let p = prim_with(&g, |&(w, _)| f64::from(w)).unwrap();
    assert!((k.total_cost - 3.0).abs() < 1e-9);
    assert!((p.total_cost - 3.0).abs() < 1e-9);
}

#[test]
fn prim_e_kruskal_concordam_com_forca_bruta_em_grafos_aleatorios() {
    let mut rng = StdRng::seed_from_u64(0x00C0_FFEE);

    for _ in 0..300 {
        let n = rng.gen_range(1..=7);
        let mut g: Graph<(), f64> = Graph::new_undirected();
        let nodes: Vec<NodeId> = (0..n).map(|_| g.add_node(())).collect();
        for i in 0..n {
            for j in (i + 1)..n {
                if rng.gen_bool(0.5) {
                    // Pesos inteiros pequenos geram muitos empates e somas exatas.
                    let w = f64::from(rng.gen_range(1..=6));
                    g.add_edge(nodes[i], nodes[j], w).unwrap();
                }
            }
        }

        let k = kruskal(&g).unwrap();
        let p = prim(&g).unwrap();
        let expected = brute_force_cost(&g);

        assert_valid_forest(&g, &k);
        assert_valid_forest(&g, &p);
        assert_eq!(k.components, component_count(&g));
        assert_eq!(p.components, component_count(&g));
        assert_eq!(k.edge_count(), p.edge_count());
        assert!((k.total_cost - expected).abs() < 1e-9);
        assert!((p.total_cost - expected).abs() < 1e-9);
    }
}

#[test]
fn prim_e_kruskal_concordam_em_grafos_maiores() {
    let mut rng = StdRng::seed_from_u64(42);

    for _ in 0..30 {
        let n = rng.gen_range(20..=60);
        let mut g: Graph<(), f64> = Graph::new_undirected();
        let nodes: Vec<NodeId> = (0..n).map(|_| g.add_node(())).collect();
        for i in 0..n {
            for j in (i + 1)..n {
                if rng.gen_bool(0.15) {
                    g.add_edge(nodes[i], nodes[j], rng.gen_range(-50.0..50.0))
                        .unwrap();
                }
            }
        }

        let k = kruskal(&g).unwrap();
        let p = prim(&g).unwrap();

        assert_valid_forest(&g, &k);
        assert_valid_forest(&g, &p);
        assert_eq!(k.components, p.components);
        assert!((k.total_cost - p.total_cost).abs() < 1e-6);
    }
}
