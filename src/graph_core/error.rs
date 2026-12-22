use std::error::Error;
use std::fmt;

use crate::graph_core::types::NodeId;

/// Erros retornados por operacoes da engine de grafos simples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    NodeNotFound(NodeId),
    SelfLoopNotAllowed(NodeId),
    DuplicateEdge { source: NodeId, target: NodeId },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(id) => write!(f, "vertice nao encontrado: {id}"),
            Self::SelfLoopNotAllowed(id) => {
                write!(f, "laco nao permitido em grafo simples no vertice {id}")
            }
            Self::DuplicateEdge { source, target } => {
                write!(
                    f,
                    "aresta duplicada nao permitida em grafo simples entre {source} e {target}"
                )
            }
        }
    }
}

impl Error for GraphError {}
