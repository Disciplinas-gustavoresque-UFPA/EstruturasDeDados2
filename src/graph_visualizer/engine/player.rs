//! Maquina de estados do player de reproducao passo a passo.

use crate::graph_trace::TraceStep;

/// Tres velocidades discretas de reproducao.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PlaybackSpeed {
    /// 1 passo por segundo.
    Slow,
    /// 3 passos por segundo.
    #[default]
    Normal,
    /// 10 passos por segundo.
    Fast,
}

impl PlaybackSpeed {
    pub const ALL: &'static [Self] = &[Self::Slow, Self::Normal, Self::Fast];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Slow => "Lenta (1x)",
            Self::Normal => "Normal (3x)",
            Self::Fast => "Rapida (10x)",
        }
    }

    #[must_use]
    pub const fn steps_per_second(self) -> f32 {
        match self {
            Self::Slow => 1.0,
            Self::Normal => 3.0,
            Self::Fast => 10.0,
        }
    }
}

/// Estado atual do player.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PlayerState {
    #[default]
    Empty,
    Ready,
    Playing,
    Paused,
    Finished,
}

/// Controlador de reproducao de uma sequencia de [`TraceStep`].
///
/// Sem dependencia de GUI: avanca o tempo via [`TracePlayer::tick`], permitindo
/// testes unitarios deterministicos.
#[derive(Clone, Debug, Default)]
pub struct TracePlayer {
    steps: Vec<TraceStep>,
    current: usize,
    state: PlayerState,
    speed: PlaybackSpeed,
    accumulator: f32,
}

impl TracePlayer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Carrega uma nova sequencia de passos e posiciona no passo 0.
    pub fn load(&mut self, steps: Vec<TraceStep>) {
        self.steps = steps;
        self.current = 0;
        self.accumulator = 0.0;
        self.state = if self.steps.is_empty() {
            PlayerState::Empty
        } else {
            PlayerState::Ready
        };
    }

    /// Descarta o traco atual (ex.: quando o grafo ou parametros mudam).
    pub fn clear(&mut self) {
        self.steps.clear();
        self.current = 0;
        self.accumulator = 0.0;
        self.state = PlayerState::Empty;
    }

    #[must_use]
    pub fn steps(&self) -> &[TraceStep] {
        &self.steps
    }

    #[must_use]
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    #[must_use]
    pub fn current_step(&self) -> Option<usize> {
        if self.steps.is_empty() {
            None
        } else {
            Some(self.current)
        }
    }

    #[must_use]
    pub const fn state(&self) -> PlayerState {
        self.state
    }

    #[must_use]
    pub const fn speed(&self) -> PlaybackSpeed {
        self.speed
    }

    pub fn set_speed(&mut self, speed: PlaybackSpeed) {
        self.speed = speed;
    }

    #[must_use]
    pub fn is_playing(&self) -> bool {
        matches!(self.state, PlayerState::Playing)
    }

    /// Indica se ha um traco carregado (bloqueia edicao estrutural do grafo).
    #[must_use]
    pub fn is_active(&self) -> bool {
        !matches!(self.state, PlayerState::Empty)
    }

    /// Inicia ou retoma a reproducao automatica.
    pub fn play(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        if matches!(self.state, PlayerState::Finished) {
            self.current = 0;
        }
        self.accumulator = 0.0;
        self.state = if self.steps.len() <= 1 {
            PlayerState::Finished
        } else {
            PlayerState::Playing
        };
    }

    /// Pausa a reproducao automatica.
    pub fn pause(&mut self) {
        if matches!(self.state, PlayerState::Playing) {
            self.state = PlayerState::Paused;
        }
    }

    /// Alterna entre tocar e pausar.
    pub fn toggle_play(&mut self) {
        if self.is_playing() {
            self.pause();
        } else {
            self.play();
        }
    }

    /// Avanca exatamente um passo e pausa.
    pub fn step_forward(&mut self) -> bool {
        if self.steps.is_empty() {
            return false;
        }
        self.accumulator = 0.0;
        if self.current + 1 < self.steps.len() {
            self.current += 1;
            self.state = if self.current + 1 == self.steps.len() {
                PlayerState::Finished
            } else {
                PlayerState::Paused
            };
            true
        } else {
            self.state = PlayerState::Finished;
            false
        }
    }

    /// Volta exatamente um passo e pausa.
    pub fn step_backward(&mut self) -> bool {
        if self.steps.is_empty() {
            return false;
        }
        self.accumulator = 0.0;
        if self.current > 0 {
            self.current -= 1;
            self.state = PlayerState::Paused;
            true
        } else {
            false
        }
    }

    /// Vai diretamente para o passo `index`.
    pub fn seek(&mut self, index: usize) {
        if self.steps.is_empty() {
            return;
        }
        self.current = index.min(self.steps.len() - 1);
        self.accumulator = 0.0;
        if self.current + 1 == self.steps.len() {
            self.state = PlayerState::Finished;
        } else if !self.is_playing() {
            self.state = PlayerState::Paused;
        }
    }

    /// Volta para o passo 0 em estado `Ready`.
    pub fn reset(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        self.current = 0;
        self.accumulator = 0.0;
        self.state = PlayerState::Ready;
    }

    /// Avanca o relogio interno em `dt` segundos. Retorna `true` se o passo mudou.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.is_playing() || self.steps.is_empty() {
            return false;
        }
        let step_interval = 1.0 / self.speed.steps_per_second();
        self.accumulator += dt.max(0.0);

        let mut changed = false;
        while self.accumulator >= step_interval {
            self.accumulator -= step_interval;
            if self.current + 1 < self.steps.len() {
                self.current += 1;
                changed = true;
            } else {
                self.state = PlayerState::Finished;
                self.accumulator = 0.0;
                break;
            }
        }
        if self.current + 1 == self.steps.len() && self.is_playing() {
            self.state = PlayerState::Finished;
        }
        changed
    }
}

/// Agrupamento de um passo maior com seus subpassos finos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepGroup {
    /// Indice do passo principal (cabecalho) no vetor `steps`.
    pub header_index: usize,
    /// Indices dos subpassos finos pertencentes a este passo maior.
    pub substep_indices: Vec<usize>,
}

impl StepGroup {
    /// Retorna `(k, n)` onde `n` e o total de passos finos e `k` e o passo fino atual (`0..=n`).
    #[must_use]
    pub fn fine_progress(&self, current_step: usize) -> (usize, usize) {
        let n = self.substep_indices.len();
        if n == 0 {
            return (0, 0);
        }
        if current_step < self.substep_indices[0] {
            (0, n)
        } else if current_step >= self.substep_indices[n - 1] {
            (n, n)
        } else {
            let k = self
                .substep_indices
                .iter()
                .position(|&idx| idx == current_step)
                .map_or(0, |pos| pos + 1);
            (k, n)
        }
    }

    /// Indica se `current_step` corresponde ao cabecalho ou a algum subpasso deste grupo.
    #[must_use]
    pub fn contains_step(&self, current_step: usize) -> bool {
        current_step == self.header_index || self.substep_indices.contains(&current_step)
    }
}

/// Agrupa uma sequencia linear de [`TraceStep`] em passos maiores com seus subpassos finos.
#[must_use]
pub fn group_trace_steps(steps: &[TraceStep]) -> Vec<StepGroup> {
    let mut groups: Vec<(usize, StepGroup)> = Vec::new();
    for (idx, step) in steps.iter().enumerate() {
        if let Some((_, group)) = groups
            .last_mut()
            .filter(|(gid, _)| *gid == step.parent_group)
        {
            if step.is_substep {
                group.substep_indices.push(idx);
            }
        } else {
            groups.push((
                step.parent_group,
                StepGroup {
                    header_index: idx,
                    substep_indices: Vec::new(),
                },
            ));
        }
    }
    groups.into_iter().map(|(_, g)| g).collect()
}
