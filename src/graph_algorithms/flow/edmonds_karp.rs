//! Algoritmo de Edmonds-Karp para fluxo maximo.

use std::collections::VecDeque;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::flow::MaxFlow;
use crate::graph_algorithms::flow::network::ResidualNetwork;
use crate::graph_core::{Graph, NodeId};

/// Calcula o fluxo maximo de `source` a `sink` em um grafo direcionado com capacidades `u64`.
pub fn edmonds_karp<N>(
    graph: &Graph<N, u64>,
    source: NodeId,
    sink: NodeId,
) -> Result<MaxFlow, SearchError> {
    edmonds_karp_with(graph, source, sink, |c| *c)
}

/// Calcula o fluxo maximo com Edmonds-Karp extraindo a capacidade de cada aresta com `capacity_fn`.
///
/// A cada iteracao, uma busca em largura encontra o caminho de aumento com menos arestas
/// na rede residual. Complexidade: `O(V * E^2)`.
pub fn edmonds_karp_with<N, E, F>(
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
    let mut parent_arc = vec![usize::MAX; n];
    let mut queue = VecDeque::new();

    loop {
        parent_arc.fill(usize::MAX);
        queue.clear();
        queue.push_back(s);

        // A origem nunca recebe arco pai; `visited` e derivado de `parent_arc` e de `s`.
        'bfs: while let Some(u) = queue.pop_front() {
            for &arc in &net.adj[u] {
                let v = net.to[arc];
                if net.cap[arc] > 0 && v != s && parent_arc[v] == usize::MAX {
                    parent_arc[v] = arc;
                    if v == t {
                        break 'bfs;
                    }
                    queue.push_back(v);
                }
            }
        }

        if parent_arc[t] == usize::MAX {
            break;
        }

        let mut bottleneck = u64::MAX;
        let mut v = t;
        while v != s {
            let arc = parent_arc[v];
            bottleneck = bottleneck.min(net.cap[arc]);
            v = net.from(arc);
        }

        let mut v = t;
        while v != s {
            let arc = parent_arc[v];
            net.push(arc, bottleneck);
            v = net.from(arc);
        }
        total += bottleneck;
    }

    Ok(net.finish(total))
}
