//! Biblioteca de algoritmos de busca sobre `graph_core`.
//!
//! Fornece tipos comuns de resultado e erro (`SearchPath`, `SearchError`)
//! e implementacoes dos algoritmos A*, Dijkstra e Ant Colony Optimization (ACO).

pub mod aco;
pub mod astar;
pub mod dijkstra;
pub mod error;
pub mod result;

#[cfg(test)]
mod tests;

pub use aco::{AcoConfig, AcoResult, aco_path, aco_path_with, aco_search, aco_search_with};
pub use astar::{AStarResult, astar_path, astar_path_with, astar_search, astar_search_with};
pub use dijkstra::{
    DijkstraResult, dijkstra_all, dijkstra_all_with, dijkstra_path, dijkstra_path_with,
};
pub use error::SearchError;
pub use result::SearchPath;
