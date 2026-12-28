//! Biblioteca leve de instrumentacao e rastreamento para algoritmos em grafos.
//!
//! Fornece uma abstracao desacoplada entre algoritmos (`graph_algorithms`,
//! `floyd_warshall`, etc.) e consumidores (como `graph_visualizer`, testes ou
//! ferramentas de diagnostico):
//!
//! - [`Tracer`]: trait generico para emissao de eventos, com [`NoTrace`] de
//!   custo zero (eliminado na monomorfizacao).
//! - [`GraphEvent`] / [`OwnedGraphEvent`]: vocabulario semantico de eventos
//!   de algoritmos em grafos.
//! - [`TraceRecorder`] / [`TraceStep`]: gravador pronto que agrupa eventos em
//!   passos logicos para reproducao e verificacao.
//! - [`AlgorithmInfo`], [`Requirements`] e [`ParamSpec`]: metadados declarativos
//!   que descrevem compatibilidade e parametros de cada algoritmo.

pub mod event;
pub mod info;
pub mod recorder;
pub mod tracer;

#[cfg(test)]
mod tests;

pub use event::{GraphEvent, OwnedGraphEvent};
pub use info::{AlgorithmInfo, DirectionReq, ParamSpec, Requirements, TargetReq, WeightReq};
pub use recorder::{TraceRecorder, TraceStep};
pub use tracer::{NoTrace, Tracer};
