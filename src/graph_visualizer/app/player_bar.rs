//! Barra inferior de reproducao passo a passo e selecao de velocidade.

use eframe::egui;

use crate::graph_visualizer::app::typography::mono_text;
use crate::graph_visualizer::engine::{PlaybackSpeed, TracePlayer};

/// Desenha a barra do player e retorna `true` se o passo atual mudou ou foi limpo.
pub fn draw_player_bar(ctx: &egui::Context, player: &mut TracePlayer) -> bool {
    let mut changed = false;

    egui::TopBottomPanel::bottom("player_bottom_bar").show(ctx, |ui| {
        ui.horizontal_wrapped(|ui| {
            let active = player.is_active();
            let step_count = player.step_count();

            ui.add_enabled_ui(active, |ui| {
                if ui.button("|< Reiniciar").clicked() {
                    player.reset();
                    changed = true;
                }
                if ui.button("< Passo").clicked() && player.step_backward() {
                    changed = true;
                }
                let play_label = if player.is_playing() {
                    "Pausar"
                } else {
                    "Reproduzir"
                };
                if ui.button(play_label).clicked() {
                    player.toggle_play();
                }
                if ui.button("Passo >").clicked() && player.step_forward() {
                    changed = true;
                }
                if ui.button("Sair da execucao").clicked() {
                    player.clear();
                    changed = true;
                }
            });

            ui.separator();
            ui.label("Velocidade:");
            for &spd in PlaybackSpeed::ALL {
                if ui
                    .selectable_label(player.speed() == spd, spd.label())
                    .clicked()
                {
                    player.set_speed(spd);
                }
            }

            if let Some(cur) = player.current_step() {
                ui.separator();
                let mut pos = cur;
                let max_idx = step_count.saturating_sub(1);
                if max_idx > 0
                    && ui
                        .add(
                            egui::Slider::new(&mut pos, 0..=max_idx)
                                .show_value(false)
                                .text(mono_text(format!("Passo {}/{}", cur + 1, step_count))),
                        )
                        .changed()
                {
                    player.seek(pos);
                    changed = true;
                } else if max_idx == 0 {
                    ui.label(mono_text("Passo 1/1"));
                }
            } else {
                ui.separator();
                ui.weak("Edite o grafo e clique em 'Executar algoritmo'.");
            }
        });
    });

    changed
}
