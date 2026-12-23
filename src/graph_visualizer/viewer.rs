use std::fmt::Display;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2,
};

use crate::graph_core::{EdgeId, Graph};
use crate::graph_visualizer::layout::{Layout, compute_positions};
use crate::graph_visualizer::style::{Color, GraphStyle, NodeStyle};

type StepCallback<N, E> = Box<dyn FnMut(&Graph<N, E>, &mut GraphStyle, f32)>;

/// Configuracoes da janela e da renderizacao do grafo.
#[derive(Clone, Debug)]
pub struct ViewerConfig {
    pub title: String,
    pub window_size: [f32; 2],
    pub layout: Layout,
    pub background: Color,
    pub show_node_labels: bool,
    pub show_edge_labels: bool,
    pub show_controls: bool,
}

impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            title: String::from("Graph Visualizer"),
            window_size: [1080.0, 720.0],
            layout: Layout::default(),
            background: Color::DARK_BG,
            show_node_labels: true,
            show_edge_labels: true,
            show_controls: true,
        }
    }
}

/// Abre uma janela interativa renderizando o grafo com o estilo fornecido.
///
/// Suporta zoom (roda do mouse), pan (arrastar fundo) e arraste individual de vertices.
pub fn show_graph<N, E>(
    graph: Graph<N, E>,
    style: GraphStyle,
    config: ViewerConfig,
) -> Result<(), String>
where
    N: Display + 'static,
    E: Display + 'static,
{
    launch_window(graph, style, config, None)
}

/// Abre uma janela em tempo real executando `on_step(&graph, &mut style, dt)` a cada frame.
///
/// Ideal para animar algoritmos como Dijkstra (passo a passo) e ACO (evolucao de feromonios)
/// com controles integrados de Play/Pause, Step e velocidade.
pub fn run_realtime<N, E, F>(
    graph: Graph<N, E>,
    style: GraphStyle,
    config: ViewerConfig,
    on_step: F,
) -> Result<(), String>
where
    N: Display + 'static,
    E: Display + 'static,
    F: FnMut(&Graph<N, E>, &mut GraphStyle, f32) + 'static,
{
    launch_window(graph, style, config, Some(Box::new(on_step)))
}

fn launch_window<N, E>(
    graph: Graph<N, E>,
    mut style: GraphStyle,
    config: ViewerConfig,
    on_step: Option<StepCallback<N, E>>,
) -> Result<(), String>
where
    N: Display + 'static,
    E: Display + 'static,
{
    style.ensure_sizes(&graph);
    let positions = compute_positions(&graph, &config.layout);
    let title = config.title.clone();
    let window_size = config.window_size;

    let app = GraphViewerApp {
        graph,
        style,
        config,
        positions,
        on_step,
        camera_offset: Vec2::ZERO,
        zoom: 1.0,
        dragged_node: None,
        elapsed: 0.0,
        playing: true,
        speed: 1.0,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(window_size),
        ..Default::default()
    };

    eframe::run_native(&title, options, Box::new(move |_cc| Ok(Box::new(app))))
        .map_err(|err| err.to_string())
}

struct GraphViewerApp<N, E> {
    graph: Graph<N, E>,
    style: GraphStyle,
    config: ViewerConfig,
    positions: Vec<[f32; 2]>,
    on_step: Option<StepCallback<N, E>>,
    camera_offset: Vec2,
    zoom: f32,
    dragged_node: Option<usize>,
    elapsed: f32,
    playing: bool,
    speed: f32,
}

impl<N: Display, E: Display> GraphViewerApp<N, E> {
    fn base_scale(rect: Rect) -> f32 {
        (rect.width().min(rect.height()) * 0.45).max(1.0)
    }

    fn world_to_screen(&self, world: [f32; 2], rect: Rect) -> Pos2 {
        let center = rect.center();
        let scale = Self::base_scale(rect) * self.zoom;
        Pos2::new(
            center.x + self.camera_offset.x + world[0] * scale,
            center.y + self.camera_offset.y + world[1] * scale,
        )
    }

    fn screen_to_world(&self, screen: Pos2, rect: Rect) -> [f32; 2] {
        let center = rect.center();
        let scale = Self::base_scale(rect) * self.zoom;
        [
            (screen.x - center.x - self.camera_offset.x) / scale,
            (screen.y - center.y - self.camera_offset.y) / scale,
        ]
    }

    fn has_active_animations(&self) -> bool {
        if self.on_step.is_some() && self.playing {
            return true;
        }
        let node_anim = self
            .graph
            .nodes()
            .any(|id| self.style.node_style(id).is_some_and(|s| s.pulse));
        let edge_anim = self.graph.edges().any(|e| {
            self.style
                .edge_style(e.id())
                .is_some_and(|s| s.flow_speed > 0.0)
        });
        node_anim || edge_anim
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("graph_viewer_top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                let kind = if self.graph.is_directed() {
                    "Directed"
                } else {
                    "Undirected"
                };
                ui.strong(format!(
                    "{kind} | V={} E={}",
                    self.graph.node_count(),
                    self.graph.edge_count()
                ));
                ui.separator();

                if self.on_step.is_some() {
                    let play_label = if self.playing { "Pause" } else { "Play" };
                    if ui.button(play_label).clicked() {
                        self.playing = !self.playing;
                    }
                    if ui.button("Step").clicked() {
                        self.playing = false;
                        if let Some(cb) = self.on_step.as_mut() {
                            cb(&self.graph, &mut self.style, 0.25);
                        }
                    }
                    ui.add(egui::Slider::new(&mut self.speed, 0.25..=4.0).text("Speed"));
                    ui.separator();
                }

                ui.checkbox(&mut self.config.show_node_labels, "Nodes");
                ui.checkbox(&mut self.config.show_edge_labels, "Weights");

                if ui.button("Reset View").clicked() {
                    self.camera_offset = Vec2::ZERO;
                    self.zoom = 1.0;
                }

                if !self.style.status().is_empty() {
                    ui.separator();
                    ui.label(self.style.status());
                }
            });
        });
    }

    fn handle_canvas_input(&mut self, ui: &egui::Ui, rect: Rect, response: &egui::Response) {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.01 && response.hovered() {
            let factor = (1.0 + scroll_y * 0.002).clamp(0.5, 2.0);
            let new_zoom = (self.zoom * factor).clamp(0.25, 4.5);
            if let Some(pointer) = response.hover_pos() {
                let world_before = self.screen_to_world(pointer, rect);
                self.zoom = new_zoom;
                let screen_after = self.world_to_screen(world_before, rect);
                self.camera_offset += pointer - screen_after;
            } else {
                self.zoom = new_zoom;
            }
        }

        if response.drag_started()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let mut hit = None;
            for node_id in self.graph.nodes() {
                let idx = node_id.index();
                let center = self.world_to_screen(self.positions[idx], rect);
                let radius = (self.style.node_style(node_id).map_or(20.0, |s| s.radius)
                    * self.zoom.sqrt())
                .clamp(8.0, 48.0)
                    + 6.0;
                if center.distance(pointer) <= radius {
                    hit = Some(idx);
                    break;
                }
            }
            self.dragged_node = hit;
        }

        if response.dragged() {
            if let Some(idx) = self.dragged_node {
                if let Some(pointer) = response.interact_pointer_pos() {
                    self.positions[idx] = self.screen_to_world(pointer, rect);
                }
            } else {
                self.camera_offset += response.drag_delta();
            }
        }

        if response.drag_stopped() {
            self.dragged_node = None;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_edge(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        edge_id: EdgeId,
        p0: Pos2,
        p1: Pos2,
        target_radius: f32,
        curve_offset: f32,
        default_label: &str,
    ) {
        let style = self.style.edge_style(edge_id).cloned().unwrap_or_default();
        let base_color = to_egui_alpha(style.color, style.opacity);
        let width = (style.width * self.zoom.sqrt()).max(1.0);

        let dir = p1 - p0;
        let len = dir.length();
        if len < 1.0 {
            return;
        }

        let unit = dir / len;
        let normal = Vec2::new(-unit.y, unit.x);
        let mid = Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
        let ctrl = mid + normal * curve_offset;

        let samples = if curve_offset.abs() > 0.5 { 18 } else { 2 };
        let points: Vec<Pos2> = (0..=samples)
            .map(|i| {
                let t = i as f32 / samples as f32;
                eval_quad(p0, ctrl, p1, t)
            })
            .collect();

        // Glow externo suave
        if let Some(glow) = style.glow {
            let glow_color = to_egui_alpha(glow, style.opacity);
            painter.add(Shape::line(
                points.clone(),
                Stroke::new(width + 7.0 * self.zoom.sqrt(), glow_color),
            ));
        }

        // Traco principal (continuo ou tracejado)
        if style.dashed {
            draw_dashed_polyline(painter, &points, Stroke::new(width, base_color), 8.0, 6.0);
        } else {
            painter.add(Shape::line(points, Stroke::new(width, base_color)));
        }

        // Particulas animadas de fluxo ao longo da aresta
        if style.flow_speed > 0.0 {
            let particle_count = 3;
            let particle_color = to_egui_alpha(Color::WHITE, style.opacity);
            for i in 0..particle_count {
                let phase =
                    (self.elapsed * style.flow_speed + i as f32 / particle_count as f32).fract();
                let pos = eval_quad(p0, ctrl, p1, phase);
                painter.circle_filled(pos, (width * 0.65 + 2.2).min(6.5), particle_color);
            }
        }

        // Seta direcional encostada na borda do vertice destino
        if self.graph.is_directed() {
            let tangent = if curve_offset.abs() > 0.5 {
                (p1 - ctrl).normalized()
            } else {
                unit
            };
            let tip = p1 - tangent * (target_radius + 2.0);
            let arrow_len = (11.0 * self.zoom.sqrt()).clamp(7.0, 18.0);
            let arrow_half_w = arrow_len * 0.48;
            let perp = Vec2::new(-tangent.y, tangent.x);
            let base = tip - tangent * arrow_len;
            let left = base + perp * arrow_half_w;
            let right = base - perp * arrow_half_w;
            painter.add(Shape::convex_polygon(
                vec![tip, left, right],
                base_color,
                Stroke::NONE,
            ));
        }

        // Rotulo de peso da aresta
        if self.config.show_edge_labels {
            let label = style.label.as_deref().unwrap_or(default_label);
            if !label.is_empty() {
                let label_pos = eval_quad(p0, ctrl, p1, 0.5) + normal * (11.0 * self.zoom.sqrt());
                if rect.contains(label_pos) {
                    let pill = Rect::from_center_size(
                        label_pos,
                        Vec2::new((label.len() as f32 * 7.0 + 10.0).max(24.0), 16.0),
                    );
                    painter.rect_filled(
                        pill,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(15, 23, 42, 205),
                    );
                    painter.text(
                        label_pos,
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional((11.5 * self.zoom.sqrt()).clamp(9.0, 16.0)),
                        to_egui_alpha(Color::WHITE, 0.92),
                    );
                }
            }
        }
    }

    fn draw_node(
        &self,
        painter: &egui::Painter,
        center: Pos2,
        style: &NodeStyle,
        default_label: &str,
    ) {
        let radius = (style.radius * self.zoom.sqrt()).clamp(8.0, 48.0);

        if style.pulse {
            let wave = (self.elapsed * 3.2).sin() * 0.5 + 0.5;
            let pulse_radius = radius + 6.0 + wave * 11.0 * self.zoom.sqrt();
            let pulse_color = to_egui_alpha(style.color, 0.55 * (1.0 - wave * 0.65));
            painter.circle_stroke(center, pulse_radius, Stroke::new(2.5_f32, pulse_color));
        }

        if let Some(glow) = style.glow {
            painter.circle_filled(center, radius + 7.0 * self.zoom.sqrt(), to_egui(glow));
        }

        painter.circle_filled(center, radius, to_egui(style.color));
        if style.border_width > 0.0 {
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(
                    (style.border_width * self.zoom.sqrt()).max(1.0),
                    to_egui(style.border_color),
                ),
            );
        }

        if self.config.show_node_labels {
            let label = style.label.as_deref().unwrap_or(default_label);
            if !label.is_empty() {
                painter.text(
                    center,
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional((13.0 * self.zoom.sqrt()).clamp(9.0, 20.0)),
                    to_egui(Color::WHITE),
                );
            }
        }
    }
}

impl<N: Display, E: Display> eframe::App for GraphViewerApp<N, E> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.0, 0.1);
        self.elapsed += dt;

        if self.playing
            && let Some(cb) = self.on_step.as_mut()
        {
            cb(&self.graph, &mut self.style, dt * self.speed);
            self.style.ensure_sizes(&self.graph);
        }

        if self.config.show_controls {
            self.draw_top_bar(ctx);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(to_egui(self.config.background)))
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                self.handle_canvas_input(ui, rect, &response);

                let painter = ui.painter_at(rect);

                for edge in self.graph.edges() {
                    let u = edge.source();
                    let v = edge.target();
                    let (Some(&wu), Some(&wv)) =
                        (self.positions.get(u.index()), self.positions.get(v.index()))
                    else {
                        continue;
                    };
                    let p0 = self.world_to_screen(wu, rect);
                    let p1 = self.world_to_screen(wv, rect);
                    let target_radius = (self.style.node_style(v).map_or(20.0, |s| s.radius)
                        * self.zoom.sqrt())
                    .clamp(8.0, 48.0);

                    let has_reverse = self.graph.is_directed() && self.graph.has_edge(v, u);
                    let curve_offset = if has_reverse { 26.0 * self.zoom } else { 0.0 };

                    let default_label = edge.weight().to_string();
                    self.draw_edge(
                        &painter,
                        rect,
                        edge.id(),
                        p0,
                        p1,
                        target_radius,
                        curve_offset,
                        &default_label,
                    );
                }

                for node_id in self.graph.nodes() {
                    let Some(&world) = self.positions.get(node_id.index()) else {
                        continue;
                    };
                    let center = self.world_to_screen(world, rect);
                    let style = self.style.node_style(node_id).cloned().unwrap_or_default();
                    let default_label = self
                        .graph
                        .node_weight(node_id)
                        .map_or_else(|| node_id.index().to_string(), ToString::to_string);
                    self.draw_node(&painter, center, &style, &default_label);
                }
            });

        if self.has_active_animations() {
            ctx.request_repaint();
        }
    }
}

#[inline]
fn to_egui(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

#[inline]
fn to_egui_alpha(c: Color, opacity: f32) -> Color32 {
    let a = (f32::from(c.a) * opacity.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, a)
}

fn eval_quad(p0: Pos2, ctrl: Pos2, p2: Pos2, t: f32) -> Pos2 {
    let inv = 1.0 - t;
    Pos2::new(
        inv * inv * p0.x + 2.0 * inv * t * ctrl.x + t * t * p2.x,
        inv * inv * p0.y + 2.0 * inv * t * ctrl.y + t * t * p2.y,
    )
}

fn draw_dashed_polyline(
    painter: &egui::Painter,
    points: &[Pos2],
    stroke: Stroke,
    dash_len: f32,
    gap_len: f32,
) {
    let cycle = dash_len + gap_len;
    let mut dist_acc = 0.0_f32;

    for seg in points.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let diff = b - a;
        let seg_len = diff.length();
        if seg_len < 0.01 {
            continue;
        }
        let dir = diff / seg_len;
        let mut cursor = 0.0_f32;

        while cursor < seg_len {
            let phase = (dist_acc + cursor) % cycle;
            if phase < dash_len {
                let take = (dash_len - phase).min(seg_len - cursor);
                let start = a + dir * cursor;
                let end = a + dir * (cursor + take);
                painter.line_segment([start, end], stroke);
                cursor += take;
            } else {
                let skip = (cycle - phase).min(seg_len - cursor);
                cursor += skip;
            }
        }
        dist_acc += seg_len;
    }
}
