//! Painel lateral direito: inspetor generico de passos, fronteira, valores
//! dos vertices e matriz de distancias.

use eframe::egui::{self, Color32};

use crate::graph_core::NodeId;
use crate::graph_visualizer::app::typography::{mono_small, mono_text, subheader_text};
use crate::graph_visualizer::engine::{
    InspectorState, TracePlayer, format_compact_number, group_trace_steps,
};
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

                if inspector.has_negative_cycle {
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(239, 68, 68, 35))
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                        .corner_radius(6)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.colored_label(
                                Color32::from_rgb(252, 165, 165),
                                "Ciclo negativo alcancavel detectado!",
                            );
                        });
                    ui.add_space(4.0);
                }

                if !inspector.step_label.is_empty() {
                    ui.strong(&inspector.step_label);
                }
                if let Some((name, idx)) = &inspector.phase {
                    ui.label(mono_text(format!("Fase: {name} #{idx}")));
                }

                if !inspector.frontier.is_empty() {
                    ui.separator();
                    ui.label(subheader_text("Fronteira (fila / heap)"));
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
                                Some(p) => format!("{label}({})", format_compact_number(p)),
                                None => label,
                            }
                        })
                        .collect();
                    ui.label(mono_small(items.join(" -> ")));
                }

                let has_values = inspector.node_values.iter().any(|m| !m.is_empty());
                if has_values {
                    ui.separator();
                    ui.label(subheader_text("Valores por vertice"));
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
                                    .node_weight(NodeId::new(idx))
                                    .cloned()
                                    .unwrap_or_else(|| idx.to_string());
                                let vals: Vec<String> = map
                                    .iter()
                                    .map(|(k, &v)| format!("{k}={}", format_compact_number(v)))
                                    .collect();
                                ui.label(mono_small(name));
                                ui.label(mono_small(vals.join(", ")));
                                ui.end_row();
                            }
                        });
                }

                if !inspector.matrix_cells.is_empty() && compiled.graph.node_count() <= 12 {
                    ui.separator();
                    ui.label(subheader_text("Matriz de distancias"));
                    let n = compiled.graph.node_count();
                    egui::Grid::new("fw_matrix_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label("");
                            for j in 0..n {
                                let name = compiled
                                    .graph
                                    .node_weight(NodeId::new(j))
                                    .cloned()
                                    .unwrap_or_else(|| j.to_string());
                                ui.label(mono_small(name).strong());
                            }
                            ui.end_row();
                            for i in 0..n {
                                let row_name = compiled
                                    .graph
                                    .node_weight(NodeId::new(i))
                                    .cloned()
                                    .unwrap_or_else(|| i.to_string());
                                ui.label(mono_small(row_name).strong());
                                for j in 0..n {
                                    let cell = inspector.matrix_cells.get(&(i, j)).map_or_else(
                                        || String::from("inf"),
                                        |&v| format_compact_number(v),
                                    );
                                    ui.label(mono_small(cell));
                                }
                                ui.end_row();
                            }
                        });
                }

                if !inspector.notes.is_empty() {
                    ui.separator();
                    ui.label(subheader_text("Observacoes"));
                    for note in &inspector.notes {
                        ui.small(note);
                    }
                }

                ui.separator();
                let steps = player.steps();
                let groups = group_trace_steps(steps);
                ui.label(subheader_text(format!("Passos ({})", groups.len())));
                let cur = player.current_step().unwrap_or(0);

                for (group_num, group) in groups.iter().enumerate() {
                    let header = &steps[group.header_index];
                    if group.substep_indices.is_empty() {
                        if ui
                            .selectable_label(
                                cur == group.header_index,
                                format!("{}. {}", group_num + 1, header.label),
                            )
                            .clicked()
                        {
                            jump_to = Some(group.header_index);
                        }
                    } else {
                        let (k, n) = group.fine_progress(cur);
                        let active_group = group.contains_step(cur);
                        let id = ui.make_persistent_id(("inspector_step_group", group_num));
                        let state =
                            egui::collapsing_header::CollapsingState::load_with_default_open(
                                ui.ctx(),
                                id,
                                false,
                            );
                        let header_label = format!("{}. {} ({k}/{n})", group_num + 1, header.label);
                        state
                            .show_header(ui, |ui| {
                                if ui.selectable_label(active_group, header_label).clicked() {
                                    jump_to = Some(group.header_index);
                                }
                            })
                            .body(|ui| {
                                for (sub_pos, &sub_idx) in group.substep_indices.iter().enumerate()
                                {
                                    let sub = &steps[sub_idx];
                                    if ui
                                        .selectable_label(
                                            cur == sub_idx,
                                            format!(
                                                "{}.{} {}",
                                                group_num + 1,
                                                sub_pos + 1,
                                                sub.label
                                            ),
                                        )
                                        .clicked()
                                    {
                                        jump_to = Some(sub_idx);
                                    }
                                }
                            });
                    }
                }
            });
        });

    jump_to
}
