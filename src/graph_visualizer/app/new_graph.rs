//! Dialogo "Novo grafo" para escolher tipo, ponderacao e modelo inicial.

use eframe::egui;

use crate::graph_core::Direction;
use crate::graph_visualizer::app::typography::subheader_text;
use crate::graph_visualizer::model::{
    EditableGraph, GeneratorConfig, GraphKind, GraphPreset, Weighting, generate_graph,
};

/// Estado interno do dialogo "Novo grafo".
#[derive(Clone, Debug)]
pub struct NewGraphDialog {
    pub open: bool,
    pub direction: Direction,
    pub weighting: Weighting,
    pub config: GeneratorConfig,
}

impl Default for NewGraphDialog {
    fn default() -> Self {
        Self {
            open: false,
            direction: Direction::Undirected,
            weighting: Weighting::NonNegative,
            config: GeneratorConfig::default(),
        }
    }
}

impl NewGraphDialog {
    /// Renderiza o dialogo modal e retorna `Some(EditableGraph)` quando confirmado.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<EditableGraph> {
        if !self.open {
            return None;
        }

        let mut created = None;
        let mut should_close = false;

        egui::Window::new("Novo grafo")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_min_width(380.0);

                ui.label(subheader_text("1. Ponderacao"));
                for &w in &[
                    Weighting::Unweighted,
                    Weighting::NonNegative,
                    Weighting::Signed,
                    Weighting::FlowCapacity,
                ] {
                    if ui.radio_value(&mut self.weighting, w, w.label()).clicked()
                        && w == Weighting::FlowCapacity
                    {
                        self.direction = Direction::Directed;
                    }
                }

                ui.add_space(6.0);
                ui.label(subheader_text("2. Orientacao"));
                let lock_directed = self.weighting == Weighting::FlowCapacity;
                ui.add_enabled_ui(!lock_directed, |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.direction, Direction::Undirected, "Nao orientado");
                        ui.radio_value(&mut self.direction, Direction::Directed, "Orientado");
                    });
                });
                if lock_directed {
                    ui.small("Redes de fluxo exigem grafo orientado.");
                }

                ui.add_space(6.0);
                ui.label(subheader_text("3. Estrutura"));
                ui.horizontal(|ui| {
                    let mut simple = true;
                    ui.checkbox(&mut simple, "Grafo simples");
                    ui.add_enabled_ui(false, |ui| {
                        let mut multi = false;
                        ui.checkbox(&mut multi, "Multigrafo / Pseudografo")
                            .on_disabled_hover_text(
                                "Indisponivel: graph_core suporta apenas grafos simples (sem lacos ou arestas paralelas).",
                            );
                    });
                });

                ui.add_space(6.0);
                ui.label(subheader_text("4. Modelo inicial"));
                let is_directed =
                    self.direction == Direction::Directed || self.weighting == Weighting::FlowCapacity;
                if self.config.preset.requires_directed() && !is_directed {
                    self.config.preset = GraphPreset::Empty;
                }

                egui::ComboBox::from_id_salt("new_graph_preset")
                    .selected_text(self.config.preset.label())
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for &preset in GraphPreset::ALL {
                            let enabled = !preset.requires_directed() || is_directed;
                            ui.add_enabled_ui(enabled, |ui| {
                                ui.selectable_value(
                                    &mut self.config.preset,
                                    preset,
                                    preset.label(),
                                );
                            });
                        }
                    });

                match self.config.preset {
                    GraphPreset::Empty | GraphPreset::DemoSample => {}
                    GraphPreset::Grid | GraphPreset::Bipartite => {
                        ui.horizontal(|ui| {
                            ui.label("m:");
                            ui.add(egui::DragValue::new(&mut self.config.m).range(1..=10));
                            ui.label("n:");
                            ui.add(egui::DragValue::new(&mut self.config.n).range(1..=10));
                        });
                    }
                    GraphPreset::RandomGnp | GraphPreset::RandomDag => {
                        ui.horizontal(|ui| {
                            ui.label("Vertices (n):");
                            ui.add(egui::DragValue::new(&mut self.config.n).range(2..=40));
                            ui.label("Prob. p:");
                            ui.add(
                                egui::DragValue::new(&mut self.config.edge_prob)
                                    .speed(0.02)
                                    .range(0.05..=1.0),
                            );
                        });
                    }
                    _ => {
                        ui.horizontal(|ui| {
                            ui.label("Vertices (n):");
                            ui.add(egui::DragValue::new(&mut self.config.n).range(2..=40));
                        });
                    }
                }

                if !matches!(
                    self.config.preset,
                    GraphPreset::Empty | GraphPreset::DemoSample
                ) && self.weighting != Weighting::Unweighted
                {
                    let min_allowed = if self.weighting == Weighting::Signed {
                        -20.0
                    } else {
                        1.0
                    };
                    if self.config.min_weight < min_allowed {
                        self.config.min_weight = min_allowed;
                    }
                    ui.horizontal(|ui| {
                        ui.label("Peso min:");
                        ui.add(
                            egui::DragValue::new(&mut self.config.min_weight)
                                .range(min_allowed..=100.0),
                        );
                        ui.label("max:");
                        ui.add(
                            egui::DragValue::new(&mut self.config.max_weight)
                                .range(self.config.min_weight..=200.0),
                        );
                        ui.label("Seed:");
                        ui.add(egui::DragValue::new(&mut self.config.seed));
                    });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Criar grafo").clicked() {
                        let kind = GraphKind::new(self.direction, self.weighting);
                        created = Some(generate_graph(kind, &self.config));
                        should_close = true;
                    }
                    if ui.button("Cancelar").clicked() {
                        should_close = true;
                    }
                });
            });

        if should_close {
            self.open = false;
        }
        created
    }
}
