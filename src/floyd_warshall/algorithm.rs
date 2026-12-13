//! O algoritmo de Floyd–Warshall.

use super::error::FloydWarshallError;
use super::shortest_paths::ShortestPaths;
use crate::graph_core::Graph;

pub fn floyd_warshall<N>(graph: &Graph<N, f64>) -> Result<ShortestPaths, FloydWarshallError> {
    let n = graph.node_count();
    let mut distances = vec![f64::INFINITY; n * n];
    let mut predecessors = vec![None; n * n];

    for v in 0..n {
        distances[v * n + v] = 0.0;
    }
    for edge in graph.edges() {
        let (u, v) = (edge.source().index(), edge.target().index());
        let weight = *edge.weight();
        distances[u * n + v] = weight;
        predecessors[u * n + v] = Some(edge.source());
        if !graph.is_directed() {
            distances[v * n + u] = weight;
            predecessors[v * n + u] = Some(edge.target());
        }
    }

    // Rodada k: para cada par (i, j), vale a pena passar por k?
    for k in 0..n {
        for i in 0..n {
            let through_k = distances[i * n + k];
            if through_k == f64::INFINITY {
                continue; // i não chega a k: passar por k não ajuda ninguém
            }
            for j in 0..n {
                let candidate = through_k + distances[k * n + j];
                if candidate < distances[i * n + j] {
                    distances[i * n + j] = candidate;
                    predecessors[i * n + j] = predecessors[k * n + j];
                }
            }
        }
    }

    Ok(ShortestPaths {
        node_count: n,
        distances,
        predecessors,
    })
}
