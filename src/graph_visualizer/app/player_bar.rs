//! Barra flutuante de reproducao passo a passo na parte inferior do canvas.

use eframe::egui::{self, Align2, Color32, CornerRadius, Margin, Pos2, Rect, Shadow, Stroke};

use crate::graph_visualizer::app::typography::mono_text;
use crate::graph_visualizer::engine::{PlaybackSpeed, TracePlayer};

/// Desenha a barra flutuante centralizada na base de `canvas_rect`.
/// Retorna `true` se o passo atual mudou ou se a execucao foi encerrada.
pub fn draw_floating_player_bar(
    ctx: &egui::Context,
    canvas_rect: Rect,
    player: &mut TracePlayer,
) -> bool {
    let mut changed = false;
    let anchor_pos = Pos2::new(canvas_rect.center().x, canvas_rect.bottom() - 14.0);

    egui::Area::new(egui::Id::new("floating_player_bar"))
        .fixed_pos(anchor_pos)
        .pivot(Align2::CENTER_BOTTOM)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let max_w = (canvas_rect.width() - 28.0).max(260.0);
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(15, 23, 42, 235))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 8))
                .shadow(Shadow {
                    offset: [0, 4],
                    blur: 14,
                    spread: 0,
                    color: Color32::from_black_alpha(120),
                })
                .show(ui, |ui| {
                    ui.set_max_width(max_w);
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
                            if ui.button("Sair").clicked() {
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
                                            .text(mono_text(format!(
                                                "Passo {}/{}",
                                                cur + 1,
                                                step_count
                                            ))),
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
        });

    changed
}
