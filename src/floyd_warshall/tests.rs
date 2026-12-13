//! Testes do Floyd–Warshall.

use super::*;
use crate::graph_core::{Graph, NodeId};

/// O vértice de índice `i` (nos testes, os índices são conhecidos).
fn id(i: usize) -> NodeId {
    NodeId::new(i)
}

/// Grafo direcionado com `n` vértices e as arestas `(origem, destino, peso)`.
fn directed(n: usize, edges: &[(usize, usize, f64)]) -> Graph<(), f64> {
    build(Graph::new_directed(), n, edges)
}

/// Grafo não direcionado com `n` vértices e as arestas `{u, v}` com seu peso.
fn undirected(n: usize, edges: &[(usize, usize, f64)]) -> Graph<(), f64> {
    build(Graph::new_undirected(), n, edges)
}

fn build(mut graph: Graph<(), f64>, n: usize, edges: &[(usize, usize, f64)]) -> Graph<(), f64> {
    for _ in 0..n {
        graph.add_node(());
    }
    for &(source, target, weight) in edges {
        graph
            .add_edge(id(source), id(target), weight)
            .expect("aresta válida no teste");
    }
    graph
}

// ---------------------------------------------------------------------------
// Tabela inicial: diagonal zero, arestas diretas e "sem caminho"
// ---------------------------------------------------------------------------

#[test]
fn empty_graph_gives_empty_table() {
    let paths = floyd_warshall(&directed(0, &[])).unwrap();
    assert_eq!(paths.node_count(), 0);
    assert_eq!(paths.distance(id(0), id(0)), None);
    assert_eq!(paths.distances_from(id(0)), None);
}

#[test]
fn single_node_is_at_distance_zero_from_itself() {
    let paths = floyd_warshall(&directed(1, &[])).unwrap();
    assert_eq!(paths.node_count(), 1);
    assert_eq!(paths.distance(id(0), id(0)), Some(0.0));
    assert_eq!(paths.distances_from(id(0)), Some(&[0.0][..]));
}

#[test]
fn direct_edge_is_one_way_in_directed_graph() {
    let paths = floyd_warshall(&directed(2, &[(0, 1, 2.5)])).unwrap();
    assert_eq!(paths.distance(id(0), id(1)), Some(2.5));
    assert_eq!(paths.distance(id(1), id(0)), None);
    assert_eq!(paths.distances_from(id(1)), Some(&[f64::INFINITY, 0.0][..]));
}

#[test]
fn edge_works_both_ways_in_undirected_graph() {
    let paths = floyd_warshall(&undirected(2, &[(0, 1, 2.5)])).unwrap();
    assert_eq!(paths.distance(id(0), id(1)), Some(2.5));
    assert_eq!(paths.distance(id(1), id(0)), Some(2.5));
}

#[test]
fn unknown_node_gives_none() {
    let paths = floyd_warshall(&directed(2, &[(0, 1, 1.0)])).unwrap();
    assert_eq!(paths.distance(id(0), id(2)), None);
    assert_eq!(paths.distance(id(5), id(0)), None);
    assert_eq!(paths.distances_from(id(2)), None);
}

#[test]
fn result_is_a_snapshot_of_the_graph() {
    let mut graph = directed(2, &[]);
    let edge = graph.add_edge(id(0), id(1), 2.5).unwrap();
    let paths = floyd_warshall(&graph).unwrap();

    *graph.edge_weight_mut(edge).unwrap() = 100.0;

    assert_eq!(paths.distance(id(0), id(1)), Some(2.5));
}

// ---------------------------------------------------------------------------
// As rodadas k: exemplos conferidos à mão e casos de melhor e pior caso
// ---------------------------------------------------------------------------

/// O grafo de 5 vértices do capítulo 25 do Cormen (no livro, vértices 1 a 5;
/// aqui, 0 a 4).
const CORMEN: [(usize, usize, f64); 9] = [
    (0, 1, 3.0),
    (0, 2, 8.0),
    (0, 4, -4.0),
    (1, 3, 1.0),
    (1, 4, 7.0),
    (2, 1, 4.0),
    (3, 0, 2.0),
    (3, 2, -5.0),
    (4, 3, 6.0),
];

/// As distâncias finais que o livro mostra para esse grafo.
const CORMEN_DISTANCES: [[f64; 5]; 5] = [
    [0.0, 1.0, -3.0, 2.0, -4.0],
    [3.0, 0.0, -4.0, 1.0, -1.0],
    [7.0, 4.0, 0.0, 5.0, 3.0],
    [2.0, -1.0, -5.0, 0.0, -2.0],
    [8.0, 5.0, 1.0, 6.0, 0.0],
];

/// O exemplo resolvido à mão no guia (`docs/grafos/floyd_warshall.md`).
const GUIDE: [(usize, usize, f64); 7] = [
    (0, 1, 4.0),
    (0, 2, 1.0),
    (2, 1, 2.0),
    (1, 3, 1.0),
    (2, 3, 5.0),
    (3, 0, 3.0),
    (1, 2, -1.0),
];

/// A tabela final do exemplo do guia.
const GUIDE_DISTANCES: [[f64; 4]; 4] = [
    [0.0, 3.0, 1.0, 4.0],
    [4.0, 0.0, -1.0, 1.0],
    [6.0, 2.0, 0.0, 3.0],
    [3.0, 6.0, 4.0, 0.0],
];

/// Confere a tabela inteira de distâncias.
fn assert_all_distances<const N: usize>(paths: &ShortestPaths, expected: &[[f64; N]; N]) {
    assert_eq!(paths.node_count(), N);
    for (i, row) in expected.iter().enumerate() {
        for (j, &value) in row.iter().enumerate() {
            assert_eq!(
                paths.distance(id(i), id(j)),
                Some(value),
                "distância de {i} até {j}"
            );
        }
    }
}

#[test]
fn cormen_example_distances_match_the_book() {
    let paths = floyd_warshall(&directed(5, &CORMEN)).unwrap();
    assert_all_distances(&paths, &CORMEN_DISTANCES);
}

#[test]
fn guide_example_distances() {
    let paths = floyd_warshall(&directed(4, &GUIDE)).unwrap();
    assert_all_distances(&paths, &GUIDE_DISTANCES);
}

#[test]
fn undirected_triangle_is_symmetric() {
    let paths = floyd_warshall(&undirected(3, &[(0, 1, 1.0), (1, 2, 2.0), (0, 2, 5.0)])).unwrap();
    assert_eq!(paths.distance(id(0), id(2)), Some(3.0));
    assert_eq!(paths.distance(id(2), id(0)), Some(3.0));
}

#[test]
fn negative_edge_beats_direct_edge() {
    // Ir direto custa 2, mas o desvio por 2 custa 5 + (−4) = 1.
    let paths = floyd_warshall(&directed(3, &[(0, 1, 2.0), (0, 2, 5.0), (2, 1, -4.0)])).unwrap();
    assert_eq!(paths.distance(id(0), id(1)), Some(1.0));
}

#[test]
fn best_case_graph_without_edges() {
    // Melhor caso: ninguém alcança ninguém, então cada rodada k só percorre a
    // linha do próprio k (as outras são puladas).
    let n = 40;
    let paths = floyd_warshall(&directed(n, &[])).unwrap();
    for i in 0..n {
        for j in 0..n {
            let expected = if i == j { Some(0.0) } else { None };
            assert_eq!(paths.distance(id(i), id(j)), expected);
        }
    }
}

/// Grafo completo do pior caso: todos alcançam todos desde o começo, então
/// nenhuma linha é pulada. Com peso (i − j)², o melhor é andar de um em um
/// vértice, e a distância de i até j é |i − j|.
fn complete_graph_with_squared_steps(n: usize) -> Graph<(), f64> {
    let mut edges = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if i != j {
                let step = i.abs_diff(j) as f64;
                edges.push((i, j, step * step));
            }
        }
    }
    directed(n, &edges)
}

#[test]
fn worst_case_complete_graph() {
    let n = 30;
    let paths = floyd_warshall(&complete_graph_with_squared_steps(n)).unwrap();
    for i in 0..n {
        for j in 0..n {
            assert_eq!(
                paths.distance(id(i), id(j)),
                Some(i.abs_diff(j) as f64),
                "distância de {i} até {j}"
            );
        }
    }
}

#[test]
fn decimal_weights_follow_floating_point_sums() {
    // Com casas decimais, a distância é a soma feita pelo computador:
    // 0.1 + 0.2 dá 0.30000000000000004, como em qualquer conta com f64.
    let paths = floyd_warshall(&directed(3, &[(0, 1, 0.1), (1, 2, 0.2)])).unwrap();
    assert_eq!(paths.distance(id(0), id(2)), Some(0.1 + 0.2));
}

// ---------------------------------------------------------------------------
// Caminhos: reconstruídos pela matriz de predecessores
// ---------------------------------------------------------------------------

/// Lista de vértices a partir dos índices.
fn ids(indices: &[usize]) -> Vec<NodeId> {
    indices.iter().map(|&i| id(i)).collect()
}

#[test]
fn cormen_example_paths_match_the_book() {
    let paths = floyd_warshall(&directed(5, &CORMEN)).unwrap();
    assert_eq!(paths.path(id(0), id(1)), Some(ids(&[0, 4, 3, 2, 1])));
    assert_eq!(paths.path(id(2), id(0)), Some(ids(&[2, 1, 3, 0])));
    assert_eq!(paths.path(id(4), id(2)), Some(ids(&[4, 3, 2])));
    assert_eq!(paths.path(id(1), id(4)), Some(ids(&[1, 3, 0, 4])));
}

#[test]
fn guide_example_paths() {
    let paths = floyd_warshall(&directed(4, &GUIDE)).unwrap();
    assert_eq!(paths.path(id(0), id(3)), Some(ids(&[0, 2, 1, 3])));
    assert_eq!(paths.path(id(2), id(0)), Some(ids(&[2, 1, 3, 0])));
    assert_eq!(paths.path(id(3), id(1)), Some(ids(&[3, 0, 2, 1])));
}

#[test]
fn path_to_itself_is_the_node_alone() {
    let paths = floyd_warshall(&directed(5, &CORMEN)).unwrap();
    assert_eq!(paths.path(id(3), id(3)), Some(ids(&[3])));
}

#[test]
fn no_path_gives_none() {
    let paths = floyd_warshall(&directed(2, &[(0, 1, 1.0)])).unwrap();
    assert_eq!(paths.path(id(1), id(0)), None);
    assert_eq!(paths.path(id(0), id(9)), None);
}

#[test]
fn worst_case_paths_walk_one_step_at_a_time() {
    let paths = floyd_warshall(&complete_graph_with_squared_steps(30)).unwrap();
    let forward: Vec<usize> = (0..30).collect();
    let backward: Vec<usize> = (0..30).rev().collect();
    assert_eq!(paths.path(id(0), id(29)), Some(ids(&forward)));
    assert_eq!(paths.path(id(29), id(0)), Some(ids(&backward)));
}

#[test]
fn undirected_path_can_be_read_backwards() {
    let paths = floyd_warshall(&undirected(3, &[(0, 1, 1.0), (1, 2, 2.0), (0, 2, 5.0)])).unwrap();
    assert_eq!(paths.path(id(2), id(0)), Some(ids(&[2, 1, 0])));
}

#[test]
fn path_stops_on_inconsistent_predecessors() {
    // Tabela montada à mão com um predecessor que aponta para si mesmo.
    // Isso não sai do algoritmo, mas a reconstrução precisa terminar mesmo
    // assim, sem entrar em laço infinito.
    let broken = ShortestPaths {
        node_count: 2,
        distances: vec![0.0, 1.0, 1.0, 0.0],
        predecessors: vec![None, Some(id(1)), Some(id(0)), None],
    };
    assert_eq!(broken.path(id(0), id(1)), None);
}
