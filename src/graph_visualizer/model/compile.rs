//! Compilacao de [`EditableGraph`] para `graph_core::Graph<String, f64>` com
//! mapeamento bidirecional entre chaves estaveis do editor e IDs contiguos.

use std::collections::HashMap;

use crate::graph_core::{EdgeId, Graph, NodeId};
use crate::graph_visualizer::model::editable::{EdgeKey, EditableGraph, NodeKey};

/// Resultado da compilacao de um [`EditableGraph`] para `graph_core::Graph`.
#[derive(Clone, Debug)]
pub struct CompiledGraph {
    pub graph: Graph<String, f64>,
    pub positions: Vec<[f32; 2]>,
    node_keys: Vec<NodeKey>,
    edge_keys: Vec<EdgeKey>,
    key_to_node: HashMap<NodeKey, NodeId>,
    key_to_edge: HashMap<EdgeKey, EdgeId>,
}

impl CompiledGraph {
    /// Compila um `EditableGraph` em um `graph_core::Graph<String, f64>` contiguo.
    #[must_use]
    pub fn compile(editable: &EditableGraph) -> Self {
        let mut graph = Graph::with_capacity(
            editable.kind().direction,
            editable.node_count(),
            editable.edge_count(),
        );
        let mut positions = Vec::with_capacity(editable.node_count());
        let mut node_keys = Vec::with_capacity(editable.node_count());
        let mut key_to_node = HashMap::with_capacity(editable.node_count());

        for node in editable.nodes() {
            let id = graph.add_node(node.label.clone());
            positions.push(node.pos);
            node_keys.push(node.key);
            key_to_node.insert(node.key, id);
        }

        let mut edge_keys = Vec::with_capacity(editable.edge_count());
        let mut key_to_edge = HashMap::with_capacity(editable.edge_count());

        for edge in editable.edges() {
            if let (Some(&u), Some(&v)) =
                (key_to_node.get(&edge.source), key_to_node.get(&edge.target))
                && let Ok(edge_id) = graph.add_edge(u, v, edge.weight)
            {
                edge_keys.push(edge.key);
                key_to_edge.insert(edge.key, edge_id);
            }
        }

        Self {
            graph,
            positions,
            node_keys,
            edge_keys,
            key_to_node,
            key_to_edge,
        }
    }

    #[must_use]
    pub fn node_id(&self, key: NodeKey) -> Option<NodeId> {
        self.key_to_node.get(&key).copied()
    }

    #[must_use]
    pub fn node_key(&self, id: NodeId) -> Option<NodeKey> {
        self.node_keys.get(id.index()).copied()
    }

    #[must_use]
    pub fn edge_id(&self, key: EdgeKey) -> Option<EdgeId> {
        self.key_to_edge.get(&key).copied()
    }

    #[must_use]
    pub fn edge_key(&self, id: EdgeId) -> Option<EdgeKey> {
        self.edge_keys.get(id.index()).copied()
    }

    /// Retorna o rotulo legivel do vertice ou seu indice caso nao exista.
    #[must_use]
    pub fn node_label(&self, id: NodeId) -> String {
        self.graph
            .node_weight(id)
            .cloned()
            .unwrap_or_else(|| id.index().to_string())
    }
}
