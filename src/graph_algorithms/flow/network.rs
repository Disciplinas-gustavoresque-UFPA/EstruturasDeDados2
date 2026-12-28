use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::flow::{MaxFlow, invalid};
use crate::graph_core::{EdgeId, Graph, NodeId};

/// Rede residual: a aresta `k` do grafo vira os arcos `2k` (direto) e `2k + 1` (reverso).
pub(super) struct ResidualNetwork {
    /// Destino de cada arco.
    pub(super) to: Vec<usize>,
    /// Capacidade residual de cada arco.
    pub(super) cap: Vec<u64>,
    /// Arcos que saem de cada vertice.
    pub(super) adj: Vec<Vec<usize>>,
    endpoints: Vec<(usize, usize)>,
    source: usize,
    sink: usize,
}

impl ResidualNetwork {
    pub(super) fn build<N, E, F>(
        graph: &Graph<N, E>,
        source: NodeId,
        sink: NodeId,
        capacity_fn: F,
    ) -> Result<Self, SearchError>
    where
        F: Fn(&E) -> u64,
    {
        if !graph.is_directed() {
            return Err(invalid("fluxo maximo exige grafo direcionado"));
        }
        if !graph.contains_node(source) {
            return Err(SearchError::NodeNotFound(source));
        }
        if !graph.contains_node(sink) {
            return Err(SearchError::NodeNotFound(sink));
        }
        if source == sink {
            return Err(invalid("origem e destino devem ser vertices diferentes"));
        }

        let edge_count = graph.edge_count();
        let mut to = Vec::with_capacity(2 * edge_count);
        let mut cap = Vec::with_capacity(2 * edge_count);
        let mut adj = vec![Vec::new(); graph.node_count()];
        let mut endpoints = Vec::with_capacity(edge_count);
        let mut source_capacity = 0u64;

        for edge in graph.edges() {
            let (u, v) = (edge.source().index(), edge.target().index());
            let capacity = capacity_fn(edge.weight());
            if u == source.index() {
                source_capacity = source_capacity
                    .checked_add(capacity)
                    .ok_or_else(|| invalid("soma das capacidades da origem excede u64"))?;
            }
            adj[u].push(to.len());
            to.push(v);
            cap.push(capacity);
            adj[v].push(to.len());
            to.push(u);
            cap.push(0);
            endpoints.push((u, v));
        }

        Ok(Self {
            to,
            cap,
            adj,
            endpoints,
            source: source.index(),
            sink: sink.index(),
        })
    }

    #[inline]
    pub(super) fn source(&self) -> usize {
        self.source
    }

    #[inline]
    pub(super) fn sink(&self) -> usize {
        self.sink
    }

    #[inline]
    pub(super) fn node_count(&self) -> usize {
        self.adj.len()
    }

    /// Origem de um arco.
    #[inline]
    pub(super) fn from(&self, arc: usize) -> usize {
        self.to[arc ^ 1]
    }

    /// Envia `amount` pelo arco `arc`, atualizando o arco reverso.
    #[inline]
    pub(super) fn push(&mut self, arc: usize, amount: u64) {
        self.cap[arc] -= amount;
        self.cap[arc ^ 1] += amount;
    }

    /// Monta o resultado: fluxo por aresta e corte minimo (vertices alcancaveis na residual).
    pub(super) fn finish(self, value: u64) -> MaxFlow {
        let edge_flows: Vec<u64> = (0..self.endpoints.len())
            .map(|k| self.cap[2 * k + 1])
            .collect();

        let mut reachable = vec![false; self.node_count()];
        let mut stack = vec![self.source];
        reachable[self.source] = true;
        while let Some(u) = stack.pop() {
            for &arc in &self.adj[u] {
                let v = self.to[arc];
                if self.cap[arc] > 0 && !reachable[v] {
                    reachable[v] = true;
                    stack.push(v);
                }
            }
        }

        let cut_edges = self
            .endpoints
            .iter()
            .enumerate()
            .filter(|&(_, &(u, v))| reachable[u] && !reachable[v])
            .map(|(k, _)| EdgeId::new(k))
            .collect();

        MaxFlow::new(value, edge_flows, reachable, cut_edges)
    }
}
