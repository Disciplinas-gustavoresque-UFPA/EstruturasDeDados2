//! Canvas interativo compartilhado para renderizacao e edicao de grafos.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

use crate::graph_core::{EdgeId, NodeId};
use crate::graph_visualizer::app::typography::{
    canvas_badge_font, canvas_legend_font, canvas_node_font, canvas_weight_font,
};
use crate::graph_visualizer::engine::format_compact_number;
use crate::graph_visualizer::model::CompiledGraph;
use crate::graph_visualizer::style::{Color, GraphStyle, NodeStyle};

/// Estado de camera (zoom e deslocamento) do canvas.
#[derive(Clone, Debug)]
pub struct CameraState {
    pub offset: Vec2,
    pub zoom: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl CameraState {
    pub fn reset(&mut self) {
        self.offset = Vec2::ZERO;
        self.zoom = 1.0;
    }

    #[must_use]
    pub fn base_scale(rect: Rect) -> f32 {
        (rect.width().min(rect.height()) * 0.45).max(1.0)
    }

    #[must_use]
    pub fn world_to_screen(&self, world: [f32; 2], rect: Rect) -> Pos2 {
        let center = rect.center();
        let scale = Self::base_scale(rect) * self.zoom;
        Pos2::new(
            center.x + self.offset.x + world[0] * scale,
            center.y + self.offset.y + world[1] * scale,
        )
    }

    #[must_use]
    pub fn screen_to_world(&self, screen: Pos2, rect: Rect) -> [f32; 2] {
        let center = rect.center();
        let scale = Self::base_scale(rect) * self.zoom;
        [
            (screen.x - center.x - self.offset.x) / scale,
            (screen.y - center.y - self.offset.y) / scale,
        ]
    }

    /// Aplica zoom com a roda do mouse mantendo o ponto sob o cursor fixo.
    pub fn handle_scroll_zoom(&mut self, ui: &egui::Ui, rect: Rect, response: &egui::Response) {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.01 && response.hovered() {
            let factor = (1.0 + scroll_y * 0.002).clamp(0.5, 2.0);
            let new_zoom = (self.zoom * factor).clamp(0.25, 4.5);
            if let Some(pointer) = response.hover_pos() {
                let world_before = self.screen_to_world(pointer, rect);
                self.zoom = new_zoom;
                let screen_after = self.world_to_screen(world_before, rect);
                self.offset += pointer - screen_after;
            } else {
                self.zoom = new_zoom;
            }
        }
    }
}

/// Opcoes de renderizacao do canvas.
#[derive(Copy, Clone, Debug)]
pub struct CanvasRenderOptions {
    pub show_node_labels: bool,
    pub show_edge_labels: bool,
    pub show_legend: bool,
    pub hovered_node: Option<NodeId>,
    pub hovered_edge: Option<EdgeId>,
    pub elapsed: f32,
}

/// Encontra o vertice mais proximo do ponto `pos` em coordenadas de tela.
#[must_use]
pub fn hit_test_node(
    compiled: &CompiledGraph,
    style: &GraphStyle,
    camera: &CameraState,
    rect: Rect,
    pos: Pos2,
) -> Option<NodeId> {
    let mut best: Option<(NodeId, f32)> = None;
    for node_id in compiled.graph.nodes() {
        let Some(&world) = compiled.positions.get(node_id.index()) else {
            continue;
        };
        let center = camera.world_to_screen(world, rect);
        let radius = (style.node_style(node_id).map_or(20.0, |s| s.radius) * camera.zoom.sqrt())
            .clamp(10.0, 48.0);
        let dist = center.distance(pos);
        if dist <= radius + 6.0 && best.is_none_or(|(_, d)| dist < d) {
            best = Some((node_id, dist));
        }
    }
    best.map(|(id, _)| id)
}

/// Encontra a aresta mais proxima do ponto `pos` em coordenadas de tela.
#[must_use]
pub fn hit_test_edge(
    compiled: &CompiledGraph,
    camera: &CameraState,
    rect: Rect,
    pos: Pos2,
) -> Option<EdgeId> {
    let mut best: Option<(EdgeId, f32)> = None;
    for edge in compiled.graph.edges() {
        let u = edge.source();
        let v = edge.target();
        let (Some(&wu), Some(&wv)) = (
            compiled.positions.get(u.index()),
            compiled.positions.get(v.index()),
        ) else {
            continue;
        };
        let p0 = camera.world_to_screen(wu, rect);
        let p1 = camera.world_to_screen(wv, rect);
        let has_reverse = compiled.graph.is_directed() && compiled.graph.has_edge(v, u);
        let curve_offset = if has_reverse { 26.0 * camera.zoom } else { 0.0 };
        let dist = dist_to_edge(p0, p1, curve_offset, pos);
        if dist <= 10.0 && best.is_none_or(|(_, d)| dist < d) {
            best = Some((edge.id(), dist));
        }
    }
    best.map(|(id, _)| id)
}

/// Desenha grade sutil de referencia, arestas, vertices e legenda opcional sobre `painter`.
pub fn draw_compiled_graph(
    painter: &egui::Painter,
    rect: Rect,
    compiled: &CompiledGraph,
    style: &GraphStyle,
    camera: &CameraState,
    opts: CanvasRenderOptions,
    preview_edge: Option<(NodeId, Pos2)>,
) {
    draw_background_grid(painter, rect, camera);

    for edge in compiled.graph.edges() {
        let u = edge.source();
        let v = edge.target();
        let (Some(&wu), Some(&wv)) = (
            compiled.positions.get(u.index()),
            compiled.positions.get(v.index()),
        ) else {
            continue;
        };
        let p0 = camera.world_to_screen(wu, rect);
        let p1 = camera.world_to_screen(wv, rect);
        let target_radius =
            (style.node_style(v).map_or(20.0, |s| s.radius) * camera.zoom.sqrt()).clamp(8.0, 48.0);
        let has_reverse = compiled.graph.is_directed() && compiled.graph.has_edge(v, u);
        let curve_offset = if has_reverse { 26.0 * camera.zoom } else { 0.0 };
        let default_label = format_compact_number(*edge.weight());

        draw_edge(
            painter,
            rect,
            compiled.graph.is_directed(),
            style,
            camera.zoom,
            edge.id(),
            p0,
            p1,
            target_radius,
            curve_offset,
            &default_label,
            opts,
        );
    }

    if let Some((from, cursor)) = preview_edge
        && let Some(&wf) = compiled.positions.get(from.index())
    {
        let p0 = camera.world_to_screen(wf, rect);
        painter.line_segment([p0, cursor], Stroke::new(2.5_f32, to_egui(Color::CYAN)));
        painter.circle_stroke(
            p0,
            24.0 * camera.zoom.sqrt(),
            Stroke::new(2.0_f32, to_egui(Color::CYAN)),
        );
    }

    for node_id in compiled.graph.nodes() {
        let Some(&world) = compiled.positions.get(node_id.index()) else {
            continue;
        };
        let center = camera.world_to_screen(world, rect);
        let node_style = style.node_style(node_id).cloned().unwrap_or_default();
        let default_label = compiled
            .graph
            .node_weight(node_id)
            .map_or_else(|| node_id.index().to_string(), Clone::clone);
        let is_hovered = opts.hovered_node == Some(node_id);
        draw_node(
            painter,
            center,
            &node_style,
            &default_label,
            camera.zoom,
            is_hovered,
            opts,
        );
    }

    if opts.show_legend {
        draw_legend_overlay(painter, rect);
    }
}

fn draw_background_grid(painter: &egui::Painter, rect: Rect, camera: &CameraState) {
    let spacing = (36.0 * camera.zoom).clamp(18.0, 96.0);
    let dot_color = Color32::from_rgba_unmultiplied(148, 163, 184, 28);
    let origin_x = rect.center().x + camera.offset.x;
    let origin_y = rect.center().y + camera.offset.y;

    let start_x = rect.left() + ((origin_x - rect.left()).rem_euclid(spacing));
    let start_y = rect.top() + ((origin_y - rect.top()).rem_euclid(spacing));

    let mut x = start_x;
    while x <= rect.right() {
        let mut y = start_y;
        while y <= rect.bottom() {
            painter.circle_filled(Pos2::new(x, y), 1.3_f32, dot_color);
            y += spacing;
        }
        x += spacing;
    }
}

fn draw_legend_overlay(painter: &egui::Painter, rect: Rect) {
    let items: &[(Color, &str)] = &[
        (Color::AMBER, "Descoberto / Relaxado"),
        (Color::CYAN, "Visitando / Examinando"),
        (Color::EMERALD, "Finalizado / Aceito"),
        (Color::GOLD, "Caminho encontrado"),
        (Color::RED, "Rejeitado / Corte / Ciclo"),
    ];
    let row_h = 18.0_f32;
    let pad = 10.0_f32;
    let box_w = 188.0_f32;
    let box_h = pad * 2.0 + items.len() as f32 * row_h;
    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0, rect.bottom() - box_h - 12.0),
        Vec2::new(box_w, box_h),
    );
    if !rect.contains_rect(box_rect) {
        return;
    }

    painter.rect_filled(
        box_rect,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(15, 23, 42, 215),
    );
    painter.rect_stroke(
        box_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(71, 85, 105, 160)),
        egui::StrokeKind::Inside,
    );

    for (i, &(color, label)) in items.iter().enumerate() {
        let y = box_rect.top() + pad + (i as f32 + 0.5) * row_h;
        painter.circle_filled(
            Pos2::new(box_rect.left() + 16.0, y),
            4.5_f32,
            to_egui(color),
        );
        painter.text(
            Pos2::new(box_rect.left() + 28.0, y),
            Align2::LEFT_CENTER,
            label,
            canvas_legend_font(),
            to_egui_alpha(Color::WHITE, 0.88),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_edge(
    painter: &egui::Painter,
    rect: Rect,
    is_directed: bool,
    graph_style: &GraphStyle,
    zoom: f32,
    edge_id: EdgeId,
    p0: Pos2,
    p1: Pos2,
    target_radius: f32,
    curve_offset: f32,
    default_label: &str,
    opts: CanvasRenderOptions,
) {
    let style = graph_style.edge_style(edge_id).cloned().unwrap_or_default();
    let base_color = to_egui_alpha(style.color, style.opacity);
    let width = (style.width * zoom.sqrt()).max(1.0);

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
        .map(|i| eval_quad(p0, ctrl, p1, i as f32 / samples as f32))
        .collect();

    let is_hovered = opts.hovered_edge == Some(edge_id);
    if is_hovered {
        painter.add(egui::Shape::line(
            points.clone(),
            Stroke::new(width + 6.5 * zoom.sqrt(), to_egui_alpha(Color::CYAN, 0.45)),
        ));
    }

    if let Some(glow) = style.glow {
        let glow_color = to_egui_alpha(glow, style.opacity);
        painter.add(egui::Shape::line(
            points.clone(),
            Stroke::new(width + 7.0 * zoom.sqrt(), glow_color),
        ));
    }

    let stroke_color = if is_hovered {
        to_egui(Color::CYAN)
    } else {
        base_color
    };
    let stroke_width = if is_hovered {
        (width + 1.2).max(2.5)
    } else {
        width
    };

    if style.dashed {
        draw_dashed_polyline(
            painter,
            &points,
            Stroke::new(stroke_width, stroke_color),
            8.0,
            6.0,
        );
    } else {
        painter.add(egui::Shape::line(
            points,
            Stroke::new(stroke_width, stroke_color),
        ));
    }

    if style.flow_speed > 0.0 {
        let particle_count = 3;
        let particle_color = to_egui_alpha(Color::WHITE, style.opacity);
        for i in 0..particle_count {
            let phase =
                (opts.elapsed * style.flow_speed + i as f32 / particle_count as f32).fract();
            let pos = eval_quad(p0, ctrl, p1, phase);
            painter.circle_filled(pos, (width * 0.65 + 2.2).min(6.5), particle_color);
        }
    }

    if is_directed {
        let tangent = if curve_offset.abs() > 0.5 {
            (p1 - ctrl).normalized()
        } else {
            unit
        };
        let tip = p1 - tangent * (target_radius + 2.0);
        let arrow_len = (11.0 * zoom.sqrt()).clamp(7.0, 18.0);
        let arrow_half_w = arrow_len * 0.48;
        let perp = Vec2::new(-tangent.y, tangent.x);
        let base = tip - tangent * arrow_len;
        let left = base + perp * arrow_half_w;
        let right = base - perp * arrow_half_w;
        painter.add(egui::Shape::convex_polygon(
            vec![tip, left, right],
            stroke_color,
            Stroke::NONE,
        ));
    }

    if opts.show_edge_labels || style.label.is_some() {
        let label = style.label.as_deref().unwrap_or(default_label);
        if !label.is_empty() {
            let label_pos = eval_quad(p0, ctrl, p1, 0.5) + normal * (11.0 * zoom.sqrt());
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
                    canvas_weight_font(zoom),
                    to_egui_alpha(Color::WHITE, 0.92),
                );
            }
        }
    }
}

fn draw_node(
    painter: &egui::Painter,
    center: Pos2,
    style: &NodeStyle,
    default_label: &str,
    zoom: f32,
    is_hovered: bool,
    opts: CanvasRenderOptions,
) {
    let radius = (style.radius * zoom.sqrt()).clamp(8.0, 48.0);

    if is_hovered {
        painter.circle_stroke(
            center,
            radius + 4.5_f32,
            Stroke::new(2.0_f32, to_egui_alpha(Color::CYAN, 0.75)),
        );
    }

    if style.pulse {
        let wave = (opts.elapsed * 3.2).sin() * 0.5 + 0.5;
        let pulse_radius = radius + 6.0 + wave * 11.0 * zoom.sqrt();
        let pulse_color = to_egui_alpha(style.color, 0.55 * (1.0 - wave * 0.65));
        painter.circle_stroke(center, pulse_radius, Stroke::new(2.5_f32, pulse_color));
    }

    if let Some(glow) = style.glow {
        painter.circle_filled(center, radius + 7.0 * zoom.sqrt(), to_egui(glow));
    }

    painter.circle_filled(center, radius, to_egui(style.color));
    if style.border_width > 0.0 {
        painter.circle_stroke(
            center,
            radius,
            Stroke::new(
                (style.border_width * zoom.sqrt()).max(1.0),
                to_egui(style.border_color),
            ),
        );
    }

    if opts.show_node_labels {
        if !default_label.is_empty() {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                default_label,
                canvas_node_font(zoom),
                to_egui(Color::WHITE),
            );
        }
        if let Some(badge) = &style.label
            && !badge.is_empty()
        {
            let badge_pos = Pos2::new(center.x, center.y - radius - 11.0);
            let pill = Rect::from_center_size(
                badge_pos,
                Vec2::new((badge.len() as f32 * 6.5 + 10.0).max(28.0), 15.0),
            );
            painter.rect_filled(
                pill,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(15, 23, 42, 220),
            );
            painter.text(
                badge_pos,
                Align2::CENTER_CENTER,
                badge,
                canvas_badge_font(),
                to_egui(Color::GOLD),
            );
        }
    }
}

#[inline]
pub fn to_egui(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

#[inline]
pub fn to_egui_alpha(c: Color, opacity: f32) -> Color32 {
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

fn dist_to_edge(p0: Pos2, p1: Pos2, curve_offset: f32, pos: Pos2) -> f32 {
    let dir = p1 - p0;
    let len = dir.length();
    if len < 1.0 {
        return f32::INFINITY;
    }
    let normal = Vec2::new(-dir.y / len, dir.x / len);
    let mid = Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
    let ctrl = mid + normal * curve_offset;

    let samples = if curve_offset.abs() > 0.5 { 12 } else { 1 };
    let mut min_d = f32::INFINITY;
    let mut prev = p0;
    for i in 1..=samples {
        let cur = eval_quad(p0, ctrl, p1, i as f32 / samples as f32);
        min_d = min_d.min(dist_to_segment(prev, cur, pos));
        prev = cur;
    }
    min_d
}

fn dist_to_segment(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    let ab = b - a;
    let denom = ab.length_sq();
    if denom < 1e-6 {
        return a.distance(p);
    }
    let t = ((p - a).dot(ab) / denom).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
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
                painter.line_segment([a + dir * cursor, a + dir * (cursor + take)], stroke);
                cursor += take;
            } else {
                cursor += (cycle - phase).min(seg_len - cursor);
            }
        }
        dist_acc += seg_len;
    }
}
