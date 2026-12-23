//! Aplicativo interativo `eframe` para criacao de grafos e execucao passo a
//! passo de algoritmos.

pub mod algo_panel;
pub mod canvas;
pub mod inspector;
pub mod new_graph;
pub mod player_bar;

use eframe::egui::{self, Color32, Sense};

use crate::graph_core::{Direction, NodeId};
use crate::graph_visualizer::app::algo_panel::draw_algo_panel;
use crate::graph_visualizer::app::canvas::{
    CameraState, CanvasRenderOptions, draw_compiled_graph, hit_test_edge, hit_test_node, to_egui,
};
use crate::graph_visualizer::app::inspector::draw_inspector_panel;
use crate::graph_visualizer::app::new_graph::NewGraphDialog;
use crate::graph_visualizer::app::player_bar::draw_player_bar;
use crate::graph_visualizer::engine::{
    AlgorithmCatalog, InspectorState, RunParams, TracePlayer, apply_steps_up_to,
};
use crate::graph_visualizer::layout::{Layout, compute_positions};
use crate::graph_visualizer::model::{
    CompiledGraph, EdgeKey, EditableGraph, GeneratorConfig, GraphKind, GraphProperties, NodeKey,
    Weighting, generate_graph,
};
use crate::graph_visualizer::style::{Color, GraphStyle};

/// Abre a janela do aplicativo interativo de grafos.
pub fn run_interactive_app() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Graph Visualizer - Estruturas de Dados 2",
        options,
        Box::new(|_cc| Ok(Box::new(InteractiveGraphApp::new()))),
    )
    .map_err(|err| err.to_string())
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum EditorTool {
    Move,
    AddNode,
    AddEdge,
    Delete,
    Edit,
}

impl EditorTool {
    const ALL: &'static [Self] = &[
        Self::Move,
        Self::AddNode,
        Self::AddEdge,
        Self::Delete,
        Self::Edit,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Move => "Mover",
            Self::AddNode => "+ Vertice",
            Self::AddEdge => "+ Aresta",
            Self::Delete => "Remover",
            Self::Edit => "Editar",
        }
    }
}

enum EditTarget {
    Node(NodeKey, String),
    Edge(EdgeKey, String),
}

struct InteractiveGraphApp {
    editable: EditableGraph,
    compiled: CompiledGraph,
    props: GraphProperties,
    style: GraphStyle,
    camera: CameraState,
    tool: EditorTool,
    edge_start: Option<NodeId>,
    dragged_node: Option<NodeKey>,
    edit_target: Option<EditTarget>,
    new_dialog: NewGraphDialog,
    catalog: AlgorithmCatalog,
    selected_algo: usize,
    params: RunParams,
    player: TracePlayer,
    inspector: InspectorState,
    last_summary: Option<(String, bool)>,
    edit_feedback: Option<String>,
    show_node_labels: bool,
    show_edge_labels: bool,
    elapsed: f32,
}

impl InteractiveGraphApp {
    fn new() -> Self {
        let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
        let editable = generate_graph(kind, &GeneratorConfig::default());
        let compiled = CompiledGraph::compile(&editable);
        let props = GraphProperties::analyze_compiled(&compiled.graph);
        let style = GraphStyle::for_graph(&compiled.graph);
        let catalog = AlgorithmCatalog::builtin();
        let params = catalog
            .entries()
            .first()
            .map(|e| RunParams::from_info(e.info, compiled.graph.node_count()))
            .unwrap_or_default();

        Self {
            editable,
            compiled,
            props,
            style,
            camera: CameraState::default(),
            tool: EditorTool::Move,
            edge_start: None,
            dragged_node: None,
            edit_target: None,
            new_dialog: NewGraphDialog::default(),
            catalog,
            selected_algo: 0,
            params,
            player: TracePlayer::new(),
            inspector: InspectorState::default(),
            last_summary: None,
            edit_feedback: None,
            show_node_labels: true,
            show_edge_labels: kind.weighting.show_weights_by_default(),
            elapsed: 0.0,
        }
    }

    fn rebuild_compiled(&mut self, invalidate_trace: bool) {
        self.compiled = CompiledGraph::compile(&self.editable);
        self.props = GraphProperties::analyze_compiled(&self.compiled.graph);
        if let Some(entry) = self.catalog.entries().get(self.selected_algo) {
            self.params
                .clamp_to_node_count(entry.info, self.compiled.graph.node_count());
        }
        if invalidate_trace {
            self.invalidate_trace();
        }
    }

    fn invalidate_trace(&mut self) {
        self.player.clear();
        self.inspector = InspectorState::default();
        self.last_summary = None;
        self.style = GraphStyle::for_graph(&self.compiled.graph);
    }

    fn sync_visual_to_step(&mut self) {
        self.style = GraphStyle::for_graph(&self.compiled.graph);
        if let Some(step_idx) = self.player.current_step() {
            self.inspector = apply_steps_up_to(
                &self.compiled.graph,
                self.player.steps(),
                step_idx,
                &mut self.style,
            );
        } else {
            self.inspector = InspectorState::default();
        }
    }

    fn replace_graph(&mut self, graph: EditableGraph) {
        self.show_edge_labels = graph.kind().weighting.show_weights_by_default();
        self.editable = graph;
        self.edge_start = None;
        self.dragged_node = None;
        self.edit_target = None;
        self.edit_feedback = None;
        self.camera.reset();
        self.rebuild_compiled(true);
    }

    fn run_selected_algorithm(&mut self) {
        let Some(entry) = self.catalog.entries().get(self.selected_algo) else {
            return;
        };
        let outcome = (entry.runner)(&self.compiled.graph, &self.compiled.positions, &self.params);
        self.last_summary = Some((outcome.summary, outcome.is_error));
        self.player.load(outcome.steps);
        self.sync_visual_to_step();
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("interactive_top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Novo grafo...").clicked() {
                    self.new_dialog.open = true;
                }
                ui.separator();

                let locked = self.player.is_active();
                for &t in EditorTool::ALL {
                    let enabled = !locked || t == EditorTool::Move;
                    ui.add_enabled_ui(enabled, |ui| {
                        if ui.selectable_label(self.tool == t, t.label()).clicked() {
                            self.tool = t;
                            self.edge_start = None;
                        }
                    });
                }
                if locked {
                    self.tool = EditorTool::Move;
                    self.edge_start = None;
                }

                ui.separator();
                ui.menu_button("Layout", |ui| {
                    if ui.button("Forca (Fruchterman-Reingold)").clicked() {
                        let pos = compute_positions(
                            &self.compiled.graph,
                            &Layout::ForceDirected { iterations: 180 },
                        );
                        self.editable.apply_positions(&pos);
                        self.rebuild_compiled(false);
                        ui.close_menu();
                    }
                    if ui.button("Circular").clicked() {
                        let pos = compute_positions(&self.compiled.graph, &Layout::Circular);
                        self.editable.apply_positions(&pos);
                        self.rebuild_compiled(false);
                        ui.close_menu();
                    }
                    if ui.button("Grade").clicked() {
                        let pos = compute_positions(&self.compiled.graph, &Layout::Grid);
                        self.editable.apply_positions(&pos);
                        self.rebuild_compiled(false);
                        ui.close_menu();
                    }
                });

                ui.add_enabled_ui(!locked, |ui| {
                    if ui.button("Limpar").clicked() {
                        self.editable.clear();
                        self.rebuild_compiled(true);
                    }
                });

                ui.separator();
                ui.checkbox(&mut self.show_node_labels, "Rotulos");
                ui.checkbox(&mut self.show_edge_labels, "Pesos");
                if ui.button("Resetar vista").clicked() {
                    self.camera.reset();
                }

                if let Some(msg) = &self.edit_feedback {
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(245, 158, 11), msg);
                }
            });
        });
    }

    fn handle_canvas(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.camera.handle_scroll_zoom(ui, rect, &response);

        // Arraste (mover vertice ou pan)
        if response.drag_started()
            && self.tool == EditorTool::Move
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(node_id) =
                hit_test_node(&self.compiled, &self.style, &self.camera, rect, pos)
        {
            self.dragged_node = self.compiled.node_key(node_id);
        }

        if response.dragged() {
            if let Some(key) = self.dragged_node {
                if let Some(pos) = response.interact_pointer_pos() {
                    let world = self.camera.screen_to_world(pos, rect);
                    if let Some(node) = self.editable.node_mut(key) {
                        node.pos = world;
                    }
                    if let Some(id) = self.compiled.node_id(key) {
                        self.compiled.positions[id.index()] = world;
                    }
                }
            } else if self.tool == EditorTool::Move {
                self.camera.offset += response.drag_delta();
            }
        }

        if response.drag_stopped() {
            self.dragged_node = None;
        }

        // Cliques das ferramentas de edicao
        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            self.edit_feedback = None;
            match self.tool {
                EditorTool::Move => {}
                EditorTool::AddNode => {
                    let world = self.camera.screen_to_world(pos, rect);
                    self.editable.add_node_auto(world);
                    self.rebuild_compiled(true);
                }
                EditorTool::AddEdge => {
                    if let Some(hit) =
                        hit_test_node(&self.compiled, &self.style, &self.camera, rect, pos)
                    {
                        if let Some(start) = self.edge_start.take() {
                            if let (Some(u), Some(v)) =
                                (self.compiled.node_key(start), self.compiled.node_key(hit))
                            {
                                let w = self.editable.kind().weighting.default_edge_weight();
                                match self.editable.add_edge(u, v, w) {
                                    Ok(_) => self.rebuild_compiled(true),
                                    Err(err) => self.edit_feedback = Some(err.to_string()),
                                }
                            }
                        } else {
                            self.edge_start = Some(hit);
                        }
                    } else {
                        self.edge_start = None;
                    }
                }
                EditorTool::Delete => {
                    if let Some(node_id) =
                        hit_test_node(&self.compiled, &self.style, &self.camera, rect, pos)
                    {
                        if let Some(key) = self.compiled.node_key(node_id) {
                            let _ = self.editable.remove_node(key);
                            self.rebuild_compiled(true);
                        }
                    } else if let Some(edge_id) =
                        hit_test_edge(&self.compiled, &self.camera, rect, pos)
                        && let Some(key) = self.compiled.edge_key(edge_id)
                    {
                        let _ = self.editable.remove_edge(key);
                        self.rebuild_compiled(true);
                    }
                }
                EditorTool::Edit => {
                    if let Some(node_id) =
                        hit_test_node(&self.compiled, &self.style, &self.camera, rect, pos)
                    {
                        if let Some(key) = self.compiled.node_key(node_id)
                            && let Some(node) = self.editable.node(key)
                        {
                            self.edit_target = Some(EditTarget::Node(key, node.label.clone()));
                        }
                    } else if let Some(edge_id) =
                        hit_test_edge(&self.compiled, &self.camera, rect, pos)
                        && let Some(key) = self.compiled.edge_key(edge_id)
                        && let Some(edge) = self.editable.edge(key)
                    {
                        self.edit_target = Some(EditTarget::Edge(key, edge.weight.to_string()));
                    }
                }
            }
        }

        let preview = self
            .edge_start
            .and_then(|from| response.hover_pos().map(|p| (from, p)));

        let painter = ui.painter_at(rect);
        draw_compiled_graph(
            &painter,
            rect,
            &self.compiled,
            &self.style,
            &self.camera,
            CanvasRenderOptions {
                show_node_labels: self.show_node_labels,
                show_edge_labels: self.show_edge_labels,
                elapsed: self.elapsed,
            },
            preview,
        );
    }

    fn draw_edit_popup(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut apply_node: Option<(NodeKey, String)> = None;
        let mut apply_edge: Option<(EdgeKey, f64)> = None;
        let mut error_msg: Option<String> = None;

        if let Some(target) = self.edit_target.as_mut() {
            egui::Window::new("Editar elemento")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| match target {
                    EditTarget::Node(key, text) => {
                        ui.label("Rotulo do vertice:");
                        ui.text_edit_singleline(text);
                        ui.horizontal(|ui| {
                            if ui.button("Salvar").clicked() {
                                apply_node = Some((*key, text.clone()));
                                close = true;
                            }
                            if ui.button("Cancelar").clicked() {
                                close = true;
                            }
                        });
                    }
                    EditTarget::Edge(key, text) => {
                        ui.label("Peso / capacidade da aresta:");
                        ui.text_edit_singleline(text);
                        ui.horizontal(|ui| {
                            if ui.button("Salvar").clicked() {
                                match text.trim().parse::<f64>() {
                                    Ok(val) => {
                                        apply_edge = Some((*key, val));
                                        close = true;
                                    }
                                    Err(_) => {
                                        error_msg = Some(String::from("Digite um numero valido."));
                                    }
                                }
                            }
                            if ui.button("Cancelar").clicked() {
                                close = true;
                            }
                        });
                    }
                });
        }

        if let Some(msg) = error_msg {
            self.edit_feedback = Some(msg);
        }
        if let Some((key, label)) = apply_node {
            let _ = self.editable.set_node_label(key, label);
            self.rebuild_compiled(true);
        }
        if let Some((key, weight)) = apply_edge {
            match self.editable.set_edge_weight(key, weight) {
                Ok(()) => self.rebuild_compiled(true),
                Err(err) => self.edit_feedback = Some(err.to_string()),
            }
        }
        if close {
            self.edit_target = None;
        }
    }

    fn has_animations(&self) -> bool {
        if self.player.is_playing() {
            return true;
        }
        let node_anim = self
            .compiled
            .graph
            .nodes()
            .any(|id| self.style.node_style(id).is_some_and(|s| s.pulse));
        let edge_anim = self.compiled.graph.edges().any(|e| {
            self.style
                .edge_style(e.id())
                .is_some_and(|s| s.flow_speed > 0.0)
        });
        node_anim || edge_anim
    }
}

impl eframe::App for InteractiveGraphApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.0, 0.1);
        self.elapsed += dt;

        if self.player.tick(dt) {
            self.sync_visual_to_step();
        }

        self.draw_top_bar(ctx);

        if draw_player_bar(ctx, &mut self.player) {
            self.sync_visual_to_step();
        }

        let summary_ref = self
            .last_summary
            .as_ref()
            .map(|(s, err)| (s.as_str(), *err));
        let kind = self.editable.kind();
        let algo_actions = draw_algo_panel(
            ctx,
            &kind,
            &self.props,
            &self.compiled,
            &self.catalog,
            self.selected_algo,
            &mut self.params,
            summary_ref,
        );

        if let Some(new_idx) = algo_actions.algorithm_changed {
            self.selected_algo = new_idx;
            if let Some(entry) = self.catalog.entries().get(new_idx) {
                self.params = RunParams::from_info(entry.info, self.compiled.graph.node_count());
            }
            self.invalidate_trace();
        }
        if algo_actions.params_changed {
            self.invalidate_trace();
        }
        if algo_actions.run_requested {
            self.run_selected_algorithm();
        }

        if let Some(step_idx) =
            draw_inspector_panel(ctx, &self.compiled, &self.player, &self.inspector)
        {
            self.player.seek(step_idx);
            self.sync_visual_to_step();
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(to_egui(Color::DARK_BG)))
            .show(ctx, |ui| {
                self.handle_canvas(ui);
            });

        if let Some(new_graph) = self.new_dialog.show(ctx) {
            self.replace_graph(new_graph);
        }

        self.draw_edit_popup(ctx);

        if self.has_animations() {
            ctx.request_repaint();
        }
    }
}
