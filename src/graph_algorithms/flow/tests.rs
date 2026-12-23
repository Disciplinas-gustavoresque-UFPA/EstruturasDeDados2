use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::{MaxFlow, dinic, dinic_with, edmonds_karp, edmonds_karp_with};
use crate::graph_algorithms::error::SearchError;
use crate::graph_core::{EdgeId, Graph, NodeId};

type Network = Graph<(), u64>;

fn build(n: usize, edges: &[(usize, usize, u64)]) -> (Network, Vec<NodeId>) {
    let mut g = Graph::new_directed();
    let nodes: Vec<NodeId> = (0..n).map(|_| g.add_node(())).collect();
    for &(u, v, c) in edges {
        g.add_edge(nodes[u], nodes[v], c).unwrap();
    }
    (g, nodes)
}

fn both(g: &Network, s: NodeId, t: NodeId) -> [MaxFlow; 2] {
    [edmonds_karp(g, s, t).unwrap(), dinic(g, s, t).unwrap()]
}

/// Valida capacidade, conservacao de fluxo, valor e corte minimo de um resultado.
fn assert_valid(g: &Network, s: NodeId, t: NodeId, flow: &MaxFlow) {
    let n = g.node_count();
    let mut balance = vec![0i128; n];

    for edge in g.edges() {
        let f = flow.edge_flow(edge.id()).expect("fluxo da aresta");
        assert!(f <= *edge.weight(), "fluxo acima da capacidade");
        balance[edge.source().index()] -= i128::from(f);
        balance[edge.target().index()] += i128::from(f);
    }
    for (i, &b) in balance.iter().enumerate() {
        if i == s.index() {
            assert_eq!(
                -b,
                i128::from(flow.value()),
                "valor != saida liquida da origem"
            );
        } else if i == t.index() {
            assert_eq!(
                b,
                i128::from(flow.value()),
                "valor != entrada liquida do destino"
            );
        } else {
            assert_eq!(b, 0, "conservacao violada no vertice {i}");
        }
    }

    assert!(flow.is_on_source_side(s));
    assert!(!flow.is_on_source_side(t));
    let cut: u64 = flow
        .min_cut_edges()
        .iter()
        .map(|&e| *g.edge_weight(e).unwrap())
        .sum();
    assert_eq!(cut, flow.value(), "capacidade do corte != fluxo maximo");
    for &e in flow.min_cut_edges() {
        let (u, v) = g.edge_endpoints(e).unwrap();
        assert!(flow.is_on_source_side(u) && !flow.is_on_source_side(v));
        assert_eq!(
            flow.edge_flow(e),
            g.edge_weight(e).copied(),
            "aresta do corte nao saturada"
        );
    }
}

/// Corte minimo por forca bruta: testa todos os subconjuntos que contem `s` e nao contem `t`.
fn brute_force_min_cut(n: usize, edges: &[(usize, usize, u64)], s: usize, t: usize) -> u64 {
    let others: Vec<usize> = (0..n).filter(|&i| i != s && i != t).collect();
    let mut best = u64::MAX;
    for mask in 0u32..(1 << others.len()) {
        let mut inside = vec![false; n];
        inside[s] = true;
        for (bit, &node) in others.iter().enumerate() {
            inside[node] = mask & (1 << bit) != 0;
        }
        let cut: u64 = edges
            .iter()
            .filter(|&&(u, v, _)| inside[u] && !inside[v])
            .map(|&(_, _, c)| c)
            .sum();
        best = best.min(cut);
    }
    best
}

#[test]
fn rede_classica_do_clrs_tem_fluxo_23() {
    let (g, n) = build(
        6,
        &[
            (0, 1, 16),
            (0, 2, 13),
            (1, 2, 10),
            (2, 1, 4),
            (1, 3, 12),
            (3, 2, 9),
            (2, 4, 14),
            (4, 3, 7),
            (3, 5, 20),
            (4, 5, 4),
        ],
    );
    for flow in both(&g, n[0], n[5]) {
        assert_eq!(flow.value(), 23);
        assert_valid(&g, n[0], n[5], &flow);
    }
}

#[test]
fn caminho_unico_limitado_pelo_gargalo() {
    let (g, n) = build(4, &[(0, 1, 10), (1, 2, 3), (2, 3, 8)]);
    for flow in both(&g, n[0], n[3]) {
        assert_eq!(flow.value(), 3);
        assert_valid(&g, n[0], n[3], &flow);
        assert_eq!(flow.min_cut_edges().len(), 1);
        assert_eq!(flow.min_cut_source_side(), vec![n[0], n[1]]);
    }
}

#[test]
fn caminhos_paralelos_somam() {
    let (g, n) = build(4, &[(0, 1, 5), (1, 3, 5), (0, 2, 7), (2, 3, 4)]);
    for flow in both(&g, n[0], n[3]) {
        assert_eq!(flow.value(), 9);
        assert_valid(&g, n[0], n[3], &flow);
    }
}

#[test]
fn sem_caminho_o_fluxo_e_zero() {
    let (g, n) = build(4, &[(0, 1, 5), (2, 3, 5)]);
    for flow in both(&g, n[0], n[3]) {
        assert_eq!(flow.value(), 0);
        assert!(flow.min_cut_edges().is_empty());
        assert_valid(&g, n[0], n[3], &flow);
    }
}

#[test]
fn capacidade_zero_bloqueia_a_aresta() {
    let (g, n) = build(3, &[(0, 1, 0), (1, 2, 9), (0, 2, 2)]);
    for flow in both(&g, n[0], n[2]) {
        assert_eq!(flow.value(), 2);
        assert_valid(&g, n[0], n[2], &flow);
    }
}

#[test]
fn arestas_antiparalelas_sao_independentes() {
    let (g, n) = build(3, &[(0, 1, 4), (1, 0, 6), (1, 2, 5), (2, 1, 3)]);
    for flow in both(&g, n[0], n[2]) {
        assert_eq!(flow.value(), 4);
        assert_valid(&g, n[0], n[2], &flow);
    }
}

#[test]
fn desvio_exige_cancelar_fluxo_pela_aresta_reversa() {
    // O caminho 0-1-2-3 e o mais curto, mas o fluxo maximo (2) exige desfazer a aresta 1->2.
    let (g, n) = build(4, &[(0, 1, 1), (0, 2, 1), (1, 2, 1), (1, 3, 1), (2, 3, 1)]);
    for flow in both(&g, n[0], n[3]) {
        assert_eq!(flow.value(), 2);
        assert_valid(&g, n[0], n[3], &flow);
    }
}

#[test]
fn funcao_de_capacidade_customizada() {
    let mut g: Graph<(), (u32, &str)> = Graph::new_directed();
    let n: Vec<NodeId> = (0..3).map(|_| g.add_node(())).collect();
    g.add_edge(n[0], n[1], (7, "a")).unwrap();
    g.add_edge(n[1], n[2], (4, "b")).unwrap();

    let ek = edmonds_karp_with(&g, n[0], n[2], |&(c, _)| u64::from(c)).unwrap();
    let di = dinic_with(&g, n[0], n[2], |&(c, _)| u64::from(c)).unwrap();
    assert_eq!(ek.value(), 4);
    assert_eq!(di.value(), 4);
}

#[test]
fn rejeita_entradas_invalidas() {
    let (g, n) = build(3, &[(0, 1, 1), (1, 2, 1)]);

    let missing = {
        let mut other: Network = Graph::new_directed();
        (0..10).map(|_| other.add_node(())).last().unwrap()
    };
    assert_eq!(
        edmonds_karp(&g, n[0], missing).unwrap_err(),
        SearchError::NodeNotFound(missing)
    );
    assert_eq!(
        dinic(&g, missing, n[2]).unwrap_err(),
        SearchError::NodeNotFound(missing)
    );
    assert!(matches!(
        edmonds_karp(&g, n[1], n[1]),
        Err(SearchError::InvalidParameter(_))
    ));
    assert!(matches!(
        dinic(&g, n[2], n[2]),
        Err(SearchError::InvalidParameter(_))
    ));

    let mut undirected: Network = Graph::new_undirected();
    let a = undirected.add_node(());
    let b = undirected.add_node(());
    undirected.add_edge(a, b, 1).unwrap();
    assert!(matches!(
        edmonds_karp(&undirected, a, b),
        Err(SearchError::InvalidParameter(_))
    ));
    assert!(matches!(
        dinic(&undirected, a, b),
        Err(SearchError::InvalidParameter(_))
    ));
}

#[test]
fn rejeita_soma_de_capacidades_da_origem_que_estoura_u64() {
    let (g, n) = build(3, &[(0, 1, u64::MAX), (0, 2, 1), (1, 2, 1)]);
    assert!(matches!(
        edmonds_karp(&g, n[0], n[2]),
        Err(SearchError::InvalidParameter(_))
    ));
    assert!(matches!(
        dinic(&g, n[0], n[2]),
        Err(SearchError::InvalidParameter(_))
    ));
}

#[test]
fn capacidade_maxima_isolada_nao_estoura() {
    let (g, n) = build(2, &[(0, 1, u64::MAX)]);
    for flow in both(&g, n[0], n[1]) {
        assert_eq!(flow.value(), u64::MAX);
    }
}

#[test]
fn consultas_fora_do_grafo_retornam_none_ou_false() {
    let (g, n) = build(2, &[(0, 1, 3)]);
    let flow = dinic(&g, n[0], n[1]).unwrap();

    assert_eq!(flow.edge_flow(EdgeId::new(0)), Some(3));
    assert_eq!(flow.edge_flow(EdgeId::new(99)), None);
    assert!(flow.is_on_source_side(n[0]));
    assert!(!flow.is_on_source_side(NodeId::new(99)));
    assert_eq!(flow.edge_flows(), &[3]);
}

#[test]
fn cadeia_muito_longa_nao_estoura_a_pilha() {
    let n = 100_000;
    let edges: Vec<(usize, usize, u64)> = (0..n - 1).map(|i| (i, i + 1, 5)).collect();
    let (g, nodes) = build(n, &edges);
    for flow in both(&g, nodes[0], nodes[n - 1]) {
        assert_eq!(flow.value(), 5);
    }
}

#[test]
fn edmonds_karp_dinic_e_forca_bruta_concordam_em_redes_pequenas() {
    let mut rng = StdRng::seed_from_u64(0x00F1_0A11);

    for _ in 0..400 {
        let n = rng.gen_range(2..=8);
        let mut edges = Vec::new();
        for u in 0..n {
            for v in 0..n {
                if u != v && rng.gen_bool(0.4) {
                    edges.push((u, v, rng.gen_range(0..=10u64)));
                }
            }
        }
        let (g, nodes) = build(n, &edges);
        let (s, t) = (0, n - 1);
        let expected = brute_force_min_cut(n, &edges, s, t);

        for flow in both(&g, nodes[s], nodes[t]) {
            assert_eq!(flow.value(), expected, "rede: {edges:?}");
            assert_valid(&g, nodes[s], nodes[t], &flow);
        }
    }
}

#[test]
fn edmonds_karp_e_dinic_concordam_em_redes_maiores() {
    let mut rng = StdRng::seed_from_u64(7);

    for _ in 0..40 {
        let n = rng.gen_range(20..=80);
        let mut edges = Vec::new();
        for u in 0..n {
            for v in 0..n {
                if u != v && rng.gen_bool(0.1) {
                    edges.push((u, v, rng.gen_range(1..=1_000u64)));
                }
            }
        }
        let (g, nodes) = build(n, &edges);
        let ek = edmonds_karp(&g, nodes[0], nodes[n - 1]).unwrap();
        let di = dinic(&g, nodes[0], nodes[n - 1]).unwrap();

        assert_eq!(ek.value(), di.value());
        assert_valid(&g, nodes[0], nodes[n - 1], &ek);
        assert_valid(&g, nodes[0], nodes[n - 1], &di);
    }
}
