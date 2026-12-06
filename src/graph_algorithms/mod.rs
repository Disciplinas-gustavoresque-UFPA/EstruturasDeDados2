//! Biblioteca de algoritmos de busca sobre `graph_core`.
//!
//! Fornece tipos comuns de resultado e erro (`SearchPath`, `SearchError`)
//! e implementacoes de algoritmos de caminhos em grafos.

pub mod dijkstra;
pub mod error;
pub mod result;

pub use dijkstra::{
    DijkstraResult, dijkstra_all, dijkstra_all_with, dijkstra_path, dijkstra_path_with,
};
pub use error::SearchError;
pub use result::SearchPath;
