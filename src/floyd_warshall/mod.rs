//! # Floyd–Warshall: menores distâncias entre todos os pares
//!
//! Recebe um grafo do [`graph_core`](crate::graph_core), direcionado ou não,
//! com pesos `f64` (que podem ser negativos), e calcula de uma vez a menor
//! distância de cada vértice até cada outro, junto com o caminho que a
//! realiza.
//!
//! A ideia, do capítulo 25 do Cormen et al.: com os vértices numerados de 0 a
//! n − 1, o algoritmo faz n rodadas. Na rodada k, ele pergunta, para cada par
//! (i, j): "passar pelo vértice k encurta o caminho de i até j?". Depois da
//! rodada k, a tabela guarda os menores caminhos que só fazem paradas nos
//! vértices de 0 a k.
//!
//! # Exemplo
//!
//! ```
//! use estruturas_de_dados_2::floyd_warshall::floyd_warshall;
//! use estruturas_de_dados_2::graph_core::Graph;
//!
//! let mut graph = Graph::new_directed();
//! let a = graph.add_node("A");
//! let b = graph.add_node("B");
//! let c = graph.add_node("C");
//! graph.add_edge(a, b, 4.0).unwrap();
//! graph.add_edge(a, c, 1.0).unwrap();
//! graph.add_edge(c, b, 2.0).unwrap();
//!
//! let paths = floyd_warshall(&graph).unwrap();
//! assert_eq!(paths.distance(a, b), Some(3.0)); // A → C → B (1 + 2) vence A → B (4)
//! assert_eq!(paths.path(a, b), Some(vec![a, c, b]));
//! assert_eq!(paths.distance(b, a), None); // não há caminho de B até A
//! ```
//!
//! | Arquivo | O que tem |
//! |---|---|
//! | `algorithm.rs` | a função [`floyd_warshall`] e o limite [`MAX_TOTAL_ABS_WEIGHT`] |
//! | `shortest_paths.rs` | o resultado, [`ShortestPaths`]: distâncias e caminhos |
//! | `error.rs` | os erros, [`FloydWarshallError`] |
//!
//! # Complexidade
//!
//! Com n vértices: tempo Θ(n³) no pior caso (por exemplo, um grafo completo)
//! e Θ(n²) no melhor (grafo sem arestas); memória Θ(n²), para as duas tabelas
//! n × n.
//!
//! O guia completo, com um exemplo feito à mão e a lista das situações
//! especiais, está em `docs/grafos/floyd_warshall.md`.

mod algorithm;
mod error;
mod shortest_paths;

#[cfg(test)]
mod tests;

pub use algorithm::{MAX_TOTAL_ABS_WEIGHT, floyd_warshall};
pub use error::FloydWarshallError;
pub use shortest_paths::ShortestPaths;
