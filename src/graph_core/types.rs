use std::fmt;

/// Identificador tipado de um vertice no grafo.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(usize);

impl NodeId {
    #[inline]
    pub(crate) const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Retorna o indice numerico do vertice (`0..graph.node_count()`).
    #[inline]
    pub const fn index(self) -> usize {
        self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({})", self.0)
    }
}

/// Identificador tipado de uma aresta fisica no grafo.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeId(usize);

impl EdgeId {
    #[inline]
    pub(crate) const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Retorna o indice numerico da aresta (`0..graph.edge_count()`).
    #[inline]
    pub const fn index(self) -> usize {
        self.0
    }
}

impl fmt::Display for EdgeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EdgeId({})", self.0)
    }
}

/// Referencia imutavel a uma aresta retornada ao percorrer o grafo.
#[derive(Debug, PartialEq, Eq)]
pub struct EdgeRef<'a, E> {
    id: EdgeId,
    source: NodeId,
    target: NodeId,
    weight: &'a E,
}

impl<'a, E> EdgeRef<'a, E> {
    #[inline]
    pub(crate) const fn new(id: EdgeId, source: NodeId, target: NodeId, weight: &'a E) -> Self {
        Self {
            id,
            source,
            target,
            weight,
        }
    }

    /// Identificador unico da aresta fisica.
    #[inline]
    pub const fn id(&self) -> EdgeId {
        self.id
    }

    /// Vertice de origem na consulta atual.
    #[inline]
    pub const fn source(&self) -> NodeId {
        self.source
    }

    /// Vertice de destino na consulta atual.
    #[inline]
    pub const fn target(&self) -> NodeId {
        self.target
    }

    /// Referencia ao peso armazenado na aresta.
    #[inline]
    pub const fn weight(&self) -> &'a E {
        self.weight
    }
}
