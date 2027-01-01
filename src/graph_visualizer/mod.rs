//! Visualizador grafico interativo e engine de visualizacao para `graph_core`.
//!
//! Organizado em duas camadas:
//! - **Nucleo puro (sempre compilado):** `layout`, `style`, `model` (grafo
//!   editavel, tipos, geradores, propriedades) e `engine` (compatibilidade,
//!   catalogo de algoritmos, mapeamento de `graph_trace` e player).
//! - **Interface grafica nativa (feature `graph-visualizer`):** `viewer`
//!   (APIs `show_graph`/`run_realtime`) e `app` (aplicativo interativo completo
//!   para criar grafos e executar algoritmos passo a passo).

pub mod engine;
pub mod layout;
pub mod model;
pub mod style;

#[cfg(feature = "graph-visualizer")]
pub mod app;
#[cfg(feature = "graph-visualizer")]
pub mod viewer;

#[cfg(test)]
mod tests;

pub use engine::{
    AlgorithmCatalog, AlgorithmEntry, AlgorithmOutcome, Compatibility, InspectorState, ParamValue,
    PlaybackSpeed, PlayerState, RunParams, StepGroup, TracePlayer, apply_steps_up_to,
    check_compatibility, group_trace_steps,
};
pub use layout::{Layout, compute_positions};
pub use model::{
    CompiledGraph, EdgeKey, EditError, EditableEdge, EditableGraph, EditableNode, GeneratorConfig,
    GraphKind, GraphPreset, GraphProperties, NodeKey, Weighting, generate_graph,
};
pub use style::{Color, EdgeStyle, GraphStyle, NodeStyle};

#[cfg(feature = "graph-visualizer")]
pub use app::run_interactive_app;
#[cfg(feature = "graph-visualizer")]
pub use viewer::{ViewerConfig, run_realtime, show_graph};
