//! Modelo de grafo editavel em memoria com suporte a remocao, rotulos e posicoes 2D.

use std::fmt;

use crate::graph_visualizer::model::kind::GraphKind;

/// Chave estavel de vertice no editor (nao muda quando outros vertices sao removidos).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeKey(pub usize);

/// Chave estavel de aresta no editor.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeKey(pub usize);

/// Vertice armazenado no editor.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableNode {
    pub key: NodeKey,
    pub label: String,
    pub pos: [f32; 2],
}

/// Aresta armazenada no editor.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableEdge {
    pub key: EdgeKey,
    pub source: NodeKey,
    pub target: NodeKey,
    pub weight: f64,
}

/// Erros de edicao de grafo no editor interativo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    NodeNotFound(NodeKey),
    EdgeNotFound(EdgeKey),
    SelfLoopNotAllowed,
    DuplicateEdge,
    InvalidWeight(&'static str),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(k) => write!(f, "vertice {} nao encontrado", k.0),
            Self::EdgeNotFound(k) => write!(f, "aresta {} nao encontrada", k.0),
            Self::SelfLoopNotAllowed => {
                write!(f, "lacos nao sao permitidos em grafos simples (graph_core)")
            }
            Self::DuplicateEdge => {
                write!(
                    f,
                    "arestas paralelas nao sao permitidas em grafos simples (graph_core)"
                )
            }
            Self::InvalidWeight(msg) => write!(f, "peso invalido: {msg}"),
        }
    }
}

impl std::error::Error for EditError {}

/// Grafo simples editavel com posicoes 2D e remocao livre de vertices e arestas.
#[derive(Clone, Debug)]
pub struct EditableGraph {
    kind: GraphKind,
    nodes: Vec<EditableNode>,
    edges: Vec<EditableEdge>,
    next_node_key: usize,
    next_edge_key: usize,
}

impl EditableGraph {
    /// Cria um grafo editavel vazio com o tipo especificado.
    #[must_use]
    pub fn new(kind: GraphKind) -> Self {
        Self {
            kind,
            nodes: Vec::new(),
            edges: Vec::new(),
            next_node_key: 0,
            next_edge_key: 0,
        }
    }

    #[must_use]
    pub const fn kind(&self) -> GraphKind {
        self.kind
    }

    #[must_use]
    pub fn nodes(&self) -> &[EditableNode] {
        &self.nodes
    }

    #[must_use]
    pub fn edges(&self) -> &[EditableEdge] {
        &self.edges
    }

    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    #[must_use]
    pub fn node(&self, key: NodeKey) -> Option<&EditableNode> {
        self.nodes.iter().find(|n| n.key == key)
    }

    pub fn node_mut(&mut self, key: NodeKey) -> Option<&mut EditableNode> {
        self.nodes.iter_mut().find(|n| n.key == key)
    }

    #[must_use]
    pub fn edge(&self, key: EdgeKey) -> Option<&EditableEdge> {
        self.edges.iter().find(|e| e.key == key)
    }

    /// Adiciona um novo vertice com rotulo automatico (`A`, `B`, ..., `Z`, `V26`, ...).
    pub fn add_node_auto(&mut self, pos: [f32; 2]) -> NodeKey {
        let label = default_node_label(self.next_node_key);
        self.add_node(label, pos)
    }

    /// Adiciona um novo vertice com rotulo e posicao explicita.
    pub fn add_node(&mut self, label: impl Into<String>, pos: [f32; 2]) -> NodeKey {
        let key = NodeKey(self.next_node_key);
        self.next_node_key += 1;
        self.nodes.push(EditableNode {
            key,
            label: label.into(),
            pos,
        });
        key
    }

    /// Remove um vertice e todas as arestas incidentes a ele.
    pub fn remove_node(&mut self, key: NodeKey) -> Result<(), EditError> {
        let Some(idx) = self.nodes.iter().position(|n| n.key == key) else {
            return Err(EditError::NodeNotFound(key));
        };
        self.nodes.remove(idx);
        self.edges.retain(|e| e.source != key && e.target != key);
        Ok(())
    }

    /// Verifica se ja existe aresta entre `source` e `target` respeitando orientacao.
    #[must_use]
    pub fn has_edge(&self, source: NodeKey, target: NodeKey) -> bool {
        self.edges.iter().any(|e| {
            if self.kind.is_directed() {
                e.source == source && e.target == target
            } else {
                (e.source == source && e.target == target)
                    || (e.source == target && e.target == source)
            }
        })
    }

    /// Adiciona uma aresta validando existencia, ausencia de laco/duplicata e peso.
    pub fn add_edge(
        &mut self,
        source: NodeKey,
        target: NodeKey,
        weight: f64,
    ) -> Result<EdgeKey, EditError> {
        if self.node(source).is_none() {
            return Err(EditError::NodeNotFound(source));
        }
        if self.node(target).is_none() {
            return Err(EditError::NodeNotFound(target));
        }
        if source == target {
            return Err(EditError::SelfLoopNotAllowed);
        }
        if self.has_edge(source, target) {
            return Err(EditError::DuplicateEdge);
        }
        let weight = self
            .kind
            .weighting
            .validate_weight(weight)
            .map_err(EditError::InvalidWeight)?;

        let key = EdgeKey(self.next_edge_key);
        self.next_edge_key += 1;
        self.edges.push(EditableEdge {
            key,
            source,
            target,
            weight,
        });
        Ok(key)
    }

    /// Atualiza o peso de uma aresta existente.
    pub fn set_edge_weight(&mut self, key: EdgeKey, weight: f64) -> Result<(), EditError> {
        let validated = self
            .kind
            .weighting
            .validate_weight(weight)
            .map_err(EditError::InvalidWeight)?;
        let Some(edge) = self.edges.iter_mut().find(|e| e.key == key) else {
            return Err(EditError::EdgeNotFound(key));
        };
        edge.weight = validated;
        Ok(())
    }

    /// Atualiza o rotulo de um vertice existente.
    pub fn set_node_label(
        &mut self,
        key: NodeKey,
        label: impl Into<String>,
    ) -> Result<(), EditError> {
        let Some(node) = self.node_mut(key) else {
            return Err(EditError::NodeNotFound(key));
        };
        node.label = label.into();
        Ok(())
    }

    /// Remove uma aresta pelo `EdgeKey`.
    pub fn remove_edge(&mut self, key: EdgeKey) -> Result<(), EditError> {
        let Some(idx) = self.edges.iter().position(|e| e.key == key) else {
            return Err(EditError::EdgeNotFound(key));
        };
        self.edges.remove(idx);
        Ok(())
    }

    /// Remove todos os vertices e arestas, mantendo o tipo do grafo.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.edges.clear();
        self.next_node_key = 0;
        self.next_edge_key = 0;
    }

    /// Aplica posicoes 2D (na mesma ordem de `self.nodes()`) aos vertices.
    pub fn apply_positions(&mut self, positions: &[[f32; 2]]) {
        for (node, &pos) in self.nodes.iter_mut().zip(positions.iter()) {
            node.pos = pos;
        }
    }
}

fn default_node_label(index: usize) -> String {
    if index < 26 {
        let ch = (b'A' + index as u8) as char;
        ch.to_string()
    } else {
        format!("V{index}")
    }
}
