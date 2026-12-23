//! Painel lateral esquerdo: propriedades do grafo, tabela de algoritmos com
//! compatibilidade/icone de info e edicao dinamica de parametros.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, Vec2};

use crate::graph_core::NodeId;
use crate::graph_trace::{ParamSpec, TargetReq};
use crate::graph_visualizer::app::typography::{mono_small, section_header_text, subheader_text};
use crate::graph_visualizer::engine::{
    AlgorithmCatalog, Compatibility, ParamValue, RunParams, check_compatibility,
};
use crate::graph_visualizer::model::{CompiledGraph, GraphKind, GraphProperties};

/// Acoes solicitadas pelo painel de algoritmos.
#[derive(Default)]
pub struct AlgoPanelActions {
    pub algorithm_changed: Option<usize>,
    pub params_changed: bool,
    pub run_requested: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn draw_algo_panel(
    ctx: &egui::Context,
    kind: &GraphKind,
    props: &GraphProperties,
    compiled: &CompiledGraph,
    catalog: &AlgorithmCatalog,
    selected_idx: usize,
    params: &mut RunParams,
    last_summary: Option<(&str, bool)>,
) -> AlgoPanelActions {
    let mut actions = AlgoPanelActions::default();

    egui::SidePanel::left("algo_side_panel")
        .default_width(350.0)
        .min_width(290.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                collapsible_section(ui, "section_current_graph", "Grafo atual", true, |ui| {
                    ui.label(kind.summary());
                    ui.label(
                        mono_small(format!(
                            "|V| = {}  |E| = {}  Densidade = {:.2}",
                            props.node_count, props.edge_count, props.density
                        ))
                        .color(Color32::from_rgb(148, 163, 184)),
                    );
                    ui.small(format!(
                        "Conexo: {}  |  Aciclico: {}  |  Negativos: {}",
                        yes_no(props.is_weakly_connected),
                        yes_no(props.is_acyclic),
                        yes_no(props.has_negative_weights)
                    ));
                });

                ui.add_space(6.0);

                collapsible_section(ui, "section_algorithms", "Algoritmos", true, |ui| {
                    egui::Grid::new("algorithms_table")
                        .num_columns(3)
                        .striped(true)
                        .spacing([8.0, 4.0])
                        .min_col_width(18.0)
                        .show(ui, |ui| {
                            // Cabecalho: 1a coluna sem nome, 2a "Algoritmo", 3a "Autor"
                            ui.label("");
                            ui.strong("Algoritmo");
                            ui.strong("Autor");
                            ui.end_row();

                            for (idx, entry) in catalog.entries().iter().enumerate() {
                                let compat =
                                    check_compatibility(&entry.info.requirements, kind, props);
                                let selected = idx == selected_idx;
                                let runnable = compat.is_runnable();

                                // Coluna 1: icone de informacao
                                let info_resp = draw_info_icon(ui, &compat);
                                attach_instant_tooltip(&info_resp, &compat, entry.info.description);

                                // Coluna 2: nome do algoritmo
                                let algo_resp = if runnable {
                                    let resp = ui.selectable_label(selected, entry.info.name);
                                    if resp.clicked() && !selected {
                                        actions.algorithm_changed = Some(idx);
                                    }
                                    resp
                                } else {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(entry.info.name)
                                                .color(Color32::from_rgb(100, 116, 139)),
                                        )
                                        .sense(Sense::hover()),
                                    )
                                };
                                attach_instant_tooltip(&algo_resp, &compat, entry.info.description);

                                // Coluna 3: autor (somente nome, sem hyperlink)
                                let author_color = if runnable {
                                    Color32::from_rgb(148, 163, 184)
                                } else {
                                    Color32::from_rgb(71, 85, 105)
                                };
                                let author_resp = ui.add(
                                    egui::Label::new(
                                        mono_small(entry.info.author).color(author_color),
                                    )
                                    .sense(Sense::hover()),
                                );
                                attach_instant_tooltip(
                                    &author_resp,
                                    &compat,
                                    entry.info.description,
                                );

                                ui.end_row();
                            }
                        });
                });

                ui.add_space(6.0);

                if let Some(entry) = catalog.entries().get(selected_idx) {
                    let info = entry.info;
                    let compat = check_compatibility(&info.requirements, kind, props);

                    collapsible_section(ui, "section_selected_algo", info.name, true, |ui| {
                        ui.horizontal(|ui| {
                            ui.small("Autor:");
                            ui.hyperlink_to(
                                mono_small(format!("@{}", info.author)),
                                format!("https://github.com/{}", info.author),
                            );
                        });
                        ui.small(info.description);

                        match &compat {
                            Compatibility::Compatible => {}
                            Compatibility::Warning(reasons) => {
                                ui.add_space(4.0);
                                for reason in reasons {
                                    ui.colored_label(
                                        Color32::from_rgb(245, 158, 11),
                                        format!("Aviso: {reason}"),
                                    );
                                }
                            }
                            Compatibility::Incompatible(reasons) => {
                                ui.add_space(4.0);
                                ui.colored_label(
                                    Color32::from_rgb(239, 68, 68),
                                    "Indisponivel neste grafo:",
                                );
                                for reason in reasons {
                                    ui.colored_label(
                                        Color32::from_rgb(252, 165, 165),
                                        format!("• {reason}"),
                                    );
                                }
                            }
                        }

                        ui.add_space(6.0);
                        ui.label(subheader_text("Parametros"));

                        if info.requirements.needs_source {
                            let prev = params.source;
                            node_selector(
                                ui,
                                "Origem:",
                                "param_source",
                                compiled,
                                &mut params.source,
                                false,
                            );
                            if params.source != prev {
                                actions.params_changed = true;
                            }
                        }

                        match info.requirements.needs_target {
                            TargetReq::None => {}
                            TargetReq::Optional => {
                                let prev = params.target;
                                node_selector(
                                    ui,
                                    "Destino (opc.):",
                                    "param_target_opt",
                                    compiled,
                                    &mut params.target,
                                    true,
                                );
                                if params.target != prev {
                                    actions.params_changed = true;
                                }
                            }
                            TargetReq::Required => {
                                let prev = params.target;
                                node_selector(
                                    ui,
                                    "Destino:",
                                    "param_target_req",
                                    compiled,
                                    &mut params.target,
                                    false,
                                );
                                if params.target != prev {
                                    actions.params_changed = true;
                                }
                            }
                        }

                        for spec in info.params {
                            if draw_param_widget(ui, spec, params) {
                                actions.params_changed = true;
                            }
                        }

                        let distinct_ok =
                            !info.requirements.distinct_endpoints || params.source != params.target;
                        if !distinct_ok {
                            ui.colored_label(
                                Color32::from_rgb(239, 68, 68),
                                "Origem e destino devem ser diferentes.",
                            );
                        }

                        ui.add_space(10.0);
                        let can_run = compat.is_runnable() && distinct_ok;
                        let run_fill = if can_run {
                            Color32::from_rgb(16, 185, 129)
                        } else {
                            Color32::from_rgb(51, 65, 85)
                        };
                        let run_text_color = if can_run {
                            Color32::from_rgb(15, 23, 42)
                        } else {
                            Color32::from_rgb(148, 163, 184)
                        };
                        let run_button = egui::Button::new(
                            RichText::new("▶  Executar algoritmo")
                                .size(14.0)
                                .strong()
                                .color(run_text_color),
                        )
                        .fill(run_fill)
                        .corner_radius(CornerRadius::same(6))
                        .min_size(Vec2::new(ui.available_width(), 34.0));
                        if ui.add_enabled(can_run, run_button).clicked() {
                            actions.run_requested = true;
                        }

                        if let Some((summary, is_err)) = last_summary {
                            ui.add_space(6.0);
                            let color = if is_err {
                                Color32::from_rgb(239, 68, 68)
                            } else {
                                Color32::from_rgb(16, 185, 129)
                            };
                            ui.colored_label(color, summary);
                        }
                    });
                }
            });
        });

    actions
}

/// Faixa de cabecalho destacada e minimizavel para secoes da barra lateral.
fn collapsible_section(
    ui: &mut egui::Ui,
    id_salt: &str,
    title: &str,
    default_open: bool,
    add_body: impl FnOnce(&mut egui::Ui),
) {
    let id = ui.make_persistent_id(id_salt);
    let mut is_open = ui
        .ctx()
        .data_mut(|d| d.get_persisted::<bool>(id).unwrap_or(default_open));

    let banner = egui::Frame::NONE
        .fill(Color32::from_rgb(30, 41, 59))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let arrow = if is_open { "▾" } else { "▸" };
                ui.label(
                    RichText::new(arrow)
                        .size(15.0)
                        .strong()
                        .color(Color32::from_rgb(148, 163, 184)),
                );
                ui.label(section_header_text(title));
            });
        });

    let header_resp = ui.interact(banner.response.rect, id.with("toggle"), Sense::click());
    if header_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if header_resp.clicked() {
        is_open = !is_open;
        ui.ctx().data_mut(|d| d.insert_persisted(id, is_open));
    }

    if is_open {
        ui.add_space(4.0);
        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(4, 2))
            .show(ui, add_body);
    }
}

/// Desenha um icone circular "i" indicando que ha explicacoes disponiveis no hover.
fn draw_info_icon(ui: &mut egui::Ui, compat: &Compatibility) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let (bg, fg) = match compat {
        Compatibility::Compatible => (
            Color32::from_rgb(51, 65, 85),
            Color32::from_rgb(148, 163, 184),
        ),
        Compatibility::Warning(_) => (
            Color32::from_rgb(180, 83, 9),
            Color32::from_rgb(254, 243, 199),
        ),
        Compatibility::Incompatible(_) => (
            Color32::from_rgb(185, 28, 28),
            Color32::from_rgb(254, 226, 226),
        ),
    };

    let painter = ui.painter();
    painter.circle_filled(rect.center(), 7.5_f32, bg);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "i",
        FontId::proportional(11.0),
        fg,
    );
    response
}

/// Exibe instantaneamente no hover a explicacao ou todos os motivos de bloqueio.
fn attach_instant_tooltip(response: &egui::Response, compat: &Compatibility, description: &str) {
    if !response.hovered() {
        return;
    }

    egui::show_tooltip_at_pointer(
        &response.ctx,
        response.layer_id,
        response.id.with("instant_tip"),
        |ui| {
            ui.set_max_width(280.0);
            match compat {
                Compatibility::Compatible => {
                    ui.label(description);
                }
                Compatibility::Warning(reasons) => {
                    ui.colored_label(Color32::from_rgb(245, 158, 11), "Avisos:");
                    for reason in reasons {
                        ui.label(format!("• {reason}"));
                    }
                    ui.add_space(4.0);
                    ui.small(description);
                }
                Compatibility::Incompatible(reasons) => {
                    ui.colored_label(Color32::from_rgb(239, 68, 68), "Motivos do bloqueio:");
                    for reason in reasons {
                        ui.colored_label(Color32::from_rgb(252, 165, 165), format!("• {reason}"));
                    }
                }
            }
        },
    );
}

fn node_selector(
    ui: &mut egui::Ui,
    label: &str,
    id: &str,
    compiled: &CompiledGraph,
    value: &mut Option<NodeId>,
    allow_none: bool,
) {
    let selected_text = match *value {
        Some(id) => compiled
            .graph
            .node_weight(id)
            .cloned()
            .unwrap_or_else(|| format!("#{}", id.index())),
        None => String::from("(Todos)"),
    };

    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_salt(id)
                .selected_text(selected_text)
                .width(140.0)
                .show_ui(ui, |ui| {
                    if allow_none {
                        ui.selectable_value(value, None, "(Todos)");
                    }
                    for node in compiled.graph.nodes() {
                        let name = compiled
                            .graph
                            .node_weight(node)
                            .cloned()
                            .unwrap_or_else(|| format!("#{}", node.index()));
                        ui.selectable_value(value, Some(node), name);
                    }
                });
        });
    });
}

fn draw_param_widget(ui: &mut egui::Ui, spec: &ParamSpec, params: &mut RunParams) -> bool {
    let mut changed = false;
    match *spec {
        ParamSpec::Float {
            id,
            label,
            min,
            max,
            default,
        } => {
            let mut val = params.get_float(id, default);
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::DragValue::new(&mut val).speed(0.05).range(min..=max))
                        .changed()
                    {
                        params.values.insert(id.to_owned(), ParamValue::Float(val));
                        changed = true;
                    }
                });
            });
        }
        ParamSpec::Int {
            id,
            label,
            min,
            max,
            default,
        } => {
            let mut val = params.get_int(id, default);
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::DragValue::new(&mut val).range(min..=max))
                        .changed()
                    {
                        params.values.insert(id.to_owned(), ParamValue::Int(val));
                        changed = true;
                    }
                });
            });
        }
        ParamSpec::Bool { id, label, default } => {
            let mut val = params.get_bool(id, default);
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.checkbox(&mut val, "").changed() {
                        params.values.insert(id.to_owned(), ParamValue::Bool(val));
                        changed = true;
                    }
                });
            });
        }
        ParamSpec::Choice {
            id,
            label,
            options,
            default,
        } => {
            let mut val = params.get_choice(id, default);
            let current = options.get(val).copied().unwrap_or("-");
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt(id)
                        .selected_text(current)
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for (i, &opt) in options.iter().enumerate() {
                                if ui.selectable_value(&mut val, i, opt).clicked() {
                                    params.values.insert(id.to_owned(), ParamValue::Choice(val));
                                    changed = true;
                                }
                            }
                        });
                });
            });
        }
        ParamSpec::Seed { id, label } => {
            let seed = params.get_seed(id);
            let mut fixed = seed.is_some();
            let mut val = seed.unwrap_or(42);
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if fixed && ui.add(egui::DragValue::new(&mut val)).changed() {
                        params
                            .values
                            .insert(id.to_owned(), ParamValue::Seed(Some(val)));
                        changed = true;
                    }
                    if ui.checkbox(&mut fixed, "").changed() {
                        params.values.insert(
                            id.to_owned(),
                            ParamValue::Seed(if fixed { Some(val) } else { None }),
                        );
                        changed = true;
                    }
                });
            });
        }
    }
    changed
}

const fn yes_no(b: bool) -> &'static str {
    if b { "Sim" } else { "Nao" }
}
