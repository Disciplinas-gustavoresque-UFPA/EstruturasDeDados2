//! Verificacao de compatibilidade entre requisitos de um algoritmo e um grafo.

use crate::graph_trace::{DirectionReq, Requirements, WeightReq};
use crate::graph_visualizer::model::{GraphKind, GraphProperties, Weighting};

/// Resultado da avaliacao de compatibilidade de um algoritmo com o grafo atual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compatibility {
    /// Totalmente compativel.
    Compatible,
    /// Pode executar, mas ha uma ou mais ressalvas importantes para o usuario.
    Warning(Vec<String>),
    /// Incompativel com o tipo ou estado atual do grafo, listando todos os motivos.
    Incompatible(Vec<String>),
}

impl Compatibility {
    #[must_use]
    pub fn is_runnable(&self) -> bool {
        !matches!(self, Self::Incompatible(_))
    }

    /// Retorna todos os motivos de bloqueio ou avisos associados.
    #[must_use]
    pub fn reasons(&self) -> &[String] {
        match self {
            Self::Compatible => &[],
            Self::Warning(list) | Self::Incompatible(list) => list.as_slice(),
        }
    }

    /// Formata os motivos em texto legivel (um por linha quando houver varios).
    #[must_use]
    pub fn summary_text(&self) -> Option<String> {
        let reasons = self.reasons();
        if reasons.is_empty() {
            None
        } else {
            Some(reasons.join("\n"))
        }
    }
}

/// Avalia se um algoritmo com `req` pode executar em um grafo de tipo `kind`
/// e propriedades dinamicas `props`, coletando **todos** os motivos de bloqueio.
#[must_use]
pub fn check_compatibility(
    req: &Requirements,
    kind: &GraphKind,
    props: &GraphProperties,
) -> Compatibility {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    match req.direction {
        DirectionReq::DirectedOnly if !kind.is_directed() => {
            errors.push(String::from("Exige grafo orientado."));
        }
        DirectionReq::UndirectedOnly if kind.is_directed() => {
            errors.push(String::from("Exige grafo nao orientado."));
        }
        DirectionReq::Any | DirectionReq::DirectedOnly | DirectionReq::UndirectedOnly => {}
    }

    match req.weights {
        WeightReq::Ignored => {
            if !matches!(kind.weighting, Weighting::Unweighted) {
                warnings.push(String::from(
                    "Ignora os pesos das arestas (considera custo unitario por salto).",
                ));
            }
        }
        WeightReq::NonNegative => {
            if props.has_negative_weights {
                errors.push(String::from("Nao suporta arestas com peso negativo."));
            }
            if matches!(kind.weighting, Weighting::FlowCapacity) {
                warnings.push(String::from(
                    "Usa as capacidades da rede de fluxo como custos das arestas.",
                ));
            }
        }
        WeightReq::Finite => {
            if req.warn_undirected_negative && !kind.is_directed() && props.has_negative_weights {
                warnings.push(String::from(
                    "Em grafo nao orientado, qualquer aresta negativa forma ciclo negativo (u-v-u).",
                ));
            }
        }
        WeightReq::IntegerCapacity => {
            if !matches!(kind.weighting, Weighting::FlowCapacity) {
                errors.push(String::from(
                    "Exige rede de fluxo (capacidades inteiras >= 0).",
                ));
            }
            if props.has_non_integer_capacities {
                errors.push(String::from(
                    "Todas as capacidades devem ser inteiras e >= 0.",
                ));
            }
        }
    }

    if req.distinct_endpoints && props.node_count < 2 {
        errors.push(String::from(
            "Exige pelo menos 2 vertices distintos (origem e destino).",
        ));
    } else if props.node_count < req.min_nodes {
        errors.push(format!("Exige pelo menos {} vertice(s).", req.min_nodes));
    }

    if !errors.is_empty() {
        Compatibility::Incompatible(errors)
    } else if !warnings.is_empty() {
        Compatibility::Warning(warnings)
    } else {
        Compatibility::Compatible
    }
}
