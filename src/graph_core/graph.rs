use crate::graph_core::error::GraphError;
use crate::graph_core::types::{EdgeId, EdgeRef, NodeId};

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

    /// Insere um novo vertice com peso `weight` e retorna seu `NodeId`.
    pub fn add_node(&mut self, weight: N) -> NodeId {
        let id = NodeId::new(self.nodes.len());
        self.nodes.push(NodeEntry {
            weight,
            adjacency: Vec::new(),
        });
        id
    }

    /// Insere uma aresta entre `source` e `target` com peso `weight`.
    ///
    /// # Erros
    /// [`GraphError::NodeNotFound`] se `source` ou `target` nao existirem.
    /// [`GraphError::SelfLoopNotAllowed`] se `source == target`.
    /// [`GraphError::DuplicateEdge`] se ja existir aresta ligando `source` a `target`.
    pub fn add_edge(
        &mut self,
        source: NodeId,
        target: NodeId,
        weight: E,
    ) -> Result<EdgeId, GraphError> {
        self.validate_endpoints(source, target)?;

        if self.find_edge(source, target).is_some() {
            return Err(GraphError::DuplicateEdge { source, target });
        }

        Ok(self.push_edge(source, target, weight))
    }

    /// Atualiza o peso da aresta `(source, target)` se ja existir, ou cria uma nova.
    ///
    /// # Erros
    /// [`GraphError::NodeNotFound`] se `source` ou `target` nao existirem.
    /// [`GraphError::SelfLoopNotAllowed`] se `source == target`.
    pub fn update_edge(
        &mut self,
        source: NodeId,
        target: NodeId,
        weight: E,
    ) -> Result<EdgeId, GraphError> {
        self.validate_endpoints(source, target)?;
        if let Some(edge_id) = self.find_edge(source, target) {
            self.edges[edge_id.index()].weight = weight;
            return Ok(edge_id);
        }

        Ok(self.push_edge(source, target, weight))
    }

    /// Remove todos os vertices e arestas do grafo.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.edges.clear();
    }

    /// Retorna referencia imutavel ao peso do vertice `id`.
    #[inline]
    #[must_use]
    pub fn node_weight(&self, id: NodeId) -> Option<&N> {
        self.nodes.get(id.index()).map(|entry| &entry.weight)
    }

    /// Retorna referencia mutavel ao peso do vertice `id`.
    #[inline]
    #[must_use]
    pub fn node_weight_mut(&mut self, id: NodeId) -> Option<&mut N> {
        self.nodes
            .get_mut(id.index())
            .map(|entry| &mut entry.weight)
    }

    /// Retorna referencia imutavel ao peso da aresta `id`.
    #[inline]
    #[must_use]
    pub fn edge_weight(&self, id: EdgeId) -> Option<&E> {
        self.edges.get(id.index()).map(|entry| &entry.weight)
    }

    /// Retorna referencia mutavel ao peso da aresta `id`.
    ///
    /// Em grafos nao direcionados, a alteracao reflete automaticamente nos dois sentidos.
    #[inline]
    #[must_use]
    pub fn edge_weight_mut(&mut self, id: EdgeId) -> Option<&mut E> {
        self.edges
            .get_mut(id.index())
            .map(|entry| &mut entry.weight)
    }

    /// Retorna os extremos `(source, target)` da aresta `id`.
    #[inline]
    #[must_use]
    pub fn edge_endpoints(&self, id: EdgeId) -> Option<(NodeId, NodeId)> {
        self.edges
            .get(id.index())
            .map(|entry| (entry.source, entry.target))
    }

    /// Busca o [`EdgeId`] da aresta que liga `source` a `target`.
    #[must_use]
    pub fn find_edge(&self, source: NodeId, target: NodeId) -> Option<EdgeId> {
        let node = self.nodes.get(source.index())?;
        node.adjacency
            .iter()
            .find(|adj| adj.target == target)
            .map(|adj| adj.edge)
    }

    /// Retorna `true` se existe aresta ligando `source` a `target`.
    #[inline]
    #[must_use]
    pub fn has_edge(&self, source: NodeId, target: NodeId) -> bool {
        self.find_edge(source, target).is_some()
    }

    /// Retorna o grau de saida de `node` (equivalente ao grau total em grafos nao direcionados).
    #[inline]
    #[must_use]
    pub fn out_degree(&self, node: NodeId) -> Option<usize> {
        self.nodes
            .get(node.index())
            .map(|entry| entry.adjacency.len())
    }

    /// Retorna o grau de entrada de `node` (em grafos nao direcionados, equivale a `out_degree`).
    #[must_use]
    pub fn in_degree(&self, node: NodeId) -> Option<usize> {
        if !self.contains_node(node) {
            return None;
        }
        if !self.is_directed() {
            return self.out_degree(node);
        }

        let count = self.edges.iter().filter(|edge| edge.target == node).count();
        Some(count)
    }

    /// Itera sobre todos os [`NodeId`] do grafo em ordem crescente.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> {
        (0..self.nodes.len()).map(NodeId::new)
    }

    /// Itera sobre todas as arestas fisicas do grafo em ordem crescente.
    ///
    /// Em grafos nao direcionados, cada aresta e emitida exatamente uma vez.
    pub fn edges(&self) -> impl Iterator<Item = EdgeRef<'_, E>> {
        self.edges.iter().enumerate().map(|(idx, entry)| {
            EdgeRef::new(EdgeId::new(idx), entry.source, entry.target, &entry.weight)
        })
    }

    /// Itera sobre as arestas alcancaveis a partir de `node`.
    ///
    /// Em cada [`EdgeRef`] retornado, `source()` e `node` e `target()` e o vizinho.
    /// Caso `node` nao exista, retorna um iterador vazio.
    pub fn edges_from(&self, node: NodeId) -> impl Iterator<Item = EdgeRef<'_, E>> {
        let adjacency = self
            .nodes
            .get(node.index())
            .map(|entry| entry.adjacency.as_slice())
            .unwrap_or(&[]);

        adjacency.iter().map(move |adj| {
            let weight = &self.edges[adj.edge.index()].weight;
            EdgeRef::new(adj.edge, node, adj.target, weight)
        })
    }

    /// Itera sobre os [`NodeId`] vizinhos alcancaveis a partir de `node`.
    ///
    /// Caso `node` nao exista, retorna um iterador vazio.
    pub fn neighbors(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let adjacency = self
            .nodes
            .get(node.index())
            .map(|entry| entry.adjacency.as_slice())
            .unwrap_or(&[]);

        adjacency.iter().map(|adj| adj.target)
    }

    fn validate_endpoints(&self, source: NodeId, target: NodeId) -> Result<(), GraphError> {
        if !self.contains_node(source) {
            return Err(GraphError::NodeNotFound(source));
        }
        if !self.contains_node(target) {
            return Err(GraphError::NodeNotFound(target));
        }
        if source == target {
            return Err(GraphError::SelfLoopNotAllowed(source));
        }
        Ok(())
    }

    fn push_edge(&mut self, source: NodeId, target: NodeId, weight: E) -> EdgeId {
        let edge_id = EdgeId::new(self.edges.len());
        self.edges.push(EdgeEntry {
            source,
            target,
            weight,
        });

        self.nodes[source.index()].adjacency.push(Adjacency {
            edge: edge_id,
            target,
        });

        if !self.is_directed() {
            self.nodes[target.index()].adjacency.push(Adjacency {
                edge: edge_id,
                target: source,
            });
        }

        edge_id
    }
}
