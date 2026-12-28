//! Vocabulario semantico de eventos para algoritmos sobre `graph_core`.

use crate::graph_core::{EdgeId, NodeId};

/// Evento emprestado emitido por um algoritmo de grafo.
///
/// Descreve *o que aconteceu* (semantica), nunca *como desenhar* (cores ou
/// layout). O consumidor decide a representacao visual.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GraphEvent<'a> {
    /// Marca o inicio de um novo passo logico principal na execucao.
    StepBegin { label: &'a str },
    /// Marca o inicio de um subpasso fino dentro do passo principal atual.
    SubstepBegin { label: &'a str },
    /// Indica uma fase ou rodada nomeada (ex.: iteracao do ACO, rodada do Bellman-Ford, `k` do Floyd-Warshall).
    Phase { name: &'a str, index: usize },
    /// Um vertice foi descoberto pela primeira vez (entrou na fronteira).
    NodeDiscovered { node: NodeId },
    /// Um vertice esta sendo visitado/expandido no momento.
    NodeVisited { node: NodeId },
    /// Um vertice foi finalizado/fechado com seu valor definitivo.
    NodeFinalized { node: NodeId },
    /// Associa um valor numerico rotulado a um vertice (ex.: `d`, `g`, `f`, `h`, `nivel`).
    NodeValue {
        node: NodeId,
        key: &'a str,
        value: f64,
    },
    /// Uma aresta esta sendo examinada/avaliada.
    EdgeExamined { edge: EdgeId },
    /// Uma aresta provocou relaxamento/melhoria de custo.
    EdgeRelaxed { edge: EdgeId, new_value: f64 },
    /// Uma aresta foi aceita na estrutura resultado (arvore BFS, MST, etc.).
    EdgeAccepted { edge: EdgeId },
    /// Uma aresta foi rejeitada com um motivo legivel (ex.: `"ciclo"`).
    EdgeRejected { edge: EdgeId, reason: &'a str },
    /// Associa um valor numerico rotulado a uma aresta (ex.: `fluxo`, `feromonio`).
    EdgeValue {
        edge: EdgeId,
        key: &'a str,
        value: f64,
    },
    /// Atualiza um mapa inteiro de valores indexados por `EdgeId::index()`.
    EdgeValues { key: &'a str, values: &'a [f64] },
    /// Um vertice foi inserido na estrutura de fronteira (fila, pilha, heap).
    FrontierPush { node: NodeId, priority: Option<f64> },
    /// Um vertice foi retirado da estrutura de fronteira.
    FrontierPop { node: NodeId },
    /// Um caminho completo foi encontrado ou atualizado.
    PathFound {
        nodes: &'a [NodeId],
        edges: &'a [EdgeId],
        cost: f64,
    },
    /// Atualiza uma celula `(row, col)` de uma matriz de distancias (ex.: Floyd-Warshall).
    MatrixCell {
        row: NodeId,
        col: NodeId,
        value: f64,
    },
    /// Um ciclo negativo alcancavel foi detectado.
    NegativeCycle,
    /// Mensagem livre de contexto para o usuario.
    Note(&'a str),
    /// Ponto de extensao para dados especificos nao cobertos pelas variantes padrao.
    Custom { kind: &'a str, payload: &'a [f64] },
}

impl GraphEvent<'_> {
    /// Converte o evento emprestado em sua versao proprietaria [`OwnedGraphEvent`].
    #[must_use]
    pub fn to_owned_event(&self) -> OwnedGraphEvent {
        match *self {
            Self::StepBegin { label } => OwnedGraphEvent::StepBegin {
                label: label.to_owned(),
            },
            Self::SubstepBegin { label } => OwnedGraphEvent::SubstepBegin {
                label: label.to_owned(),
            },
            Self::Phase { name, index } => OwnedGraphEvent::Phase {
                name: name.to_owned(),
                index,
            },
            Self::NodeDiscovered { node } => OwnedGraphEvent::NodeDiscovered { node },
            Self::NodeVisited { node } => OwnedGraphEvent::NodeVisited { node },
            Self::NodeFinalized { node } => OwnedGraphEvent::NodeFinalized { node },
            Self::NodeValue { node, key, value } => OwnedGraphEvent::NodeValue {
                node,
                key: key.to_owned(),
                value,
            },
            Self::EdgeExamined { edge } => OwnedGraphEvent::EdgeExamined { edge },
            Self::EdgeRelaxed { edge, new_value } => {
                OwnedGraphEvent::EdgeRelaxed { edge, new_value }
            }
            Self::EdgeAccepted { edge } => OwnedGraphEvent::EdgeAccepted { edge },
            Self::EdgeRejected { edge, reason } => OwnedGraphEvent::EdgeRejected {
                edge,
                reason: reason.to_owned(),
            },
            Self::EdgeValue { edge, key, value } => OwnedGraphEvent::EdgeValue {
                edge,
                key: key.to_owned(),
                value,
            },
            Self::EdgeValues { key, values } => OwnedGraphEvent::EdgeValues {
                key: key.to_owned(),
                values: values.to_vec(),
            },
            Self::FrontierPush { node, priority } => {
                OwnedGraphEvent::FrontierPush { node, priority }
            }
            Self::FrontierPop { node } => OwnedGraphEvent::FrontierPop { node },
            Self::PathFound { nodes, edges, cost } => OwnedGraphEvent::PathFound {
                nodes: nodes.to_vec(),
                edges: edges.to_vec(),
                cost,
            },
            Self::MatrixCell { row, col, value } => OwnedGraphEvent::MatrixCell { row, col, value },
            Self::NegativeCycle => OwnedGraphEvent::NegativeCycle,
            Self::Note(text) => OwnedGraphEvent::Note(text.to_owned()),
            Self::Custom { kind, payload } => OwnedGraphEvent::Custom {
                kind: kind.to_owned(),
                payload: payload.to_vec(),
            },
        }
    }
}

/// Versao proprietaria (sem lifetimes) de [`GraphEvent`], adequada para
/// armazenamento em historico e reproducao passo a passo.
#[derive(Clone, Debug, PartialEq)]
pub enum OwnedGraphEvent {
    StepBegin {
        label: String,
    },
    SubstepBegin {
        label: String,
    },
    Phase {
        name: String,
        index: usize,
    },
    NodeDiscovered {
        node: NodeId,
    },
    NodeVisited {
        node: NodeId,
    },
    NodeFinalized {
        node: NodeId,
    },
    NodeValue {
        node: NodeId,
        key: String,
        value: f64,
    },
    EdgeExamined {
        edge: EdgeId,
    },
    EdgeRelaxed {
        edge: EdgeId,
        new_value: f64,
    },
    EdgeAccepted {
        edge: EdgeId,
    },
    EdgeRejected {
        edge: EdgeId,
        reason: String,
    },
    EdgeValue {
        edge: EdgeId,
        key: String,
        value: f64,
    },
    EdgeValues {
        key: String,
        values: Vec<f64>,
    },
    FrontierPush {
        node: NodeId,
        priority: Option<f64>,
    },
    FrontierPop {
        node: NodeId,
    },
    PathFound {
        nodes: Vec<NodeId>,
        edges: Vec<EdgeId>,
        cost: f64,
    },
    MatrixCell {
        row: NodeId,
        col: NodeId,
        value: f64,
    },
    NegativeCycle,
    Note(String),
    Custom {
        kind: String,
        payload: Vec<f64>,
    },
}
