use crate::graph_core::{EdgeId, NodeId};

/// Caminho encontrado por um algoritmo de busca entre dois vertices.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchPath {
    /// Sequencia ordenada de vertices do ponto de partida ate o destino.
    pub nodes: Vec<NodeId>,
    /// Sequencia ordenada de arestas percorridas entre vertices consecutivos.
    pub edges: Vec<EdgeId>,
    /// Custo total acumulado ao longo do caminho.
    pub total_cost: f64,
}

impl SearchPath {
    /// Cria um novo `SearchPath`.
    #[must_use]
    pub fn new(nodes: Vec<NodeId>, edges: Vec<EdgeId>, total_cost: f64) -> Self {
        Self {
            nodes,
            edges,
            total_cost,
        }
    }

    /// Retorna o primeiro vertice do caminho, se houver.
    #[inline]
    #[must_use]
    pub fn start(&self) -> Option<NodeId> {
        self.nodes.first().copied()
    }

    /// Retorna o ultimo vertice do caminho, se houver.
    #[inline]
    #[must_use]
    pub fn target(&self) -> Option<NodeId> {
        self.nodes.last().copied()
    }

    /// Retorna a quantidade de arestas (saltos) no caminho.
    #[inline]
    #[must_use]
    pub fn hop_count(&self) -> usize {
        self.edges.len()
    }

    /// Retorna `true` se o caminho nao contem vertices.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
