//! Metadados declarativos de algoritmos: requisitos de grafo e especificacao de parametros.

/// Restricao de orientacao do grafo aceita por um algoritmo.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DirectionReq {
    /// Aceita grafos orientados e nao orientados.
    Any,
    /// Exige grafo orientado.
    DirectedOnly,
    /// Exige grafo nao orientado.
    UndirectedOnly,
}

/// Restricao de ponderacao das arestas exigida por um algoritmo.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeightReq {
    /// Ignora os pesos das arestas (ex.: BFS).
    Ignored,
    /// Exige pesos finitos e nao negativos (`>= 0.0`).
    NonNegative,
    /// Aceita qualquer peso finito (inclusive negativos).
    Finite,
    /// Exige capacidades inteiras nao negativas (rede de fluxo).
    IntegerCapacity,
}

/// Se o algoritmo usa um vertice de destino.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TargetReq {
    /// Nao usa vertice de destino.
    None,
    /// Aceita destino opcional (caminho ate `target` ou todos os vertices).
    Optional,
    /// Exige um vertice de destino.
    Required,
}

/// Conjunto de pre-requisitos de um algoritmo sobre o grafo de entrada.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Requirements {
    pub direction: DirectionReq,
    pub weights: WeightReq,
    pub needs_source: bool,
    pub needs_target: TargetReq,
    /// Exige que origem e destino sejam vertices distintos (ex.: fluxo maximo).
    pub distinct_endpoints: bool,
    /// Em grafos nao orientados com aresta negativa, avisa sobre ciclo negativo garantido.
    pub warn_undirected_negative: bool,
    /// Numero minimo de vertices para executar.
    pub min_nodes: usize,
}

/// Especificacao declarativa de um parametro extra editavel na interface.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ParamSpec {
    Float {
        id: &'static str,
        label: &'static str,
        min: f64,
        max: f64,
        default: f64,
    },
    Int {
        id: &'static str,
        label: &'static str,
        min: i64,
        max: i64,
        default: i64,
    },
    Bool {
        id: &'static str,
        label: &'static str,
        default: bool,
    },
    Choice {
        id: &'static str,
        label: &'static str,
        options: &'static [&'static str],
        default: usize,
    },
    Seed {
        id: &'static str,
        label: &'static str,
    },
}

/// Ficha declarativa de um algoritmo de grafo.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct AlgorithmInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    pub description: &'static str,
    pub requirements: Requirements,
    pub params: &'static [ParamSpec],
}
