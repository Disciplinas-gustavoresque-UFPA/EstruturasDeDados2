//! Painel lateral direito: inspetor generico de passos, fronteira, valores
//! dos vertices e matriz de distancias.

use eframe::egui;

use crate::graph_visualizer::engine::{InspectorState, TracePlayer};
use crate::graph_visualizer::model::CompiledGraph;

/// Desenha o inspetor e retorna `Some(step_idx)` se o usuario clicou em um passo.
pub fn draw_inspector_panel(
    ctx: &egui::Context,
    compiled: &CompiledGraph,
    player: &TracePlayer,
    inspector: &InspectorState,
) -> Option<usize> {
    if !player.is_active() {
        return None;
    }

    let mut jump_to = None;

    egui::SidePanel::right("inspector_side_panel")
        .default_width(270.0)
        .min_width(220.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Inspetor");

                if !inspector.step_label.is_empty() {
                    ui.strong(&inspector.step_label);
                }
                if let Some((name, idx)) = &inspector.phase {
                    ui.label(format!("Fase: {name} #{idx}"));
                }

                if !inspector.frontier.is_empty() {
                    ui.separator();
                    ui.strong("Fronteira (fila / heap)");
                    let items: Vec<String> = inspector
                        .frontier
                        .iter()
                        .map(|&(node, prio)| {
                            let label = compiled
                                .graph
                                .node_weight(node)
                                .cloned()
                                .unwrap_or_else(|| node.index().to_string());
                            match prio {
                                Some(p) => format!("{label} ({p:.1})"),
                                None => label,
                            }
                        })
                        .collect();
                    ui.label(items.join(" -> "));
                }

                let has_values = inspector.node_values.iter().any(|m| !m.is_empty());
                if has_values {
                    ui.separator();
                    ui.strong("Valores por vertice");
                    egui::Grid::new("node_values_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("Vertice");
                            ui.strong("Valores");
                            ui.end_row();
                            for (idx, map) in inspector.node_values.iter().enumerate() {
                                if map.is_empty() {
                                    continue;
                                }
                                let name = compiled
                                    .graph
                                    .node_weight(compiled.graph.nodes().nth(idx).unwrap())
                                    .cloned()
                                    .unwrap_or_else(|| idx.to_string());
                                let vals: Vec<String> =
                                    map.iter().map(|(k, v)| format!("{k}={v:.2}")).collect();
                                ui.label(name);
                                ui.label(vals.join(", "));
                                ui.end_row();
                            }
                        });
                }

                if !inspector.matrix_cells.is_empty() && compiled.graph.node_count() <= 12 {
                    ui.separator();
                    ui.strong("Matriz de distancias");
                    let n = compiled.graph.node_count();
                    egui::Grid::new("fw_matrix_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label("");
                            for j in 0..n {
                                let name = compiled
                                    .graph
                                    .node_weight(compiled.graph.nodes().nth(j).unwrap())
                                    .cloned()
                                    .unwrap_or_else(|| j.to_string());
                                ui.strong(name);
                            }
                            ui.end_row();
                            for i in 0..n {
                                let row_name = compiled
                                    .graph
                                    .node_weight(compiled.graph.nodes().nth(i).unwrap())
                                    .cloned()
                                    .unwrap_or_else(|| i.to_string());
                                ui.strong(row_name);
                                for j in 0..n {
                                    let cell = inspector
                                        .matrix_cells
                                        .get(&(i, j))
                                        .map_or_else(|| String::from("inf"), |v| format!("{v:.1}"));
                                    ui.label(cell);
                                }
                                ui.end_row();
                            }
                        });
                }

                if !inspector.notes.is_empty() {
                    ui.separator();
                    ui.strong("Observacoes");
                    for note in &inspector.notes {
                        ui.small(note);
                    }
                }

                ui.separator();
                ui.strong(format!("Passos ({})", player.step_count()));
                let cur = player.current_step().unwrap_or(0);
                for (i, step) in player.steps().iter().enumerate() {
                    if ui
                        .selectable_label(i == cur, format!("{}. {}", i + 1, step.label))
                        .clicked()
                    {
                        jump_to = Some(i);
                    }
                }
            });
        });

    jump_to
}
