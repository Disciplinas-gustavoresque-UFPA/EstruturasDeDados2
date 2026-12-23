//! Painel lateral esquerdo: propriedades do grafo, selecao de algoritmos com
//! compatibilidade e edicao dinamica de parametros.

use eframe::egui::{self, Color32};

use crate::graph_core::NodeId;
use crate::graph_trace::{ParamSpec, TargetReq};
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
        .default_width(290.0)
        .min_width(250.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Grafo atual");
                ui.label(kind.summary());
                ui.small(format!(
                    "|V| = {}  |E| = {}  Densidade = {:.2}",
                    props.node_count, props.edge_count, props.density
                ));
                ui.small(format!(
                    "Conexo: {}  |  Aciclico: {}  |  Negativos: {}",
                    yes_no(props.is_weakly_connected),
                    yes_no(props.is_acyclic),
                    yes_no(props.has_negative_weights)
                ));

                ui.separator();
                ui.heading("Algoritmos");

                for (idx, entry) in catalog.entries().iter().enumerate() {
                    let compat = check_compatibility(&entry.info.requirements, kind, props);
                    let selected = idx == selected_idx;

                    let response = ui.add_enabled_ui(compat.is_runnable(), |ui| {
                        let text = match &compat {
                            Compatibility::Compatible => entry.info.name.to_owned(),
                            Compatibility::Warning(_) => format!("⚠ {}", entry.info.name),
                            Compatibility::Incompatible(_) => entry.info.name.to_owned(),
                        };
                        ui.selectable_label(selected, text)
                    });

                    if let Some(msg) = compat.message() {
                        response
                            .inner
                            .clone()
                            .on_hover_text(msg)
                            .on_disabled_hover_text(msg);
                    } else {
                        response.inner.clone().on_hover_text(entry.info.description);
                    }

                    if compat.is_runnable() && response.inner.clicked() && !selected {
                        actions.algorithm_changed = Some(idx);
                    }
                }

                ui.separator();

                if let Some(entry) = catalog.entries().get(selected_idx) {
                    let info = entry.info;
                    let compat = check_compatibility(&info.requirements, kind, props);

                    ui.strong(info.name);
                    ui.horizontal(|ui| {
                        ui.small("Autor:");
                        ui.hyperlink_to(
                            format!("@{}", info.author),
                            format!("https://github.com/{}", info.author),
                        );
                    });
                    ui.small(info.description);

                    match &compat {
                        Compatibility::Compatible => {}
                        Compatibility::Warning(msg) => {
                            ui.colored_label(
                                Color32::from_rgb(245, 158, 11),
                                format!("Aviso: {msg}"),
                            );
                        }
                        Compatibility::Incompatible(msg) => {
                            ui.colored_label(
                                Color32::from_rgb(239, 68, 68),
                                format!("Incompativel: {msg}"),
                            );
                        }
                    }

                    ui.add_space(6.0);
                    ui.strong("Parametros");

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

                    ui.add_space(8.0);
                    let can_run = compat.is_runnable() && distinct_ok;
                    if ui
                        .add_enabled(can_run, egui::Button::new("Executar algoritmo"))
                        .clicked()
                    {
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
                }
            });
        });

    actions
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
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected_text)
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
                if ui
                    .add(egui::DragValue::new(&mut val).speed(0.05).range(min..=max))
                    .changed()
                {
                    params.values.insert(id.to_owned(), ParamValue::Float(val));
                    changed = true;
                }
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
                if ui
                    .add(egui::DragValue::new(&mut val).range(min..=max))
                    .changed()
                {
                    params.values.insert(id.to_owned(), ParamValue::Int(val));
                    changed = true;
                }
            });
        }
        ParamSpec::Bool { id, label, default } => {
            let mut val = params.get_bool(id, default);
            if ui.checkbox(&mut val, label).changed() {
                params.values.insert(id.to_owned(), ParamValue::Bool(val));
                changed = true;
            }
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
                egui::ComboBox::from_id_salt(id)
                    .selected_text(current)
                    .show_ui(ui, |ui| {
                        for (i, &opt) in options.iter().enumerate() {
                            if ui.selectable_value(&mut val, i, opt).clicked() {
                                params.values.insert(id.to_owned(), ParamValue::Choice(val));
                                changed = true;
                            }
                        }
                    });
            });
        }
        ParamSpec::Seed { id, label } => {
            let seed = params.get_seed(id);
            let mut fixed = seed.is_some();
            let mut val = seed.unwrap_or(42);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut fixed, label).changed() {
                    params.values.insert(
                        id.to_owned(),
                        ParamValue::Seed(if fixed { Some(val) } else { None }),
                    );
                    changed = true;
                }
                if fixed && ui.add(egui::DragValue::new(&mut val)).changed() {
                    params
                        .values
                        .insert(id.to_owned(), ParamValue::Seed(Some(val)));
                    changed = true;
                }
            });
        }
    }
    changed
}

const fn yes_no(b: bool) -> &'static str {
    if b { "Sim" } else { "Nao" }
}
