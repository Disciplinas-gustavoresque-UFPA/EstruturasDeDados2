//! Mapeamento generico de eventos [`OwnedGraphEvent`] para [`GraphStyle`] e
//! estado do painel inspetor.

use std::collections::BTreeMap;

use crate::graph_core::{Graph, NodeId};
use crate::graph_trace::{OwnedGraphEvent, TraceStep};
use crate::graph_visualizer::style::{Color, GraphStyle};

/// Dados auxiliares coletados ate o passo atual para exibicao no inspetor.
#[derive(Clone, Debug, Default)]
pub struct InspectorState {
    pub step_label: String,
    pub phase: Option<(String, usize)>,
    pub node_values: Vec<BTreeMap<String, f64>>,
    pub frontier: Vec<(NodeId, Option<f64>)>,
    pub notes: Vec<String>,
    pub matrix_cells: BTreeMap<(usize, usize), f64>,
    pub has_negative_cycle: bool,
}

/// Aplica todos os passos `0..=step_index` sobre `style`, retornando o estado
/// acumulado do inspetor.
///
/// Como o mapeamento e 100% orientado a [`OwnedGraphEvent`], qualquer novo
/// algoritmo instrumentado com `graph_trace` ganha visualizacao automaticamente.
#[must_use]
pub fn apply_steps_up_to<N, E>(
    graph: &Graph<N, E>,
    steps: &[TraceStep],
    step_index: usize,
    style: &mut GraphStyle,
) -> InspectorState {
    style.reset();
    let mut inspector = InspectorState {
        node_values: vec![BTreeMap::new(); graph.node_count()],
        ..InspectorState::default()
    };

    if steps.is_empty() {
        return inspector;
    }

    let last = step_index.min(steps.len() - 1);
    inspector.step_label.clone_from(&steps[last].label);

    for (idx, step) in steps.iter().enumerate().take(last + 1) {
        let is_current = idx == last;
        for event in &step.events {
            apply_event(event, is_current, style, &mut inspector);
        }
    }

    style.set_status(format!(
        "Passo {}/{}: {}",
        last + 1,
        steps.len(),
        inspector.step_label
    ));

    inspector
}

fn apply_event(
    event: &OwnedGraphEvent,
    is_current: bool,
    style: &mut GraphStyle,
    inspector: &mut InspectorState,
) {
    match event {
        OwnedGraphEvent::StepBegin { label } | OwnedGraphEvent::SubstepBegin { label } => {
            inspector.step_label.clone_from(label);
        }
        OwnedGraphEvent::Phase { name, index } => {
            inspector.phase = Some((name.clone(), *index));
        }
        OwnedGraphEvent::NodeDiscovered { node } => {
            style.highlight_node(*node, Color::AMBER);
        }
        OwnedGraphEvent::NodeVisited { node } => {
            if is_current {
                style.highlight_node_pulsing(*node, Color::CYAN);
            } else {
                style.highlight_node(*node, Color::CYAN);
            }
        }
        OwnedGraphEvent::NodeFinalized { node } => {
            if is_current {
                style.highlight_node_pulsing(*node, Color::EMERALD);
            } else {
                style.highlight_node(*node, Color::EMERALD);
            }
        }
        OwnedGraphEvent::NodeValue { node, key, value } => {
            if let Some(map) = inspector.node_values.get_mut(node.index()) {
                map.insert(key.clone(), *value);
                if let Some(ns) = style.node_style_mut(*node) {
                    ns.label = Some(format_node_badge(map));
                }
            }
        }
        OwnedGraphEvent::EdgeExamined { edge } => {
            if is_current {
                style.highlight_edge(*edge, Color::CYAN, 3.6);
            }
        }
        OwnedGraphEvent::EdgeRelaxed { edge, new_value } => {
            let color = if is_current {
                Color::AMBER
            } else {
                Color::CYAN
            };
            style.highlight_edge(*edge, color, 3.8);
            if let Some(es) = style.edge_style_mut(*edge) {
                es.label = Some(format!("->{}", format_compact_number(*new_value)));
            }
        }
        OwnedGraphEvent::EdgeAccepted { edge } => {
            style.highlight_edge_flow(*edge, Color::EMERALD, 4.2, 0.55);
        }
        OwnedGraphEvent::EdgeRejected { edge, .. } => {
            if is_current {
                style.highlight_edge_dashed(*edge, Color::RED, 2.8);
            } else if let Some(es) = style.edge_style_mut(*edge)
                && es.flow_speed == 0.0
                && es.glow.is_none()
            {
                es.color = Color::RED;
                es.width = 1.6;
                es.opacity = 0.35;
                es.dashed = true;
            }
        }
        OwnedGraphEvent::EdgeValue { edge, key, value } => {
            if let Some(es) = style.edge_style_mut(*edge) {
                es.label = Some(format!("{key}:{}", format_compact_number(*value)));
            }
        }
        OwnedGraphEvent::EdgeValues { values, .. } => {
            style.apply_pheromone_map(values);
        }
        OwnedGraphEvent::FrontierPush { node, priority } => {
            inspector.frontier.push((*node, *priority));
        }
        OwnedGraphEvent::FrontierPop { node } => {
            if let Some(pos) = inspector.frontier.iter().position(|(n, _)| n == node) {
                inspector.frontier.remove(pos);
            }
        }
        OwnedGraphEvent::PathFound { nodes, edges, .. } => {
            for &n in nodes {
                style.highlight_node(n, Color::GOLD);
            }
            for &e in edges {
                style.highlight_edge_flow(e, Color::GOLD, 5.0, 0.85);
            }
        }
        OwnedGraphEvent::MatrixCell { row, col, value } => {
            inspector
                .matrix_cells
                .insert((row.index(), col.index()), *value);
        }
        OwnedGraphEvent::NegativeCycle => {
            inspector.has_negative_cycle = true;
            inspector
                .notes
                .push(String::from("Ciclo negativo alcancavel detectado."));
        }
        OwnedGraphEvent::Note(text) => {
            inspector.notes.push(text.clone());
        }
        OwnedGraphEvent::Custom { .. } => {}
    }
}

fn format_node_badge(values: &BTreeMap<String, f64>) -> String {
    if let (Some(&g), Some(&f)) = (values.get("g"), values.get("f")) {
        return format!(
            "g={} f={}",
            format_compact_number(g),
            format_compact_number(f)
        );
    }
    values
        .iter()
        .take(2)
        .map(|(k, &v)| format!("{k}={}", format_compact_number(v)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Formata um numero removendo zeros decimais desnecessarios (`4.0 -> "4"`, `2.50 -> "2.5"`).
#[must_use]
pub fn format_compact_number(v: f64) -> String {
    if !v.is_finite() {
        return String::from("inf");
    }
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v.round())
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}
