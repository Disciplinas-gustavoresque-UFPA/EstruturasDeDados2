//! Algoritmo de Kruskal para arvore geradora minima.

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::mst::{SpanningForest, collect_weights};
use crate::graph_core::{EdgeId, Graph};

/// Calcula a MST (ou floresta geradora minima) com Kruskal em um grafo com pesos `f64`.
pub fn kruskal<N>(graph: &Graph<N, f64>) -> Result<SpanningForest, SearchError> {
    kruskal_with(graph, |w| *w)
}

/// Calcula a MST com Kruskal extraindo o custo de cada aresta com `weight_fn`.
///
/// Complexidade: `O(E log E)`.
pub fn kruskal_with<N, E, F>(
    graph: &Graph<N, E>,
    weight_fn: F,
) -> Result<SpanningForest, SearchError>
where
    F: Fn(&E) -> f64,
{
    let weights = collect_weights(graph, weight_fn)?;
    let node_count = graph.node_count();

    let mut order: Vec<EdgeId> = graph.edges().map(|edge| edge.id()).collect();
    order.sort_by(|a, b| {
        weights[a.index()]
            .total_cmp(&weights[b.index()])
            .then_with(|| a.cmp(b))
    });

    let mut sets = DisjointSets::new(node_count);
    let mut edges = Vec::new();
    let mut total_cost = 0.0;

    for id in order {
        if node_count > 0 && edges.len() == node_count - 1 {
            break;
        }
        let Some((u, v)) = graph.edge_endpoints(id) else {
            continue;
        };
        if sets.union(u.index(), v.index()) {
            total_cost += weights[id.index()];
            edges.push(id);
        }
    }

    let components = node_count - edges.len();
    Ok(SpanningForest {
        edges,
        total_cost,
        components,
    })
}

/// Union-Find (conjuntos disjuntos) com compressao de caminho e uniao por tamanho.
pub(super) struct DisjointSets {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSets {
    pub(super) fn new(len: usize) -> Self {
        Self {
            parent: (0..len).collect(),
            size: vec![1; len],
        }
    }

    pub(super) fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        while self.parent[x] != root {
            let next = self.parent[x];
            self.parent[x] = root;
            x = next;
        }
        root
    }

    /// Une os conjuntos de `a` e `b`. Retorna `false` se ja estavam no mesmo conjunto.
    pub(super) fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }
}
