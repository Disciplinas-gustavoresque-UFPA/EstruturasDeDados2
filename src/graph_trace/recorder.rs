//! Gravador que agrupa eventos [`GraphEvent`] em passos logicos ([`TraceStep`]).

use crate::graph_trace::event::{GraphEvent, OwnedGraphEvent};
use crate::graph_trace::tracer::Tracer;

/// Um passo logico gravado durante a execucao de um algoritmo.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceStep {
    /// Descricao curta do passo (fornecida por `StepBegin` ou `SubstepBegin`).
    pub label: String,
    /// Indice do passo maior (grupo) ao qual este passo pertence.
    pub parent_group: usize,
    /// Indica se este passo e um subpasso fino (`true`) ou o cabecalho do passo maior (`false`).
    pub is_substep: bool,
    /// Eventos ocorridos dentro deste passo, em ordem cronologica.
    pub events: Vec<OwnedGraphEvent>,
}

impl TraceStep {
    /// Cria um passo principal vazio com o rotulo informado.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            parent_group: 0,
            is_substep: false,
            events: Vec::new(),
        }
    }

    #[must_use]
    fn new_in_group(label: impl Into<String>, parent_group: usize, is_substep: bool) -> Self {
        Self {
            label: label.into(),
            parent_group,
            is_substep,
            events: Vec::new(),
        }
    }
}

/// Implementacao de [`Tracer`] que grava eventos em memoria agrupados por passo.
///
/// Cada [`GraphEvent::StepBegin`] abre um novo passo maior (novo `parent_group`).
/// Cada [`GraphEvent::SubstepBegin`] abre um subpasso fino dentro do grupo atual.
/// Eventos emitidos antes do primeiro `StepBegin` sao agrupados em um passo inicial implicito.
#[derive(Clone, Debug, Default)]
pub struct TraceRecorder {
    steps: Vec<TraceStep>,
    next_group: usize,
}

impl TraceRecorder {
    /// Cria um gravador vazio.
    #[must_use]
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            next_group: 0,
        }
    }

    /// Retorna todos os passos gravados (principais e subpassos finos em ordem cronologica).
    #[must_use]
    pub fn steps(&self) -> &[TraceStep] {
        &self.steps
    }

    /// Consome o gravador devolvendo o vetor de passos.
    #[must_use]
    pub fn into_steps(self) -> Vec<TraceStep> {
        self.steps
    }

    /// Quantidade total de passos gravados (incluindo subpassos).
    #[must_use]
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// Quantidade de passos maiores (grupos).
    #[must_use]
    pub fn group_count(&self) -> usize {
        self.next_group
    }

    /// Retorna `true` se nenhum passo foi gravado.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Limpa todos os passos gravados.
    pub fn clear(&mut self) {
        self.steps.clear();
        self.next_group = 0;
    }

    /// Itera sobre todos os eventos gravados em todos os passos.
    pub fn all_events(&self) -> impl Iterator<Item = &OwnedGraphEvent> {
        self.steps.iter().flat_map(|s| s.events.iter())
    }
}

impl<'a> Tracer<GraphEvent<'a>> for TraceRecorder {
    fn emit(&mut self, event: GraphEvent<'a>) {
        match event {
            GraphEvent::StepBegin { label } => {
                let group = self.next_group;
                self.next_group += 1;
                self.steps
                    .push(TraceStep::new_in_group(label, group, false));
            }
            GraphEvent::SubstepBegin { label } => {
                let group = if self.next_group == 0 {
                    self.next_group = 1;
                    self.steps.push(TraceStep::new_in_group("Inicio", 0, false));
                    0
                } else {
                    self.next_group - 1
                };
                self.steps.push(TraceStep::new_in_group(label, group, true));
            }
            other => {
                if self.steps.is_empty() {
                    self.next_group = 1;
                    self.steps.push(TraceStep::new_in_group("Inicio", 0, false));
                }
                if let Some(current) = self.steps.last_mut() {
                    current.events.push(other.to_owned_event());
                }
            }
        }
    }
}
