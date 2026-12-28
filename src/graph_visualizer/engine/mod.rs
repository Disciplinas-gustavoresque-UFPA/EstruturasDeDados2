//! Nucleo independente de GUI do visualizador: compatibilidade, parametros,
//! catalogo de algoritmos, mapeamento generico de eventos e player.

pub mod catalog;
pub mod compat;
pub mod mapper;
pub mod params;
pub mod player;

pub use catalog::{AlgorithmCatalog, AlgorithmEntry, AlgorithmOutcome};
pub use compat::{Compatibility, check_compatibility};
pub use mapper::{InspectorState, apply_steps_up_to, format_compact_number};
pub use params::{ParamValue, RunParams};
pub use player::{PlaybackSpeed, PlayerState, StepGroup, TracePlayer, group_trace_steps};
