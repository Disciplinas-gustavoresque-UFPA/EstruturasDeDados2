//! O algoritmo de Floyd–Warshall.

use super::error::FloydWarshallError;
use super::shortest_paths::ShortestPaths;
use crate::graph_core::{Graph, NodeId};

pub const MAX_TOTAL_ABS_WEIGHT: f64 = f64::MAX / 4.0;

pub fn floyd_warshall<N>(graph: &Graph<N, f64>) -> Result<ShortestPaths, FloydWarshallError> {
    // 1. Pesos: todos finitos e com soma segura (antes de reservar memória).
    let mut total_abs_weight = 0.0;
    for edge in graph.edges() {
        let weight = *edge.weight();
        if !weight.is_finite() {
            return Err(FloydWarshallError::InvalidWeight {
                edge: edge.id(),
                weight,
            });
        }
        total_abs_weight += weight.abs();
    }
    if total_abs_weight > MAX_TOTAL_ABS_WEIGHT {
        return Err(FloydWarshallError::WeightsTooLarge);
    }

    // 2. Tabela inicial: diagonal 0, aresta = peso, resto ∞.
    let n = graph.node_count();
    let cells = table_len(n)?;
    let mut distances = filled_vec(cells, f64::INFINITY, n)?;
    let mut predecessors = filled_vec(cells, None, n)?;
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

    // 3. Rodada k: para cada par (i, j), vale a pena passar por k?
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

    // 4. Ciclo negativo: algum vértice chega a si mesmo com custo negativo.
    if let Some(v) = (0..n).find(|&v| distances[v * n + v] < 0.0) {
        return Err(FloydWarshallError::NegativeCycle {
            node: NodeId::new(v),
        });
    }

    Ok(ShortestPaths {
        node_count: n,
        distances,
        predecessors,
    })
}

pub(super) fn table_len(nodes: usize) -> Result<usize, FloydWarshallError> {
    nodes
        .checked_mul(nodes)
        .ok_or(FloydWarshallError::TooManyNodes { nodes })
}

pub(super) fn filled_vec<T: Clone>(
    len: usize,
    value: T,
    nodes: usize,
) -> Result<Vec<T>, FloydWarshallError> {
    let mut cells = Vec::new();
    cells
        .try_reserve_exact(len)
        .map_err(|_| FloydWarshallError::TooManyNodes { nodes })?;
    cells.resize(len, value);
    Ok(cells)
}
