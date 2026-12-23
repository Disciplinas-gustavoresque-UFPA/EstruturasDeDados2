//! Gravador que agrupa eventos [`GraphEvent`] em passos logicos ([`TraceStep`]).

use crate::graph_trace::event::{GraphEvent, OwnedGraphEvent};
use crate::graph_trace::tracer::Tracer;

/// Um passo logico gravado durante a execucao de um algoritmo.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceStep {
    /// Descricao curta do passo (fornecida por `StepBegin`).
    pub label: String,
    /// Eventos ocorridos dentro deste passo, em ordem cronologica.
    pub events: Vec<OwnedGraphEvent>,
}

impl TraceStep {
    /// Cria um passo vazio com o rotulo informado.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            events: Vec::new(),
        }
    }
}

/// Implementacao de [`Tracer`] que grava eventos em memoria agrupados por passo.
///
/// Cada [`GraphEvent::StepBegin`] abre um novo [`TraceStep`]. Eventos emitidos
/// antes do primeiro `StepBegin` sao agrupados em um passo inicial implicito.
#[derive(Clone, Debug, Default)]
pub struct TraceRecorder {
    steps: Vec<TraceStep>,
}

impl TraceRecorder {
    /// Cria um gravador vazio.
    #[must_use]
    pub fn new() -> Self {
        Self { steps: Vec::new() }
    }

    /// Retorna todos os passos gravados.
    #[must_use]
    pub fn steps(&self) -> &[TraceStep] {
        &self.steps
    }

    /// Consome o gravador devolvendo o vetor de passos.
    #[must_use]
    pub fn into_steps(self) -> Vec<TraceStep> {
        self.steps
    }

    /// Quantidade de passos gravados.
    #[must_use]
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Retorna `true` se nenhum passo foi gravado.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Limpa todos os passos gravados.
    pub fn clear(&mut self) {
        self.steps.clear();
    }

    /// Itera sobre todos os eventos gravados em todos os passos.
    pub fn all_events(&self) -> impl Iterator<Item = &OwnedGraphEvent> {
        self.steps.iter().flat_map(|s| s.events.iter())
    }
}

impl<'a> Tracer<GraphEvent<'a>> for TraceRecorder {
    fn emit(&mut self, event: GraphEvent<'a>) {
        if let GraphEvent::StepBegin { label } = event {
            self.steps.push(TraceStep::new(label));
            return;
        }

        if self.steps.is_empty() {
            self.steps.push(TraceStep::new("Inicio"));
        }

        if let Some(current) = self.steps.last_mut() {
            current.events.push(event.to_owned_event());
        }
    }
}
