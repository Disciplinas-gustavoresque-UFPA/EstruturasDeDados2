//! Verificacao de compatibilidade entre requisitos de um algoritmo e um grafo.

use crate::graph_trace::{DirectionReq, Requirements, WeightReq};
use crate::graph_visualizer::model::{GraphKind, GraphProperties, Weighting};

/// Resultado da avaliacao de compatibilidade de um algoritmo com o grafo atual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compatibility {
    /// Totalmente compativel.
    Compatible,
    /// Pode executar, mas ha uma ressalva importante para o usuario.
    Warning(String),
    /// Incompativel com o tipo ou estado atual do grafo.
    Incompatible(String),
}

impl Compatibility {
    #[must_use]
    pub fn is_runnable(&self) -> bool {
        !matches!(self, Self::Incompatible(_))
    }

    #[must_use]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Compatible => None,
            Self::Warning(msg) | Self::Incompatible(msg) => Some(msg.as_str()),
        }
    }
}

/// Avalia se um algoritmo com `req` pode executar em um grafo de tipo `kind`
/// e propriedades dinamicas `props`.
#[must_use]
pub fn check_compatibility(
    req: &Requirements,
    kind: &GraphKind,
    props: &GraphProperties,
) -> Compatibility {
    match req.direction {
        DirectionReq::Any => {}
        DirectionReq::DirectedOnly if !kind.is_directed() => {
            return Compatibility::Incompatible(String::from("Exige grafo orientado."));
        }
        DirectionReq::UndirectedOnly if kind.is_directed() => {
            return Compatibility::Incompatible(String::from("Exige grafo nao orientado."));
        }
        _ => {}
    }

    let mut warning: Option<String> = None;

    match req.weights {
        WeightReq::Ignored => {
            if !matches!(kind.weighting, Weighting::Unweighted) {
                warning = Some(String::from(
                    "Ignora os pesos das arestas (considera custo unitario por salto).",
                ));
            }
        }
        WeightReq::NonNegative => {
            if props.has_negative_weights {
                return Compatibility::Incompatible(String::from(
                    "Nao suporta arestas com peso negativo.",
                ));
            }
            if matches!(kind.weighting, Weighting::FlowCapacity) {
                warning = Some(String::from(
                    "Usa as capacidades da rede de fluxo como custos das arestas.",
                ));
            }
        }
        WeightReq::Finite => {
            if req.warn_undirected_negative && !kind.is_directed() && props.has_negative_weights {
                warning = Some(String::from(
                    "Em grafo nao orientado, qualquer aresta negativa forma ciclo negativo (u-v-u).",
                ));
            }
        }
        WeightReq::IntegerCapacity => {
            if !matches!(kind.weighting, Weighting::FlowCapacity) {
                return Compatibility::Incompatible(String::from(
                    "Exige rede de fluxo (capacidades inteiras >= 0).",
                ));
            }
            if props.has_non_integer_capacities {
                return Compatibility::Incompatible(String::from(
                    "Todas as capacidades devem ser inteiras e >= 0.",
                ));
            }
        }
    }

    if props.node_count < req.min_nodes {
        return Compatibility::Incompatible(format!(
            "Exige pelo menos {} vertice(s).",
            req.min_nodes
        ));
    }

    if req.distinct_endpoints && props.node_count < 2 {
        return Compatibility::Incompatible(String::from(
            "Exige pelo menos 2 vertices distintos (origem e destino).",
        ));
    }

    match warning {
        Some(msg) => Compatibility::Warning(msg),
        None => Compatibility::Compatible,
    }
}
