//! Erros do Floyd–Warshall.

use std::error::Error;
use std::fmt;

use crate::graph_core::{EdgeId, NodeId};

/// Erros que o Floyd–Warshall pode devolver.
#[derive(Debug, Clone, PartialEq)]
pub enum FloydWarshallError {
    InvalidWeight { edge: EdgeId, weight: f64 },
    WeightsTooLarge,
    TooManyNodes { nodes: usize },
    NegativeCycle { node: NodeId },
}

impl fmt::Display for FloydWarshallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWeight { edge, weight } => write!(
                f,
                "peso inválido na aresta {edge}: {weight}; o peso precisa ser um número finito"
            ),
            Self::WeightsTooLarge => write!(
                f,
                "a soma dos valores absolutos dos pesos passa de MAX_TOTAL_ABS_WEIGHT \
                 (f64::MAX / 4); as somas do algoritmo poderiam estourar o f64"
            ),
            Self::TooManyNodes { nodes } => write!(
                f,
                "grafo grande demais: com {nodes} vértices, a tabela n × n não cabe na memória"
            ),
            Self::NegativeCycle { node } => write!(
                f,
                "há um ciclo de peso negativo passando pelo vértice {node}; \
                 nesse caso a menor distância não existe"
            ),
        }
    }
}

impl Error for FloydWarshallError {}
