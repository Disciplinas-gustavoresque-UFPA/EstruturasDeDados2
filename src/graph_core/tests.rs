use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;

use crate::graph_core::{Direction, EdgeId, Graph, GraphError, NodeId};

#[test]
fn empty_graphs_directed_and_undirected() {
    let dg: Graph<&str, f64> = Graph::new_directed();
    assert_eq!(dg.direction(), Direction::Directed);
    assert!(dg.is_directed());
    assert!(dg.is_empty());
    assert_eq!(dg.node_count(), 0);
    assert_eq!(dg.edge_count(), 0);
    assert_eq!(dg.nodes().count(), 0);
    assert_eq!(dg.edges().count(), 0);

    let ug: Graph<&str, f64> = Graph::new_undirected();
    assert_eq!(ug.direction(), Direction::Undirected);
    assert!(!ug.is_directed());
    assert!(ug.is_empty());
    assert_eq!(ug.node_count(), 0);
    assert_eq!(ug.edge_count(), 0);

    let preallocated: Graph<usize, i32> = Graph::with_capacity(Direction::Directed, 32, 64);
    assert!(preallocated.is_directed());
    assert!(preallocated.is_empty());
    assert_eq!(preallocated.node_count(), 0);
    assert_eq!(preallocated.edge_count(), 0);

    let explicit: Graph<(), ()> = Graph::new(Direction::Undirected);
    assert!(!explicit.is_directed());
    assert!(explicit.is_empty());
}

#[test]
fn single_isolated_node() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g: Graph<&str, f64> = Graph::new(dir);
        let a = g.add_node("A");

        assert!(!g.is_empty());
        assert_eq!(g.node_count(), 1);
        assert_eq!(g.edge_count(), 0);
        assert!(g.contains_node(a));
        assert_eq!(g.node_weight(a), Some(&"A"));
        assert_eq!(g.out_degree(a), Some(0));
        assert_eq!(g.in_degree(a), Some(0));
        assert_eq!(g.neighbors(a).count(), 0);
        assert_eq!(g.edges_from(a).count(), 0);
    }
}

#[test]
fn clear_resets_state_and_allows_reuse() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g = Graph::new(dir);
        let a = g.add_node("A");
        let b = g.add_node("B");
        let e = g.add_edge(a, b, 10.0).unwrap();

        assert!(g.contains_node(a));
        assert!(g.contains_edge(e));

        g.clear();
        assert!(g.is_empty());
        assert_eq!(g.node_count(), 0);
        assert_eq!(g.edge_count(), 0);
        assert!(!g.contains_node(a));
        assert!(!g.contains_node(b));
        assert!(!g.contains_edge(e));
        assert_eq!(g.node_weight(a), None);
        assert_eq!(g.edge_weight(e), None);
        assert_eq!(g.edges().count(), 0);

        let x = g.add_node("X");
        let y = g.add_node("Y");
        assert_eq!(x.index(), 0);
        assert_eq!(y.index(), 1);
        let e2 = g.add_edge(x, y, 25.0).unwrap();
        assert_eq!(e2.index(), 0);
        assert_eq!(g.edge_weight(e2), Some(&25.0));
    }
}

#[test]
fn rejects_self_loops_in_both_directions() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g = Graph::new(dir);
        let a = g.add_node("A");

        assert_eq!(
            g.add_edge(a, a, 1.0),
            Err(GraphError::SelfLoopNotAllowed(a))
        );
        assert_eq!(
            g.update_edge(a, a, 2.0),
            Err(GraphError::SelfLoopNotAllowed(a))
        );
        assert_eq!(g.edge_count(), 0);
        assert_eq!(g.out_degree(a), Some(0));
        assert_eq!(g.in_degree(a), Some(0));
    }
}

#[test]
fn rejects_duplicate_edges_directed_and_undirected() {
    let mut dg = Graph::new_directed();
    let a = dg.add_node("A");
    let b = dg.add_node("B");

    let e_ab = dg.add_edge(a, b, 3.0).unwrap();
    assert_eq!(
        dg.add_edge(a, b, 9.0),
        Err(GraphError::DuplicateEdge {
            source: a,
            target: b
        })
    );
    assert_eq!(dg.edge_count(), 1);
    assert_eq!(dg.edge_weight(e_ab), Some(&3.0));

    // Sentido inverso e permitido em grafo direcionado
    let e_ba = dg.add_edge(b, a, 6.0).unwrap();
    assert_ne!(e_ab, e_ba);
    assert_eq!(dg.edge_count(), 2);

    // Em grafo nao direcionado, (a, b) e (b, a) sao a mesma aresta
    let mut ug = Graph::new_undirected();
    let x = ug.add_node("X");
    let y = ug.add_node("Y");

    let e_xy = ug.add_edge(x, y, 4.0).unwrap();
    assert_eq!(
        ug.add_edge(x, y, 8.0),
        Err(GraphError::DuplicateEdge {
            source: x,
            target: y
        })
    );
    assert_eq!(
        ug.add_edge(y, x, 12.0),
        Err(GraphError::DuplicateEdge {
            source: y,
            target: x
        })
    );
    assert_eq!(ug.edge_count(), 1);
    assert_eq!(ug.edge_weight(e_xy), Some(&4.0));
}

#[test]
fn rejects_invalid_node_ids_and_checks_precedence() {
    let mut small = Graph::new_directed();
    let a = small.add_node("A");

    let mut bigger: Graph<&str, f64> = Graph::new_directed();
    let _ = bigger.add_node("0");
    let foreign_b = bigger.add_node("1");
    let foreign_c = bigger.add_node("2");
    let max_id = NodeId::new(usize::MAX);

    assert_eq!(
        small.add_edge(foreign_b, a, 1.0),
        Err(GraphError::NodeNotFound(foreign_b))
    );
    assert_eq!(
        small.add_edge(a, foreign_b, 1.0),
        Err(GraphError::NodeNotFound(foreign_b))
    );
    assert_eq!(
        small.add_edge(foreign_b, foreign_c, 1.0),
        Err(GraphError::NodeNotFound(foreign_b))
    );
    // NodeNotFound deve ter precedencia sobre SelfLoopNotAllowed
    assert_eq!(
        small.add_edge(foreign_b, foreign_b, 1.0),
        Err(GraphError::NodeNotFound(foreign_b))
    );
    assert_eq!(
        small.update_edge(max_id, a, 1.0),
        Err(GraphError::NodeNotFound(max_id))
    );
    assert_eq!(small.edge_count(), 0);
}

#[test]
fn display_formatting_for_ids_and_errors() {
    let n0 = NodeId::new(0);
    let n1 = NodeId::new(1);
    let e2 = EdgeId::new(2);

    assert_eq!(n0.to_string(), "NodeId(0)");
    assert_eq!(e2.to_string(), "EdgeId(2)");

    let err_not_found = GraphError::NodeNotFound(n0);
    let err_loop = GraphError::SelfLoopNotAllowed(n0);
    let err_dup = GraphError::DuplicateEdge {
        source: n0,
        target: n1,
    };

    assert!(err_not_found.to_string().contains("NodeId(0)"));
    assert!(err_loop.to_string().contains("NodeId(0)"));
    assert!(err_dup.to_string().contains("NodeId(0)"));
    assert!(err_dup.to_string().contains("NodeId(1)"));

    let dyn_err: &dyn Error = &err_dup;
    assert!(dyn_err.source().is_none());
}

#[test]
fn directed_semantics_and_antiparallel_edges() {
    let mut g = Graph::new_directed();
    let src = g.add_node("source");
    let mid = g.add_node("mid");
    let sink = g.add_node("sink");

    let e_sm = g.add_edge(src, mid, 10.0).unwrap();
    let e_ms = g.add_edge(mid, src, 20.0).unwrap();
    let e_mk = g.add_edge(mid, sink, 5.0).unwrap();

    assert!(g.has_edge(src, mid));
    assert!(g.has_edge(mid, src));
    assert!(g.has_edge(mid, sink));
    assert!(!g.has_edge(sink, mid));
    assert!(!g.has_edge(src, sink));

    assert_eq!(g.find_edge(src, mid), Some(e_sm));
    assert_eq!(g.find_edge(mid, src), Some(e_ms));
    assert_eq!(g.find_edge(mid, sink), Some(e_mk));
    assert_eq!(g.find_edge(sink, mid), None);

    assert_eq!(g.out_degree(src), Some(1));
    assert_eq!(g.in_degree(src), Some(1));
    assert_eq!(g.out_degree(mid), Some(2));
    assert_eq!(g.in_degree(mid), Some(1));
    assert_eq!(g.out_degree(sink), Some(0));
    assert_eq!(g.in_degree(sink), Some(1));

    let from_mid: Vec<_> = g
        .edges_from(mid)
        .map(|e| (e.id(), e.source(), e.target(), *e.weight()))
        .collect();
    assert_eq!(
        from_mid,
        vec![(e_ms, mid, src, 20.0), (e_mk, mid, sink, 5.0)]
    );

    let neigh_sink: Vec<_> = g.neighbors(sink).collect();
    assert!(neigh_sink.is_empty());
}

#[test]
fn undirected_symmetry_and_shared_edge_id() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");

    let edge_id = g.add_edge(a, b, 4.5).unwrap();

    assert_eq!(g.edge_count(), 1);
    assert_eq!(g.edges().count(), 1);
    assert_eq!(g.find_edge(a, b), Some(edge_id));
    assert_eq!(g.find_edge(b, a), Some(edge_id));
    assert!(g.has_edge(a, b));
    assert!(g.has_edge(b, a));
    assert_eq!(g.out_degree(a), Some(1));
    assert_eq!(g.in_degree(a), Some(1));
    assert_eq!(g.out_degree(b), Some(1));
    assert_eq!(g.in_degree(b), Some(1));

    let from_a: Vec<_> = g
        .edges_from(a)
        .map(|e| (e.id(), e.source(), e.target(), *e.weight()))
        .collect();
    let from_b: Vec<_> = g
        .edges_from(b)
        .map(|e| (e.id(), e.source(), e.target(), *e.weight()))
        .collect();
    assert_eq!(from_a, vec![(edge_id, a, b, 4.5)]);
    assert_eq!(from_b, vec![(edge_id, b, a, 4.5)]);

    // Alteracao de peso reflete nos dois sentidos
    *g.edge_weight_mut(edge_id).unwrap() = 11.25;
    assert_eq!(*g.edges_from(a).next().unwrap().weight(), 11.25);
    assert_eq!(*g.edges_from(b).next().unwrap().weight(), 11.25);
}

#[test]
fn update_edge_inserts_or_updates_in_place() {
    let mut dg = Graph::new_directed();
    let a = dg.add_node(1);
    let b = dg.add_node(2);

    let e1 = dg.update_edge(a, b, 10.0).unwrap();
    assert_eq!(dg.edge_count(), 1);
    assert_eq!(dg.edge_weight(e1), Some(&10.0));

    let e2 = dg.update_edge(a, b, 20.0).unwrap();
    assert_eq!(e1, e2);
    assert_eq!(dg.edge_count(), 1);
    assert_eq!(dg.edge_weight(e1), Some(&20.0));

    // Em grafo nao direcionado, atualizar via (b, a) atualiza a mesma aresta (a, b)
    let mut ug = Graph::new_undirected();
    let x = ug.add_node(1);
    let y = ug.add_node(2);

    let u1 = ug.add_edge(x, y, 5.0).unwrap();
    let u2 = ug.update_edge(y, x, 15.0).unwrap();
    assert_eq!(u1, u2);
    assert_eq!(ug.edge_count(), 1);
    assert_eq!(ug.edge_weight(u1), Some(&15.0));
}

#[test]
fn node_and_edge_weight_accessors_and_endpoints() {
    let mut g = Graph::new_directed();
    let a = g.add_node(String::from("Belem"));
    let b = g.add_node(String::from("Ananindeua"));
    let e = g.add_edge(a, b, 18_u32).unwrap();

    assert_eq!(g.node_weight(a).map(String::as_str), Some("Belem"));
    g.node_weight_mut(a).unwrap().push_str(" - PA");
    assert_eq!(g.node_weight(a).map(String::as_str), Some("Belem - PA"));

    assert_eq!(g.edge_weight(e), Some(&18));
    *g.edge_weight_mut(e).unwrap() = 22;
    assert_eq!(g.edge_weight(e), Some(&22));
    assert_eq!(g.edge_endpoints(e), Some((a, b)));

    let invalid_node = NodeId::new(99);
    let invalid_edge = EdgeId::new(99);
    assert_eq!(g.node_weight(invalid_node), None);
    assert_eq!(g.node_weight_mut(invalid_node), None);
    assert_eq!(g.edge_weight(invalid_edge), None);
    assert_eq!(g.edge_weight_mut(invalid_edge), None);
    assert_eq!(g.edge_endpoints(invalid_edge), None);
}

#[test]
fn clone_independence_and_non_copy_weights() {
    let mut original = Graph::new_undirected();
    let a = original.add_node(String::from("A"));
    let b = original.add_node(String::from("B"));
    let e = original.add_edge(a, b, 1.0_f64).unwrap();

    let mut cloned = original.clone();
    *cloned.node_weight_mut(a).unwrap() = String::from("A_cloned");
    *cloned.edge_weight_mut(e).unwrap() = 99.0;
    let c = cloned.add_node(String::from("C"));
    cloned.add_edge(b, c, 2.0).unwrap();

    assert_eq!(original.node_count(), 2);
    assert_eq!(original.edge_count(), 1);
    assert_eq!(original.node_weight(a).map(String::as_str), Some("A"));
    assert_eq!(original.edge_weight(e), Some(&1.0));

    // Verifica que a engine nao exige Copy nem Clone nos pesos em operacoes normais
    #[derive(Debug, PartialEq)]
    struct NonCopyWeight {
        cost: u32,
        tag: String,
    }

    let mut custom = Graph::new_undirected();
    let n0 = custom.add_node(NonCopyWeight {
        cost: 0,
        tag: String::from("n0"),
    });
    let n1 = custom.add_node(NonCopyWeight {
        cost: 1,
        tag: String::from("n1"),
    });
    let ce = custom
        .add_edge(
            n0,
            n1,
            NonCopyWeight {
                cost: 42,
                tag: String::from("road"),
            },
        )
        .unwrap();

    assert_eq!(custom.edge_weight(ce).unwrap().cost, 42);
    assert_eq!(custom.edges_from(n1).next().unwrap().weight().tag, "road");
}

#[test]
fn iterators_order_and_invalid_ids_never_panic() {
    let mut g = Graph::new_undirected();
    let ids: Vec<_> = (0..5).map(|i| g.add_node(i)).collect();
    let e0 = g.add_edge(ids[0], ids[1], 10).unwrap();
    let e1 = g.add_edge(ids[1], ids[2], 20).unwrap();
    let e2 = g.add_edge(ids[2], ids[3], 30).unwrap();

    let iterated_nodes: Vec<_> = g.nodes().collect();
    assert_eq!(iterated_nodes, ids);

    let iterated_edges: Vec<_> = g
        .edges()
        .map(|e| (e.id(), e.source(), e.target(), *e.weight()))
        .collect();
    assert_eq!(
        iterated_edges,
        vec![
            (e0, ids[0], ids[1], 10),
            (e1, ids[1], ids[2], 20),
            (e2, ids[2], ids[3], 30),
        ]
    );

    let bad_node = NodeId::new(usize::MAX);
    let bad_edge = EdgeId::new(usize::MAX);

    assert!(!g.contains_node(bad_node));
    assert!(!g.contains_edge(bad_edge));
    assert_eq!(g.find_edge(bad_node, ids[0]), None);
    assert_eq!(g.find_edge(ids[0], bad_node), None);
    assert!(!g.has_edge(bad_node, bad_node));
    assert_eq!(g.out_degree(bad_node), None);
    assert_eq!(g.in_degree(bad_node), None);
    assert_eq!(g.edges_from(bad_node).count(), 0);
    assert_eq!(g.neighbors(bad_node).count(), 0);
}

#[test]
fn best_case_disconnected_and_sparse_chain() {
    // Melhor caso: grafo totalmente desconexo (E = 0)
    let mut disconnected: Graph<usize, f64> = Graph::with_capacity(Direction::Undirected, 100, 0);
    let nodes: Vec<_> = (0..100).map(|i| disconnected.add_node(i)).collect();
    assert_eq!(disconnected.node_count(), 100);
    assert_eq!(disconnected.edge_count(), 0);
    for &v in &nodes {
        assert_eq!(disconnected.out_degree(v), Some(0));
        assert_eq!(disconnected.in_degree(v), Some(0));
    }

    // Caso esparso: cadeia linear de 500 vertices
    let n = 500;
    let mut chain = Graph::with_capacity(Direction::Directed, n, n - 1);
    let chain_nodes: Vec<_> = (0..n).map(|i| chain.add_node(i)).collect();
    for pair in chain_nodes.windows(2) {
        chain.add_edge(pair[0], pair[1], 1.0_f64).unwrap();
    }

    assert_eq!(chain.node_count(), n);
    assert_eq!(chain.edge_count(), n - 1);
    assert_eq!(chain.in_degree(chain_nodes[0]), Some(0));
    assert_eq!(chain.out_degree(chain_nodes[0]), Some(1));
    assert_eq!(chain.in_degree(chain_nodes[n - 1]), Some(1));
    assert_eq!(chain.out_degree(chain_nodes[n - 1]), Some(0));
    for &mid in &chain_nodes[1..(n - 1)] {
        assert_eq!(chain.in_degree(mid), Some(1));
        assert_eq!(chain.out_degree(mid), Some(1));
    }
}

#[test]
fn multiple_disconnected_components() {
    let mut g = Graph::new_undirected();
    // Componente 1: triangulo
    let t0 = g.add_node("t0");
    let t1 = g.add_node("t1");
    let t2 = g.add_node("t2");
    g.add_edge(t0, t1, 1).unwrap();
    g.add_edge(t1, t2, 1).unwrap();
    g.add_edge(t2, t0, 1).unwrap();

    // Componente 2: par
    let p0 = g.add_node("p0");
    let p1 = g.add_node("p1");
    g.add_edge(p0, p1, 2).unwrap();

    // Componente 3: isolado
    let iso = g.add_node("iso");

    assert_eq!(g.node_count(), 6);
    assert_eq!(g.edge_count(), 4);
    assert_eq!(g.out_degree(t0), Some(2));
    assert_eq!(g.out_degree(p0), Some(1));
    assert_eq!(g.out_degree(iso), Some(0));
    assert!(!g.has_edge(t0, p0));
    assert!(!g.has_edge(p1, iso));
    assert!(!g.has_edge(t2, iso));
}

#[test]
fn worst_case_complete_graphs_and_handshaking_lemma() {
    // Pior caso nao direcionado: K_50 (1225 arestas)
    let n_u = 50;
    let expected_u = n_u * (n_u - 1) / 2;
    let mut kn = Graph::with_capacity(Direction::Undirected, n_u, expected_u);
    let u_nodes: Vec<_> = (0..n_u).map(|i| kn.add_node(i)).collect();
    for i in 0..n_u {
        for j in (i + 1)..n_u {
            kn.add_edge(u_nodes[i], u_nodes[j], (i + j) as f64).unwrap();
        }
    }

    assert_eq!(kn.node_count(), n_u);
    assert_eq!(kn.edge_count(), expected_u);

    let sum_deg_u: usize = kn.nodes().map(|v| kn.out_degree(v).unwrap()).sum();
    assert_eq!(sum_deg_u, 2 * kn.edge_count());

    for i in 0..n_u {
        assert_eq!(kn.out_degree(u_nodes[i]), Some(n_u - 1));
        for j in 0..n_u {
            if i != j {
                assert_eq!(
                    kn.add_edge(u_nodes[i], u_nodes[j], 0.0),
                    Err(GraphError::DuplicateEdge {
                        source: u_nodes[i],
                        target: u_nodes[j]
                    })
                );
            }
        }
    }

    // Pior caso direcionado: D_40 (1560 arestas)
    let n_d = 40;
    let expected_d = n_d * (n_d - 1);
    let mut dn = Graph::with_capacity(Direction::Directed, n_d, expected_d);
    let d_nodes: Vec<_> = (0..n_d).map(|i| dn.add_node(i)).collect();
    for i in 0..n_d {
        for j in 0..n_d {
            if i != j {
                dn.add_edge(d_nodes[i], d_nodes[j], (i * n_d + j) as f64)
                    .unwrap();
            }
        }
    }

    assert_eq!(dn.node_count(), n_d);
    assert_eq!(dn.edge_count(), expected_d);

    let sum_out_d: usize = dn.nodes().map(|v| dn.out_degree(v).unwrap()).sum();
    let sum_in_d: usize = dn.nodes().map(|v| dn.in_degree(v).unwrap()).sum();
    assert_eq!(sum_out_d, dn.edge_count());
    assert_eq!(sum_in_d, dn.edge_count());
    for &v in &d_nodes {
        assert_eq!(dn.out_degree(v), Some(n_d - 1));
        assert_eq!(dn.in_degree(v), Some(n_d - 1));
    }
}

#[test]
fn oracle_consistency_directed_and_undirected() {
    // Gerador LCG deterministico para comparar Graph contra um oraculo HashMap
    let mut seed: u64 = 0x5EED_CAFE_1234_5678;
    let mut next_usize = |bound: usize| -> usize {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) as usize) % bound
    };

    for dir in [Direction::Directed, Direction::Undirected] {
        let n = 30;
        let mut g = Graph::new(dir);
        let nodes: Vec<_> = (0..n).map(|i| g.add_node(i)).collect();
        let mut oracle: HashMap<(usize, usize), f64> = HashMap::new();

        for step in 0..600 {
            let u = next_usize(n);
            let v = next_usize(n);
            let w = (step as f64) * 0.5 + 1.0;
            let key = if dir == Direction::Directed || u < v {
                (u, v)
            } else {
                (v, u)
            };

            if step % 3 == 0 {
                // Testa update_edge
                let res = g.update_edge(nodes[u], nodes[v], w);
                if u == v {
                    assert_eq!(res, Err(GraphError::SelfLoopNotAllowed(nodes[u])));
                } else {
                    let edge_id = res.unwrap();
                    oracle.insert(key, w);
                    assert_eq!(g.edge_weight(edge_id), Some(&w));
                }
            } else {
                // Testa add_edge
                let res = g.add_edge(nodes[u], nodes[v], w);
                if u == v {
                    assert_eq!(res, Err(GraphError::SelfLoopNotAllowed(nodes[u])));
                } else if let Entry::Vacant(entry) = oracle.entry(key) {
                    let edge_id = res.unwrap();
                    entry.insert(w);
                    assert_eq!(g.edge_weight(edge_id), Some(&w));
                } else {
                    assert_eq!(
                        res,
                        Err(GraphError::DuplicateEdge {
                            source: nodes[u],
                            target: nodes[v]
                        })
                    );
                }
            }
        }

        assert_eq!(g.edge_count(), oracle.len());
        assert_eq!(g.edges().count(), oracle.len());

        for i in 0..n {
            for j in 0..n {
                let key = if dir == Direction::Directed || i < j {
                    (i, j)
                } else {
                    (j, i)
                };
                match oracle.get(&key) {
                    Some(&expected_w) => {
                        let edge_id = g.find_edge(nodes[i], nodes[j]).unwrap();
                        assert_eq!(g.edge_weight(edge_id), Some(&expected_w));
                        assert!(g.has_edge(nodes[i], nodes[j]));
                    }
                    None => {
                        assert_eq!(g.find_edge(nodes[i], nodes[j]), None);
                        assert!(!g.has_edge(nodes[i], nodes[j]));
                    }
                }
            }
        }

        let sum_out: usize = g.nodes().map(|v| g.out_degree(v).unwrap()).sum();
        let sum_in: usize = g.nodes().map(|v| g.in_degree(v).unwrap()).sum();
        if dir == Direction::Directed {
            assert_eq!(sum_out, oracle.len());
            assert_eq!(sum_in, oracle.len());
        } else {
            assert_eq!(sum_out, 2 * oracle.len());
            assert_eq!(sum_in, 2 * oracle.len());
        }
    }
}

#[test]
fn dijkstra_and_aco_indexing_contracts() {
    // Contrato 1: grafo nao direcionado (simetria de feromonio + distancias O(1))
    let mut ug = Graph::new_undirected();
    let a = ug.add_node("A");
    let b = ug.add_node("B");
    let c = ug.add_node("C");
    let e_ab = ug.add_edge(a, b, 2.5_f64).unwrap();
    let e_bc = ug.add_edge(b, c, 3.0_f64).unwrap();

    // Simulacao de relaxamento estilo Dijkstra com Vec indexado por NodeId
    let mut dist = vec![f64::INFINITY; ug.node_count()];
    dist[a.index()] = 0.0;
    for edge in ug.edges_from(a) {
        let cand = dist[a.index()] + *edge.weight();
        if cand < dist[edge.target().index()] {
            dist[edge.target().index()] = cand;
        }
    }
    assert_eq!(dist[a.index()], 0.0);
    assert_eq!(dist[b.index()], 2.5);
    assert!(dist[c.index()].is_infinite());

    // Simulacao de deposito de feromonio estilo ACO com Vec indexado por EdgeId
    let mut pheromones = vec![1.0_f64; ug.edge_count()];
    for edge in ug.edges_from(a) {
        if edge.target() == b {
            pheromones[edge.id().index()] += 0.75;
        }
    }
    for edge in ug.edges_from(b) {
        if edge.target() == c {
            pheromones[edge.id().index()] += 0.5;
        }
    }

    // Formiga percorrendo no sentido inverso c -> b -> a ve os mesmos feromonios
    let back_cb = ug.edges_from(c).find(|e| e.target() == b).unwrap();
    let back_ba = ug.edges_from(b).find(|e| e.target() == a).unwrap();
    assert_eq!(back_cb.id(), e_bc);
    assert_eq!(back_ba.id(), e_ab);
    assert_eq!(pheromones[back_cb.id().index()], 1.5);
    assert_eq!(pheromones[back_ba.id().index()], 1.75);

    // Contrato 2: grafo direcionado (feromonios independentes em sentidos opostos)
    let mut dg = Graph::new_directed();
    let x = dg.add_node("X");
    let y = dg.add_node("Y");
    let e_xy = dg.add_edge(x, y, 4.0_f64).unwrap();
    let e_yx = dg.add_edge(y, x, 4.0_f64).unwrap();

    let mut d_pheromones = vec![1.0_f64; dg.edge_count()];
    d_pheromones[e_xy.index()] += 2.0;

    assert_eq!(d_pheromones[e_xy.index()], 3.0);
    assert_eq!(d_pheromones[e_yx.index()], 1.0);
}

#[test]
fn neighbors_matches_edges_from_for_populated_graphs() {
    for dir in [Direction::Directed, Direction::Undirected] {
        let mut g = Graph::new(dir);
        let a = g.add_node("A");
        let b = g.add_node("B");
        let c = g.add_node("C");
        let d = g.add_node("D");

        g.add_edge(a, b, 1.0).unwrap();
        g.add_edge(a, c, 2.0).unwrap();
        g.add_edge(a, d, 3.0).unwrap();
        g.add_edge(b, c, 4.0).unwrap();

        for v in g.nodes() {
            let via_neighbors: Vec<_> = g.neighbors(v).collect();
            let via_edges_from: Vec<_> = g.edges_from(v).map(|e| e.target()).collect();
            assert_eq!(via_neighbors, via_edges_from);
        }

        assert_eq!(g.neighbors(a).collect::<Vec<_>>(), vec![b, c, d]);
        if dir == Direction::Directed {
            assert_eq!(g.neighbors(b).collect::<Vec<_>>(), vec![c]);
            assert_eq!(g.neighbors(d).collect::<Vec<_>>(), Vec::<NodeId>::new());
        } else {
            assert_eq!(g.neighbors(b).collect::<Vec<_>>(), vec![a, c]);
            assert_eq!(g.neighbors(d).collect::<Vec<_>>(), vec![a]);
        }
    }
}

#[test]
fn ids_work_in_hash_and_ordered_collections() {
    let mut g = Graph::new_directed();
    let n0 = g.add_node("n0");
    let n1 = g.add_node("n1");
    let n2 = g.add_node("n2");

    let e0 = g.add_edge(n0, n1, 1).unwrap();
    let e1 = g.add_edge(n1, n2, 2).unwrap();
    let e2 = g.add_edge(n2, n0, 3).unwrap();

    let mut visited = HashSet::new();
    visited.insert(n2);
    visited.insert(n0);
    visited.insert(n2);
    assert_eq!(visited.len(), 2);
    assert!(visited.contains(&n0));
    assert!(!visited.contains(&n1));

    let ordered_nodes: Vec<_> = BTreeSet::from([n2, n0, n1]).into_iter().collect();
    assert_eq!(ordered_nodes, vec![n0, n1, n2]);

    let mut used_edges = HashSet::new();
    used_edges.insert(e1);
    used_edges.insert(e0);
    used_edges.insert(e1);
    assert_eq!(used_edges.len(), 2);
    assert!(used_edges.contains(&e0));
    assert!(!used_edges.contains(&e2));

    let ordered_edges: Vec<_> = BTreeSet::from([e2, e0, e1]).into_iter().collect();
    assert_eq!(ordered_edges, vec![e0, e1, e2]);
}

#[test]
fn directed_star_degrees_and_undirected_reverse_update_endpoints() {
    // In-star direcionada: todas as arestas apontam para o hub
    let n = 100;
    let mut in_star = Graph::with_capacity(Direction::Directed, n, n - 1);
    let hub = in_star.add_node("hub");
    let leaves: Vec<_> = (1..n).map(|_| in_star.add_node("leaf")).collect();
    for &leaf in &leaves {
        in_star.add_edge(leaf, hub, 1.0).unwrap();
    }

    assert_eq!(in_star.in_degree(hub), Some(n - 1));
    assert_eq!(in_star.out_degree(hub), Some(0));
    for &leaf in &leaves {
        assert_eq!(in_star.in_degree(leaf), Some(0));
        assert_eq!(in_star.out_degree(leaf), Some(1));
    }

    // Out-star direcionada: todas as arestas saem do hub
    let mut out_star = Graph::with_capacity(Direction::Directed, n, n - 1);
    let out_hub = out_star.add_node("hub");
    let out_leaves: Vec<_> = (1..n).map(|_| out_star.add_node("leaf")).collect();
    for &leaf in &out_leaves {
        out_star.add_edge(out_hub, leaf, 2.0).unwrap();
    }

    assert_eq!(out_star.out_degree(out_hub), Some(n - 1));
    assert_eq!(out_star.in_degree(out_hub), Some(0));
    for &leaf in &out_leaves {
        assert_eq!(out_star.out_degree(leaf), Some(0));
        assert_eq!(out_star.in_degree(leaf), Some(1));
    }

    // update_edge reverso em grafo nao direcionado preserva extremos e nao duplica adjacencia
    let mut ug = Graph::new_undirected();
    let a = ug.add_node("A");
    let b = ug.add_node("B");
    let id = ug.add_edge(a, b, 5.0).unwrap();
    let updated_id = ug.update_edge(b, a, 12.5).unwrap();

    assert_eq!(id, updated_id);
    assert_eq!(ug.edge_endpoints(id), Some((a, b)));
    assert_eq!(ug.edge_weight(id), Some(&12.5));
    assert_eq!(ug.edges().count(), 1);
    assert_eq!(ug.out_degree(a), Some(1));
    assert_eq!(ug.out_degree(b), Some(1));
    assert_eq!(ug.neighbors(a).collect::<Vec<_>>(), vec![b]);
    assert_eq!(ug.neighbors(b).collect::<Vec<_>>(), vec![a]);
}
