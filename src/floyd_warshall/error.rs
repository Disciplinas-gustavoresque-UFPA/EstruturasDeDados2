//! Erros do Floyd–Warshall.

use std::error::Error;
use std::fmt;

use crate::graph_core::{EdgeId, NodeId};

/// O que pode dar errado ao chamar [`floyd_warshall`](super::floyd_warshall).
///
/// Cada erro tem uma mensagem em português, que diz o problema e onde ele
/// está: `println!("{erro}")`.
#[derive(Debug, Clone, PartialEq)]
pub enum FloydWarshallError {
    /// Uma aresta tem peso `NaN`, `+∞` ou `−∞`. `edge` é a primeira aresta
    /// inválida, na ordem de [`Graph::edges`](crate::graph_core::Graph::edges),
    /// e `weight` é o peso dela.
    InvalidWeight { edge: EdgeId, weight: f64 },
    /// A soma dos pesos em valor absoluto passa de
    /// [`MAX_TOTAL_ABS_WEIGHT`](super::MAX_TOTAL_ABS_WEIGHT): as somas do
    /// algoritmo poderiam estourar o `f64`.
    WeightsTooLarge,
    /// As tabelas n × n não cabem: a conta n × n passa do maior `usize`, ou o
    /// sistema recusou a memória. `nodes` é o número de vértices do grafo.
    TooManyNodes { nodes: usize },
    /// Há um ciclo de peso negativo: a cada volta nele o custo diminui, então
    /// a menor distância não existe. `node` é um vértice do ciclo: o algoritmo
    /// para na rodada em que algum vértice volta a si mesmo com custo
    /// negativo, e o primeiro a conseguir isso está no próprio ciclo.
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
                "há um ciclo de peso negativo: o vértice {node} sai e volta a si mesmo \
                 com custo negativo; nesse caso a menor distância não existe"
            ),
        }
    }
}

impl Error for FloydWarshallError {}
