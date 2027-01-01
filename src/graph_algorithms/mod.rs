//! Biblioteca de algoritmos de busca sobre `graph_core`.
//!
//! Fornece tipos comuns de resultado e erro (`SearchPath`, `SearchError`)
//! e implementacoes dos algoritmos de A*, Bellman-Ford, BFS (Busca em Largura), Dijkstra e
//! Ant Colony Optimization (ACO), alem de arvore geradora minima (Prim e Kruskal) e fluxo maximo (Edmonds-Karp e Dinic).

pub mod aco;
pub mod astar;
pub mod bellman_ford;
pub mod bfs;
pub mod dijkstra;
pub mod error;
pub mod flow;
pub mod mst;
pub mod result;

#[cfg(test)]
mod tests;

pub use aco::{
    ACO_INFO, AcoConfig, AcoResult, aco_path, aco_path_with, aco_search, aco_search_traced,
    aco_search_with, aco_search_with_traced,
};
pub use astar::{
    ASTAR_INFO, AStarResult, astar_path, astar_path_with, astar_search, astar_search_traced,
    astar_search_with, astar_search_with_traced,
};
pub use bellman_ford::{
    BELLMAN_FORD_INFO, BellmanFordResult, bellman_ford_all, bellman_ford_all_traced,
    bellman_ford_all_with, bellman_ford_all_with_traced, bellman_ford_path,
    bellman_ford_path_traced, bellman_ford_path_with, bellman_ford_path_with_traced,
};
pub use bfs::{BFS_INFO, BfsResult, bfs_all, bfs_all_traced, bfs_path, bfs_path_traced};
pub use dijkstra::{
    DIJKSTRA_INFO, DijkstraResult, dijkstra_all, dijkstra_all_traced, dijkstra_all_with,
    dijkstra_all_with_traced, dijkstra_path, dijkstra_path_traced, dijkstra_path_with,
    dijkstra_path_with_traced,
};
pub use error::SearchError;
pub use flow::{MaxFlow, dinic, dinic_with, edmonds_karp, edmonds_karp_with};
pub use mst::{SpanningForest, kruskal, kruskal_with, prim, prim_with};
pub use result::SearchPath;
pub mod tarjan;
pub use tarjan::tarjan_scc;
