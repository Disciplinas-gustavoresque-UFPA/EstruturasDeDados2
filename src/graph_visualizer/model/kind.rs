//! Definicao dos tipos de grafo suportados na criacao.

use crate::graph_core::Direction;

/// Esquema de ponderacao escolhido na criacao do grafo.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Weighting {
    /// Grafo nao ponderado (peso implicito 1.0, rotulos ocultos por padrao).
    Unweighted,
    /// Grafo ponderado com pesos reais finitos e nao negativos (`>= 0.0`).
    NonNegative,
    /// Grafo ponderado que permite pesos reais negativos.
    Signed,
    /// Rede de fluxo com capacidades inteiras nao negativas (`u64`).
    FlowCapacity,
}

impl Weighting {
    /// Rotulo legivel para exibicao na interface.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unweighted => "Nao ponderado",
            Self::NonNegative => "Ponderado (pesos >= 0)",
            Self::Signed => "Ponderado (permite negativos)",
            Self::FlowCapacity => "Rede de fluxo (capacidade inteira >= 0)",
        }
    }

    /// Peso padrao sugerido ao criar uma nova aresta.
    #[must_use]
    pub const fn default_edge_weight(self) -> f64 {
        match self {
            Self::Unweighted => 1.0,
            Self::NonNegative | Self::Signed => 1.0,
            Self::FlowCapacity => 10.0,
        }
    }

    /// Indica se o peso deve ser exibido nas arestas por padrao.
    #[must_use]
    pub const fn show_weights_by_default(self) -> bool {
        !matches!(self, Self::Unweighted)
    }

    /// Valida um peso conforme este esquema de ponderacao.
    pub fn validate_weight(self, weight: f64) -> Result<f64, &'static str> {
        if !weight.is_finite() {
            return Err("peso deve ser finito");
        }
        match self {
            Self::Unweighted => Ok(1.0),
            Self::NonNegative => {
                if weight < 0.0 {
                    Err("este grafo exige pesos >= 0")
                } else {
                    Ok(weight)
                }
            }
            Self::Signed => Ok(weight),
            Self::FlowCapacity => {
                if weight < 0.0 || weight.fract() != 0.0 || weight > (u64::MAX as f64) {
                    Err("rede de fluxo exige capacidade inteira >= 0")
                } else {
                    Ok(weight.trunc())
                }
            }
        }
    }
}

/// Tipo completo de um grafo criado no aplicativo.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct GraphKind {
    pub direction: Direction,
    pub weighting: Weighting,
}

impl GraphKind {
    /// Cria um novo `GraphKind`, forcando orientacao quando `weighting` e [`Weighting::FlowCapacity`].
    #[must_use]
    pub const fn new(direction: Direction, weighting: Weighting) -> Self {
        let direction = match weighting {
            Weighting::FlowCapacity => Direction::Directed,
            _ => direction,
        };
        Self {
            direction,
            weighting,
        }
    }

    #[must_use]
    pub const fn is_directed(self) -> bool {
        matches!(self.direction, Direction::Directed)
    }

    /// Descricao resumida do tipo do grafo.
    #[must_use]
    pub fn summary(self) -> String {
        let dir = if self.is_directed() {
            "Orientado"
        } else {
            "Nao orientado"
        };
        format!("{dir} | {}", self.weighting.label())
    }
}

impl Default for GraphKind {
    fn default() -> Self {
        Self::new(Direction::Undirected, Weighting::NonNegative)
    }
}
