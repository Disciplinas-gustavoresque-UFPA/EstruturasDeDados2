use crate::graph_core::types::{EdgeId, NodeId};

/// Define se o grafo e direcionado ou nao direcionado.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Directed,
    Undirected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Adjacency {
    edge: EdgeId,
    target: NodeId,
}

#[derive(Debug, Clone)]
struct NodeEntry<N> {
    weight: N,
    adjacency: Vec<Adjacency>,
}

#[derive(Debug, Clone)]
struct EdgeEntry<E> {
    source: NodeId,
    target: NodeId,
    weight: E,
}

/// Engine de grafos simples (direcionados ou nao direcionados) baseada em Arena Allocation.
#[derive(Debug, Clone)]
pub struct Graph<N, E> {
    direction: Direction,
    nodes: Vec<NodeEntry<N>>,
    edges: Vec<EdgeEntry<E>>,
}

impl<N, E> Graph<N, E> {
    /// Cria um grafo vazio com a direcionalidade especificada.
    #[must_use]
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    /// Cria um grafo simples direcionado vazio.
    #[must_use]
    pub fn new_directed() -> Self {
        Self::new(Direction::Directed)
    }

    /// Cria um grafo simples nao direcionado vazio.
    #[must_use]
    pub fn new_undirected() -> Self {
        Self::new(Direction::Undirected)
    }

    /// Cria um grafo vazio com capacidade pre-alocada para vertices e arestas.
    #[must_use]
    pub fn with_capacity(direction: Direction, nodes: usize, edges: usize) -> Self {
        Self {
            direction,
            nodes: Vec::with_capacity(nodes),
            edges: Vec::with_capacity(edges),
        }
    }

    /// Retorna a direcionalidade do grafo.
    #[inline]
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Retorna `true` se o grafo for direcionado.
    #[inline]
    #[must_use]
    pub fn is_directed(&self) -> bool {
        self.direction == Direction::Directed
    }

    /// Retorna a quantidade de vertices no grafo.
    #[inline]
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Retorna a quantidade de arestas fisicas no grafo.
    #[inline]
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Retorna `true` se o grafo nao possui vertices.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Verifica se o vertice `id` existe no grafo.
    #[inline]
    #[must_use]
    pub fn contains_node(&self, id: NodeId) -> bool {
        id.index() < self.nodes.len()
    }

    /// Verifica se a aresta `id` existe no grafo.
    #[inline]
    #[must_use]
    pub fn contains_edge(&self, id: EdgeId) -> bool {
        id.index() < self.edges.len()
    }
}
