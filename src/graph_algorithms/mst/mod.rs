//! Arvore geradora minima (MST) com os algoritmos de Prim e de Kruskal.
//!
//! Ambos operam sobre grafos **nao direcionados** e aceitam qualquer peso
//! finito (inclusive negativo). Quando o grafo e desconexo, o resultado e uma
//! floresta geradora minima, com uma arvore por componente conexa.
//!
//! Os empates entre arestas de mesmo peso sao resolvidos pelo menor `EdgeId`,
//! o que torna o resultado deterministico.

use crate::graph_algorithms::error::SearchError;
use crate::graph_core::{EdgeId, Graph};

mod kruskal;
mod prim;

#[cfg(test)]
mod tests;

pub use kruskal::{kruskal, kruskal_with};
pub use prim::{prim, prim_with};

/// Arvore (ou floresta) geradora minima de um grafo nao direcionado.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanningForest {
    /// Arestas escolhidas, na ordem em que o algoritmo as selecionou.
    pub edges: Vec<EdgeId>,
    /// Soma dos pesos das arestas escolhidas.
    pub total_cost: f64,
    /// Quantidade de componentes conexas do grafo (e de arvores da floresta).
    pub components: usize,
}

impl SpanningForest {
    /// Retorna a quantidade de arestas escolhidas.
    #[inline]
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Retorna `true` se o grafo e conexo e o resultado e uma unica arvore.
    #[inline]
    #[must_use]
    pub fn is_spanning_tree(&self) -> bool {
        self.components == 1
    }
}

/// Valida o grafo e retorna o peso de cada aresta indexado por `EdgeId::index()`.
pub(super) fn collect_weights<N, E, F>(
    graph: &Graph<N, E>,
    weight_fn: F,
) -> Result<Vec<f64>, SearchError>
where
    F: Fn(&E) -> f64,
{
    if graph.is_directed() {
        return Err(SearchError::InvalidParameter(
            "arvore geradora minima exige grafo nao direcionado",
        ));
    }

    let mut weights = vec![0.0; graph.edge_count()];
    for edge in graph.edges() {
        let weight = weight_fn(edge.weight());
        if !weight.is_finite() {
            return Err(SearchError::InvalidWeight {
                edge: edge.id(),
                weight,
            });
        }
        weights[edge.id().index()] = weight;
    }
    Ok(weights)
}
