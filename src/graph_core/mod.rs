//! Engine de grafos simples (direcionados e nao direcionados) baseada em lista
//! de adjacencia sobre vetores contiguos (*Arena Allocation*).
//!
//! Projetada como base para algoritmos de busca como **Dijkstra** e
//! **Ant Colony Optimization (ACO)**:
//!
//! # Exemplo Rapido
//!
//! ```
//! use estruturas_de_dados2::graph_core::Graph;
//!
//! let mut g = Graph::new_directed();
//! let a = g.add_node("Belem");
//! let b = g.add_node("Castanhal");
//! let e = g.add_edge(a, b, 75.0).unwrap();
//!
//! assert_eq!(g.node_count(), 2);
//! assert_eq!(g.edge_count(), 1);
//! assert_eq!(g.edge_weight(e), Some(&75.0));
//! ```

pub mod error;
pub mod graph;
pub mod heavy_light;
pub mod types;

#[cfg(test)]
mod tests;

pub use error::GraphError;
pub use graph::{Direction, Graph};
pub use types::{EdgeId, EdgeRef, NodeId};
