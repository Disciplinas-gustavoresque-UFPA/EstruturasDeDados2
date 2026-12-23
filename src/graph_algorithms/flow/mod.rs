//! Fluxo maximo e corte minimo em redes de fluxo (grafos direcionados com capacidades).
//!
//! Dois algoritmos sobre o mesmo resultado ([`MaxFlow`]):
//!
//! - [`edmonds_karp`]: Ford-Fulkerson com caminhos de aumento mais curtos (BFS), `O(V * E^2)`.
//! - [`dinic`]: grafo de niveis e fluxo bloqueante, `O(V^2 * E)`.
//!
//! As capacidades sao inteiras (`u64`), o que evita erros de arredondamento e garante
//! que os algoritmos terminam com o valor exato do fluxo. O grafo deve ser direcionado.
//! Pelo teorema do fluxo maximo e corte minimo, o valor do fluxo e igual a capacidade do
//! corte minimo, que tambem e devolvido.

use crate::graph_algorithms::error::SearchError;
use crate::graph_core::{EdgeId, NodeId};

mod dinic;
mod edmonds_karp;
mod network;

#[cfg(test)]
mod tests;

pub use dinic::{dinic, dinic_with};
pub use edmonds_karp::{edmonds_karp, edmonds_karp_with};

/// Resultado de um calculo de fluxo maximo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxFlow {
    value: u64,
    edge_flows: Vec<u64>,
    source_side: Vec<bool>,
    cut_edges: Vec<EdgeId>,
}

impl MaxFlow {
    pub(super) fn new(
        value: u64,
        edge_flows: Vec<u64>,
        source_side: Vec<bool>,
        cut_edges: Vec<EdgeId>,
    ) -> Self {
        Self {
            value,
            edge_flows,
            source_side,
            cut_edges,
        }
    }

    /// Valor do fluxo maximo da origem ao destino.
    #[inline]
    #[must_use]
    pub fn value(&self) -> u64 {
        self.value
    }

    /// Fluxo enviado pela aresta `edge`, ou `None` se ela nao existir.
    #[must_use]
    pub fn edge_flow(&self, edge: EdgeId) -> Option<u64> {
        self.edge_flows.get(edge.index()).copied()
    }

    /// Fluxo de todas as arestas, indexado por `EdgeId::index()`.
    #[inline]
    #[must_use]
    pub fn edge_flows(&self) -> &[u64] {
        &self.edge_flows
    }

    /// Retorna `true` se `node` esta do lado da origem no corte minimo.
    #[must_use]
    pub fn is_on_source_side(&self, node: NodeId) -> bool {
        self.source_side.get(node.index()).copied().unwrap_or(false)
    }

    /// Vertices do lado da origem no corte minimo, em ordem crescente.
    #[must_use]
    pub fn min_cut_source_side(&self) -> Vec<NodeId> {
        self.source_side
            .iter()
            .enumerate()
            .filter(|&(_, &inside)| inside)
            .map(|(idx, _)| NodeId::new(idx))
            .collect()
    }

    /// Arestas que cruzam o corte minimo (do lado da origem para o outro lado).
    ///
    /// A soma das capacidades dessas arestas e igual a [`MaxFlow::value`].
    #[inline]
    #[must_use]
    pub fn min_cut_edges(&self) -> &[EdgeId] {
        &self.cut_edges
    }
}

pub(super) fn invalid(msg: &'static str) -> SearchError {
    SearchError::InvalidParameter(msg)
}
