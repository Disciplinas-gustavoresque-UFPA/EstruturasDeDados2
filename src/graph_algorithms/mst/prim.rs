//! Algoritmo de Prim para arvore geradora minima.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::mst::{SpanningForest, collect_weights};
use crate::graph_core::{EdgeId, Graph, NodeId};

/// Calcula a MST (ou floresta geradora minima) com Prim em um grafo com pesos `f64`.
pub fn prim<N>(graph: &Graph<N, f64>) -> Result<SpanningForest, SearchError> {
    prim_with(graph, |w| *w)
}

/// Calcula a MST com Prim extraindo o custo de cada aresta com `weight_fn`.
///
/// Em grafos desconexos o algoritmo reinicia a partir do menor vertice ainda
/// nao visitado, produzindo uma floresta. Complexidade: `O(E log V)`.
pub fn prim_with<N, E, F>(graph: &Graph<N, E>, weight_fn: F) -> Result<SpanningForest, SearchError>
where
    F: Fn(&E) -> f64,
{
    let weights = collect_weights(graph, weight_fn)?;
    let node_count = graph.node_count();

    let mut in_tree = vec![false; node_count];
    let mut heap = BinaryHeap::new();
    let mut edges = Vec::new();
    let mut total_cost = 0.0;
    let mut components = 0;

    for root in graph.nodes() {
        if in_tree[root.index()] {
            continue;
        }
        components += 1;
        in_tree[root.index()] = true;
        push_frontier(graph, root, &in_tree, &weights, &mut heap);

        while let Some(entry) = heap.pop() {
            if in_tree[entry.node.index()] {
                continue;
            }
            in_tree[entry.node.index()] = true;
            total_cost += entry.cost;
            edges.push(entry.edge);
            push_frontier(graph, entry.node, &in_tree, &weights, &mut heap);
        }
    }

    Ok(SpanningForest {
        edges,
        total_cost,
        components,
    })
}

/// Insere na fila as arestas de `node` que levam a vertices fora da arvore.
fn push_frontier<N, E>(
    graph: &Graph<N, E>,
    node: NodeId,
    in_tree: &[bool],
    weights: &[f64],
    heap: &mut BinaryHeap<HeapEntry>,
) {
    for edge in graph.edges_from(node) {
        if !in_tree[edge.target().index()] {
            heap.push(HeapEntry {
                cost: weights[edge.id().index()],
                edge: edge.id(),
                node: edge.target(),
            });
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct HeapEntry {
    cost: f64,
    edge: EdgeId,
    node: NodeId,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Inverte a comparacao para usar BinaryHeap como min-heap
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.edge.cmp(&self.edge))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
