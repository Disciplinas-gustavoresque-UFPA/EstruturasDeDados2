//! Modelo editavel de grafo, tipos de grafo, compilacao para `graph_core`,
//! geradores de topologias e analise dinamica de propriedades.

pub mod compile;
pub mod editable;
pub mod generators;
pub mod kind;
pub mod properties;

pub use compile::CompiledGraph;
pub use editable::{EdgeKey, EditError, EditableEdge, EditableGraph, EditableNode, NodeKey};
pub use generators::{GeneratorConfig, GraphPreset, generate_graph};
pub use kind::{GraphKind, Weighting};
pub use properties::GraphProperties;
