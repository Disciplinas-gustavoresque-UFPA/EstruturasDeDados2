//! Testes do Floyd–Warshall.

use super::algorithm::{filled_vec, table_len};
use super::shortest_paths::Predecessor;
use super::*;
use crate::graph_core::{EdgeId, Graph, NodeId};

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
        predecessors: vec![
            None,
            Some(Predecessor::new(id(1))),
            Some(Predecessor::new(id(0))),
            None,
        ],
    };
    assert_eq!(broken.path(id(0), id(1)), None);
}

#[test]
fn tables_use_12_bytes_per_pair() {
    // Cada par guarda a distância (f64, 8 bytes) e o vértice anterior
    // (4 bytes: o número do vértice mais 1, com o 0 para "nenhum").
    let paths = floyd_warshall(&directed(2, &[(0, 1, 1.0)])).unwrap();
    let per_pair =
        std::mem::size_of_val(&paths.distances[0]) + std::mem::size_of_val(&paths.predecessors[0]);
    assert_eq!(per_pair, 12);
}

#[test]
fn predecessor_keeps_the_vertex_number() {
    // Do primeiro vértice ao maior número que cabe (u32::MAX − 1): guardar
    // em 4 bytes e ler de volta dá o mesmo vértice.
    for i in [0, 1, 65_535, u32::MAX as usize - 1] {
        assert_eq!(Predecessor::new(id(i)).node(), id(i));
    }
}

// ---------------------------------------------------------------------------
// Erros: entrada inválida devolve erro, nunca derruba o programa
// ---------------------------------------------------------------------------

#[test]
fn nan_weight_is_rejected() {
    let mut graph = directed(2, &[]);
    let edge = graph.add_edge(id(0), id(1), f64::NAN).unwrap();
    let error = floyd_warshall(&graph).unwrap_err();
    assert!(matches!(
        error,
        FloydWarshallError::InvalidWeight { edge: e, weight } if e == edge && weight.is_nan()
    ));
}

#[test]
fn infinite_weights_are_rejected() {
    for bad in [f64::INFINITY, f64::NEG_INFINITY] {
        let mut graph = directed(2, &[]);
        let edge = graph.add_edge(id(0), id(1), bad).unwrap();
        assert_eq!(
            floyd_warshall(&graph).unwrap_err(),
            FloydWarshallError::InvalidWeight { edge, weight: bad }
        );
    }
}

#[test]
fn invalid_weight_reports_first_bad_edge() {
    let graph = directed(3, &[(0, 1, 1.0), (1, 2, f64::NAN), (2, 0, f64::INFINITY)]);
    let error = floyd_warshall(&graph).unwrap_err();
    assert!(matches!(
        error,
        FloydWarshallError::InvalidWeight { edge, weight } if edge == EdgeId::new(1) && weight.is_nan()
    ));
}

#[test]
fn huge_weights_are_rejected() {
    let graph = directed(3, &[(0, 1, 1e308), (1, 2, 1e308)]);
    assert_eq!(
        floyd_warshall(&graph).unwrap_err(),
        FloydWarshallError::WeightsTooLarge
    );
}

#[test]
fn large_weights_within_the_limit_work() {
    let graph = directed(3, &[(0, 1, 1e307), (1, 2, 1e307)]);
    let paths = floyd_warshall(&graph).unwrap();
    assert_eq!(paths.distance(id(0), id(2)), Some(2e307));
}

#[test]
fn table_size_overflow_is_an_error() {
    assert_eq!(table_len(3), Ok(9));
    assert_eq!(
        table_len(usize::MAX),
        Err(FloydWarshallError::TooManyNodes { nodes: usize::MAX })
    );
    assert_eq!(
        filled_vec(usize::MAX / 2, 0.0_f64, 7),
        Err(FloydWarshallError::TooManyNodes { nodes: 7 })
    );
}

#[test]
fn negative_cycle_is_reported() {
    // 0 → 1 → 2 → 0 custa 1 + (−3) + 1 = −1: dar voltas só diminui. O ciclo
    // aparece na rodada 1: passando por 1, o 2 volta a si mesmo com custo −1.
    let graph = directed(3, &[(0, 1, 1.0), (1, 2, -3.0), (2, 0, 1.0)]);
    assert_eq!(
        floyd_warshall(&graph).unwrap_err(),
        FloydWarshallError::NegativeCycle { node: id(2) }
    );
}

#[test]
fn vertex_that_only_enters_the_cycle_is_not_reported() {
    // O ciclo 1 → 2 → 3 → 1 custa −3; o vértice 0 só entra nele. O ciclo
    // aparece na rodada 2: passando por 1 e 2, o 3 volta a si mesmo com custo −3.
    let graph = directed(4, &[(0, 1, 5.0), (1, 2, -2.0), (2, 3, -2.0), (3, 1, 1.0)]);
    assert_eq!(
        floyd_warshall(&graph).unwrap_err(),
        FloydWarshallError::NegativeCycle { node: id(3) }
    );
}

#[test]
fn undirected_negative_edge_is_a_negative_cycle() {
    // Sem direção, ir de 0 a 1 e voltar já custa −2: o ciclo aparece na
    // rodada 0, no vértice 1.
    let graph = undirected(2, &[(0, 1, -1.0)]);
    assert_eq!(
        floyd_warshall(&graph).unwrap_err(),
        FloydWarshallError::NegativeCycle { node: id(1) }
    );
}

#[test]
fn negative_cycle_with_huge_weights_stops_before_overflow() {
    // Pesos enormes e ciclo negativo. Sem parar, os números do meio da conta
    // chegariam a −∞ nas rodadas seguintes. O algoritmo para ao fim da
    // rodada 0, em que o ciclo aparece: 1 → 0 → 1 custa −8 × 10³⁰⁵.
    let mut edges = Vec::new();
    for u in 0..10 {
        for v in 0..10 {
            if u != v {
                edges.push((u, v, -4e305));
            }
        }
    }
    let graph = directed(11, &edges);
    assert_eq!(
        floyd_warshall(&graph).unwrap_err(),
        FloydWarshallError::NegativeCycle { node: id(1) }
    );
}

#[test]
fn vertex_linked_to_the_cycle_is_not_reported() {
    // O ciclo negativo é 1 → 2 → 1 (custa −10). O vértice 0 não está nele,
    // mas vai e volta por ele: 0 → 1 → 2 → 1 → 0 custa −8. O ciclo aparece
    // antes, na rodada 1, no vértice 2, e o algoritmo para ali: o erro aponta
    // um vértice do próprio ciclo.
    let graph = directed(3, &[(0, 1, 1.0), (1, 0, 1.0), (1, 2, -5.0), (2, 1, -5.0)]);
    let error = floyd_warshall(&graph).unwrap_err();
    assert_eq!(error, FloydWarshallError::NegativeCycle { node: id(2) });
    assert_eq!(
        error.to_string(),
        "há um ciclo de peso negativo: o vértice NodeId(2) sai e volta a si mesmo \
         com custo negativo; nesse caso a menor distância não existe"
    );
}

#[test]
fn zero_weight_cycle_is_allowed() {
    // 0 → 1 → 2 → 0 custa 1 + (−1) + 0 = 0: não é negativo.
    let graph = directed(3, &[(0, 1, 1.0), (1, 2, -1.0), (2, 0, 0.0)]);
    let paths = floyd_warshall(&graph).unwrap();
    assert_eq!(paths.distance(id(0), id(2)), Some(0.0));
    assert_eq!(paths.distance(id(1), id(0)), Some(-1.0));
    assert_eq!(paths.distance(id(2), id(1)), Some(1.0));
    assert_eq!(paths.path(id(2), id(1)), Some(ids(&[2, 0, 1])));
}

#[test]
fn negative_zero_weight_is_not_a_negative_cycle() {
    let graph = undirected(2, &[(0, 1, -0.0)]);
    let paths = floyd_warshall(&graph).unwrap();
    assert_eq!(paths.distance(id(0), id(1)), Some(0.0));
}

#[test]
fn error_messages_are_in_portuguese() {
    fn is_std_error<E: std::error::Error>() {}
    is_std_error::<FloydWarshallError>();

    let invalid = FloydWarshallError::InvalidWeight {
        edge: EdgeId::new(3),
        weight: f64::NAN,
    };
    assert_eq!(
        invalid.to_string(),
        "peso inválido na aresta EdgeId(3): NaN; o peso precisa ser um número finito"
    );
    assert_eq!(
        FloydWarshallError::WeightsTooLarge.to_string(),
        "a soma dos valores absolutos dos pesos passa de MAX_TOTAL_ABS_WEIGHT (f64::MAX / 4); \
         as somas do algoritmo poderiam estourar o f64"
    );
    assert_eq!(
        FloydWarshallError::TooManyNodes { nodes: 70_000 }.to_string(),
        "grafo grande demais: com 70000 vértices, a tabela n × n não cabe na memória"
    );
    assert_eq!(
        FloydWarshallError::NegativeCycle { node: id(1) }.to_string(),
        "há um ciclo de peso negativo: o vértice NodeId(1) sai e volta a si mesmo \
         com custo negativo; nesse caso a menor distância não existe"
    );
}

// ---------------------------------------------------------------------------
// Comparação com métodos independentes, em grafos pseudoaleatórios
// ---------------------------------------------------------------------------

/// Gerador pseudoaleatório SplitMix64. A semente é fixa, então o teste dá
/// sempre o mesmo resultado, em qualquer computador.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Inteiro em `0..n`.
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// Bellman–Ford a partir de `source`: a referência independente para as
/// distâncias. Devolve `None` se algum ciclo negativo puder ser alcançado.
fn bellman_ford(n: usize, arcs: &[(usize, usize, f64)], source: usize) -> Option<Vec<f64>> {
    let mut distance = vec![f64::INFINITY; n];
    distance[source] = 0.0;
    for _ in 1..n {
        for &(u, v, weight) in arcs {
            if distance[u] + weight < distance[v] {
                distance[v] = distance[u] + weight;
            }
        }
    }
    let still_improves = arcs
        .iter()
        .any(|&(u, v, weight)| distance[u] + weight < distance[v]);
    if still_improves { None } else { Some(distance) }
}

/// Para cada vértice, diz se ele está em algum ciclo simples de peso
/// negativo. Enumera todos os ciclos simples (viável com até 7 vértices):
/// cada ciclo é achado a partir do seu menor vértice.
fn on_negative_cycle(n: usize, arcs: &[(usize, usize, f64)]) -> Vec<bool> {
    struct Search<'a> {
        weight: Vec<Vec<Option<f64>>>,
        start: usize,
        path: Vec<usize>,
        visited: Vec<bool>,
        marked: &'a mut Vec<bool>,
    }

    fn explore(search: &mut Search<'_>, u: usize, total: f64) {
        for v in 0..search.weight.len() {
            let Some(weight) = search.weight[u][v] else {
                continue;
            };
            if v == search.start {
                if total + weight < 0.0 {
                    for &w in &search.path {
                        search.marked[w] = true;
                    }
                }
            } else if v > search.start && !search.visited[v] {
                search.visited[v] = true;
                search.path.push(v);
                explore(search, v, total + weight);
                search.path.pop();
                search.visited[v] = false;
            }
        }
    }

    let mut weight = vec![vec![None; n]; n];
    for &(u, v, w) in arcs {
        weight[u][v] = Some(w);
    }
    let mut marked = vec![false; n];
    for start in 0..n {
        let mut search = Search {
            weight: weight.clone(),
            start,
            path: vec![start],
            visited: vec![false; n],
            marked: &mut marked,
        };
        explore(&mut search, start, 0.0);
    }
    marked
}

/// Peso do arco `u → v` (o caminho só pode usar arcos que existem).
fn arc_weight(arcs: &[(usize, usize, f64)], u: usize, v: usize) -> f64 {
    arcs.iter()
        .find(|&&(from, to, _)| from == u && to == v)
        .map(|&(_, _, weight)| weight)
        .expect("o caminho usa um arco que existe no grafo")
}

#[test]
fn matches_independent_references_on_pseudorandom_graphs() {
    let mut rng = SplitMix64(20_261_213);
    let (mut with_cycle, mut without_cycle) = (0, 0);

    for _ in 0..500 {
        let n = rng.below(8) as usize;
        let is_directed = rng.below(2) == 0;
        let mut graph = if is_directed {
            Graph::new_directed()
        } else {
            Graph::new_undirected()
        };
        for _ in 0..n {
            graph.add_node(());
        }
        // Arestas sem direção viram dois arcos, um em cada sentido.
        let mut arcs = Vec::new();
        for u in 0..n {
            for v in 0..n {
                let new_pair = u != v && (is_directed || u < v);
                if new_pair && rng.below(5) < 2 {
                    let weight = if is_directed {
                        rng.below(13) as f64 - 3.0 // de −3 a 9
                    } else {
                        rng.below(11) as f64 - 1.0 // de −1 a 9
                    };
                    graph.add_edge(id(u), id(v), weight).unwrap();
                    arcs.push((u, v, weight));
                    if !is_directed {
                        arcs.push((v, u, weight));
                    }
                }
            }
        }

        let negative = on_negative_cycle(n, &arcs);
        match floyd_warshall(&graph) {
            Err(FloydWarshallError::NegativeCycle { node }) => {
                with_cycle += 1;
                // O algoritmo para na rodada em que o primeiro ciclo negativo
                // aparece, então o vértice informado está num ciclo negativo.
                let v = node.index();
                assert!(
                    negative[v],
                    "o vértice {v} não está em nenhum ciclo negativo"
                );
            }
            Err(other) => panic!("erro inesperado: {other}"),
            Ok(paths) => {
                without_cycle += 1;
                assert!(
                    negative.iter().all(|&on_cycle| !on_cycle),
                    "a referência achou ciclo negativo, mas o algoritmo não"
                );
                for s in 0..n {
                    let expected = bellman_ford(n, &arcs, s)
                        .expect("sem ciclo negativo, o Bellman–Ford termina");
                    assert_eq!(paths.distances_from(id(s)), Some(&expected[..]));
                    for (t, &best) in expected.iter().enumerate() {
                        let path = paths.path(id(s), id(t));
                        if best == f64::INFINITY {
                            assert_eq!(paths.distance(id(s), id(t)), None);
                            assert_eq!(path, None);
                            continue;
                        }
                        assert_eq!(paths.distance(id(s), id(t)), Some(best));
                        let path = path.expect("existe caminho de s até t");
                        assert_eq!(path.first(), Some(&id(s)));
                        assert_eq!(path.last(), Some(&id(t)));
                        let mut seen = vec![false; n];
                        for v in &path {
                            assert!(!seen[v.index()], "o caminho repete o vértice {v}");
                            seen[v.index()] = true;
                        }
                        let total: f64 = path
                            .windows(2)
                            .map(|pair| arc_weight(&arcs, pair[0].index(), pair[1].index()))
                            .sum();
                        assert_eq!(total, best, "peso do caminho de {s} até {t}");
                    }
                }
            }
        }
    }

    assert!(
        with_cycle >= 50 && without_cycle >= 50,
        "poucos grafos de um dos tipos: {with_cycle} com ciclo negativo, {without_cycle} sem"
    );
}

#[test]
fn matches_bellman_ford_on_a_larger_graph() {
    // 150 vértices e cerca de 2.250 arcos, com pesos negativos, mas sem ciclo
    // negativo: cada arco u → v custa c + p(u) − p(v), com c ≥ 0. Num ciclo,
    // os p se cancelam e sobra a soma dos c, que nunca é negativa. Os pesos
    // variam muito (c vai de 0 a 999), e a semente foi escolhida para que
    // todo vértice fique no meio de algum menor caminho: assim, pular
    // qualquer rodada k muda alguma distância e o teste falha.
    let n = 150;
    let mut rng = SplitMix64(2_042);
    let potential: Vec<f64> = (0..n).map(|_| rng.below(2_001) as f64).collect();
    let mut graph = Graph::new_directed();
    for _ in 0..n {
        graph.add_node(());
    }
    let mut arcs = Vec::new();
    let mut weight_of = vec![vec![None; n]; n];
    for u in 0..n {
        for v in 0..n {
            if u != v && rng.below(10) == 0 {
                let weight = rng.below(1_000) as f64 + potential[u] - potential[v];
                graph.add_edge(id(u), id(v), weight).unwrap();
                arcs.push((u, v, weight));
                weight_of[u][v] = Some(weight);
            }
        }
    }
    let negative_arcs = arcs.iter().filter(|&&(_, _, w)| w < 0.0).count();
    assert!(arcs.len() > 2_000 && negative_arcs > 500);

    let paths = floyd_warshall(&graph).unwrap();
    for s in 0..n {
        let expected = bellman_ford(n, &arcs, s).expect("não há ciclo negativo");
        assert_eq!(paths.distances_from(id(s)), Some(&expected[..]));
        for (t, &best) in expected.iter().enumerate() {
            let path = paths.path(id(s), id(t)).expect("o grafo é bem ligado");
            assert_eq!(path.first(), Some(&id(s)));
            assert_eq!(path.last(), Some(&id(t)));
            let total: f64 = path
                .windows(2)
                .map(|pair| weight_of[pair[0].index()][pair[1].index()].expect("arco existe"))
                .sum();
            assert_eq!(total, best, "peso do caminho de {s} até {t}");
        }
    }
}
