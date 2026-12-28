//! Algoritmo de Dinic para fluxo maximo.

use std::collections::VecDeque;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::flow::MaxFlow;
use crate::graph_algorithms::flow::network::ResidualNetwork;
use crate::graph_core::{Graph, NodeId};

const UNREACHED: u32 = u32::MAX;

/// Calcula o fluxo maximo de `source` a `sink` em um grafo direcionado com capacidades `u64`.
pub fn dinic<N>(
    graph: &Graph<N, u64>,
    source: NodeId,
    sink: NodeId,
) -> Result<MaxFlow, SearchError> {
    dinic_with(graph, source, sink, |c| *c)
}

/// Calcula o fluxo maximo com Dinic extraindo a capacidade de cada aresta com `capacity_fn`.
///
/// Cada fase constroi o grafo de niveis com uma busca em largura e envia um fluxo bloqueante
/// por uma busca em profundidade iterativa (sem recursao, entao nao estoura a pilha em
/// grafos profundos). Complexidade: `O(V^2 * E)`.
pub fn dinic_with<N, E, F>(
    graph: &Graph<N, E>,
    source: NodeId,
    sink: NodeId,
    capacity_fn: F,
) -> Result<MaxFlow, SearchError>
where
    F: Fn(&E) -> u64,
{
    let mut net = ResidualNetwork::build(graph, source, sink, capacity_fn)?;
    let (s, t) = (net.source(), net.sink());
    let n = net.node_count();

    let mut total = 0u64;
    let mut level = vec![UNREACHED; n];
    let mut next_arc = vec![0usize; n];
    let mut path: Vec<usize> = Vec::new();
    let mut queue = VecDeque::new();

    loop {
        // Fase: niveis por BFS na rede residual.
        level.fill(UNREACHED);
        level[s] = 0;
        queue.clear();
        queue.push_back(s);
        while let Some(u) = queue.pop_front() {
            for &arc in &net.adj[u] {
                let v = net.to[arc];
                if net.cap[arc] > 0 && level[v] == UNREACHED {
                    level[v] = level[u] + 1;
                    queue.push_back(v);
                }
            }
        }
        if level[t] == UNREACHED {
            break;
        }

        // Fluxo bloqueante: DFS iterativa usando apenas arcos que sobem um nivel.
        next_arc.fill(0);
        path.clear();
        let mut u = s;
        loop {
            if u == t {
                let bottleneck = path.iter().map(|&arc| net.cap[arc]).min().unwrap_or(0);
                for &arc in &path {
                    net.push(arc, bottleneck);
                }
                total += bottleneck;
                path.clear();
                u = s;
                continue;
            }

            let mut advanced = false;
            while next_arc[u] < net.adj[u].len() {
                let arc = net.adj[u][next_arc[u]];
                let v = net.to[arc];
                if net.cap[arc] > 0 && level[v] == level[u] + 1 {
                    path.push(arc);
                    u = v;
                    advanced = true;
                    break;
                }
                next_arc[u] += 1;
            }
            if advanced {
                continue;
            }

            // Beco sem saida: recua um arco e descarta-o.
            match path.pop() {
                Some(arc) => {
                    u = net.from(arc);
                    next_arc[u] += 1;
                }
                None => break,
            }
        }
    }

    Ok(net.finish(total))
}
