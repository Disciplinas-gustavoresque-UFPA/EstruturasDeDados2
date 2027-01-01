//! Implementação do algoritmo de Edmonds-Karp (fluxo máximo) em Rust.

use std::collections::VecDeque;

#[derive(Debug, Clone)]
struct Edge {
    to: usize,
    rev: usize,
    capacity: i64,
}

/// Grafo direcionado capacitado para cálculo de fluxo máximo via Edmonds-Karp.
#[derive(Debug, Clone)]
pub struct MaxFlowGraph {
    adj: Vec<Vec<Edge>>,
}

impl MaxFlowGraph {
    /// Cria um grafo com `num_vertices` vértices (`0..num_vertices`).
    pub fn new(num_vertices: usize) -> Self {
        Self {
            adj: vec![Vec::new(); num_vertices],
        }
    }

    /// Adiciona uma aresta direcionada `u -> v` com capacidade `capacity`.
    pub fn add_edge(&mut self, u: usize, v: usize, capacity: i64) {
        assert!(capacity >= 0, "capacidade não pode ser negativa");
        let rev_u = self.adj[v].len();
        let rev_v = self.adj[u].len();

        self.adj[u].push(Edge {
            to: v,
            rev: rev_u,
            capacity,
        });
        self.adj[v].push(Edge {
            to: u,
            rev: rev_v,
            capacity: 0,
        });
    }

    /// Calcula o fluxo máximo de `source` até `sink` usando BFS na rede residual.
    pub fn edmonds_karp(&mut self, source: usize, sink: usize) -> i64 {
        let n = self.adj.len();
        if source == sink || source >= n || sink >= n {
            return 0;
        }

        let mut max_flow = 0i64;

        loop {
            let mut parent: Vec<Option<(usize, usize)>> = vec![None; n];
            let mut queue = VecDeque::new();
            queue.push_back(source);

            while let Some(u) = queue.pop_front() {
                if u == sink {
                    break;
                }
                for (edge_idx, edge) in self.adj[u].iter().enumerate() {
                    if edge.capacity > 0 && parent[edge.to].is_none() && edge.to != source {
                        parent[edge.to] = Some((u, edge_idx));
                        queue.push_back(edge.to);
                    }
                }
            }

            if parent[sink].is_none() {
                break;
            }

            let mut bottleneck = i64::MAX;
            let mut curr = sink;
            while let Some((u, edge_idx)) = parent[curr] {
                bottleneck = bottleneck.min(self.adj[u][edge_idx].capacity);
                curr = u;
            }

            curr = sink;
            while let Some((u, edge_idx)) = parent[curr] {
                self.adj[u][edge_idx].capacity -= bottleneck;
                let rev = self.adj[u][edge_idx].rev;
                self.adj[curr][rev].capacity += bottleneck;
                curr = u;
            }

            max_flow += bottleneck;
        }

        max_flow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edmonds_karp_basic() {
        let mut g = MaxFlowGraph::new(6);
        g.add_edge(0, 1, 16);
        g.add_edge(0, 2, 13);
        g.add_edge(1, 2, 10);
        g.add_edge(1, 3, 12);
        g.add_edge(2, 1, 4);
        g.add_edge(2, 4, 14);
        g.add_edge(3, 2, 9);
        g.add_edge(3, 5, 20);
        g.add_edge(4, 3, 7);
        g.add_edge(4, 5, 4);

        assert_eq!(g.edmonds_karp(0, 5), 23);
    }

    #[test]
    fn test_edmonds_karp_disconnected() {
        let mut g = MaxFlowGraph::new(3);
        g.add_edge(0, 1, 5);
        assert_eq!(g.edmonds_karp(0, 2), 0);
    }
}
