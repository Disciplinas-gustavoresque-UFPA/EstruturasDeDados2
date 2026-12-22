//! Biblioteca de algoritmos de busca sobre `graph_core`.
//!
//! Fornece tipos comuns de resultado e erro (`SearchPath`, `SearchError`)
//! e implementacoes dos algoritmos de BFS (Busca em Largura), Dijkstra e
//! Ant Colony Optimization (ACO), alem de arvore geradora minima (Prim e Kruskal) e fluxo maximo (Edmonds-Karp e Dinic).

pub mod aco;
pub mod bfs;
pub mod condensation;
pub mod dijkstra;
pub mod error;
pub mod flow;
pub mod mst;
pub mod result;

#[cfg(test)]
mod tests;

pub use aco::{AcoConfig, AcoResult, aco_path, aco_path_with, aco_search, aco_search_with};
pub use bfs::{BfsResult, bfs_all, bfs_path};
pub use condensation::{
    CondensationDag, CondensationError, condense_scc, tarjan_scc_adj, topological_order,
};
pub use dijkstra::{
    DijkstraResult, dijkstra_all, dijkstra_all_with, dijkstra_path, dijkstra_path_with,
};
pub use error::SearchError;
pub use flow::{MaxFlow, dinic, dinic_with, edmonds_karp, edmonds_karp_with};
pub use mst::{SpanningForest, kruskal, kruskal_with, prim, prim_with};
pub use result::SearchPath;
