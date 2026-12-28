use std::error::Error;
use std::fmt;

use crate::graph_core::{EdgeId, NodeId};

/// Erros retornados pelos algoritmos de busca em grafos.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchError {
    /// Vertice de origem ou destino nao existe no grafo.
    NodeNotFound(NodeId),
    /// Aresta possui peso invalido para o algoritmo (negativo, NaN ou infinito).
    InvalidWeight { edge: EdgeId, weight: f64 },
    /// Parametro de configuracao invalido fornecido ao algoritmo.
    InvalidParameter(&'static str),
    /// Ciclo de peso total negativo alcancavel a partir do vertice de origem.
    NegativeCycle,
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(id) => write!(f, "vertice nao encontrado no grafo: {id}"),
            Self::InvalidWeight { edge, weight } => {
                write!(f, "peso invalido na aresta {edge}: {weight}")
            }
            Self::InvalidParameter(msg) => write!(f, "parametro invalido: {msg}"),
            Self::NegativeCycle => {
                write!(f, "ciclo negativo alcancavel detectado no grafo")
            }
        }
    }
}

impl Error for SearchError {}
