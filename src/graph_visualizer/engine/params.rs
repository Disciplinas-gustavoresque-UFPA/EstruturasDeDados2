//! Valores em tempo de execucao dos parametros declarados em [`AlgorithmInfo`].

use std::collections::HashMap;

use crate::graph_core::NodeId;
use crate::graph_trace::{AlgorithmInfo, ParamSpec, TargetReq};

/// Valor concreto de um parametro editavel.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Float(f64),
    Int(i64),
    Bool(bool),
    Choice(usize),
    Seed(Option<u64>),
}

/// Conjunto completo de parametros escolhidos pelo usuario para rodar um algoritmo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunParams {
    pub source: Option<NodeId>,
    pub target: Option<NodeId>,
    pub values: HashMap<String, ParamValue>,
}

impl RunParams {
    /// Inicializa os parametros com os valores padrao declarados em `info`.
    #[must_use]
    pub fn from_info(info: &AlgorithmInfo, node_count: usize) -> Self {
        let mut values = HashMap::new();
        for spec in info.params {
            let (id, val) = match *spec {
                ParamSpec::Float { id, default, .. } => (id, ParamValue::Float(default)),
                ParamSpec::Int { id, default, .. } => (id, ParamValue::Int(default)),
                ParamSpec::Bool { id, default, .. } => (id, ParamValue::Bool(default)),
                ParamSpec::Choice { id, default, .. } => (id, ParamValue::Choice(default)),
                ParamSpec::Seed { id, .. } => (id, ParamValue::Seed(Some(42))),
            };
            values.insert(id.to_owned(), val);
        }

        let source = if info.requirements.needs_source && node_count > 0 {
            Some(NodeId::new(0))
        } else {
            None
        };

        let target = match info.requirements.needs_target {
            TargetReq::Required if node_count >= 2 => Some(NodeId::new(node_count - 1)),
            TargetReq::Required if node_count == 1 => Some(NodeId::new(0)),
            TargetReq::None | TargetReq::Optional | TargetReq::Required => None,
        };

        Self {
            source,
            target,
            values,
        }
    }

    /// Garante que `source` e `target` continuem validos apos alteracoes no numero de vertices.
    pub fn clamp_to_node_count(&mut self, info: &AlgorithmInfo, node_count: usize) {
        if node_count == 0 {
            self.source = None;
            self.target = None;
            return;
        }
        if let Some(s) = self.source
            && s.index() >= node_count
        {
            self.source = Some(NodeId::new(0));
        }
        if info.requirements.needs_source && self.source.is_none() {
            self.source = Some(NodeId::new(0));
        }
        if let Some(t) = self.target
            && t.index() >= node_count
        {
            self.target = Some(NodeId::new(node_count - 1));
        }
        if matches!(info.requirements.needs_target, TargetReq::Required) && self.target.is_none() {
            self.target = Some(NodeId::new(node_count.saturating_sub(1)));
        }
    }

    #[must_use]
    pub fn get_float(&self, id: &str, fallback: f64) -> f64 {
        match self.values.get(id) {
            Some(ParamValue::Float(v)) => *v,
            _ => fallback,
        }
    }

    #[must_use]
    pub fn get_int(&self, id: &str, fallback: i64) -> i64 {
        match self.values.get(id) {
            Some(ParamValue::Int(v)) => *v,
            _ => fallback,
        }
    }

    #[must_use]
    pub fn get_bool(&self, id: &str, fallback: bool) -> bool {
        match self.values.get(id) {
            Some(ParamValue::Bool(v)) => *v,
            _ => fallback,
        }
    }

    #[must_use]
    pub fn get_choice(&self, id: &str, fallback: usize) -> usize {
        match self.values.get(id) {
            Some(ParamValue::Choice(v)) => *v,
            _ => fallback,
        }
    }

    #[must_use]
    pub fn get_seed(&self, id: &str) -> Option<u64> {
        match self.values.get(id) {
            Some(ParamValue::Seed(v)) => *v,
            _ => None,
        }
    }
}
