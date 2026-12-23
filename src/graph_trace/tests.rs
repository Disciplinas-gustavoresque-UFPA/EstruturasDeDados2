use crate::graph_core::Graph;
use crate::graph_trace::{
    AlgorithmInfo, DirectionReq, GraphEvent, NoTrace, OwnedGraphEvent, ParamSpec, Requirements,
    TargetReq, TraceRecorder, Tracer, WeightReq,
};

#[test]
fn no_trace_is_disabled_and_ignores_events() {
    let mut g: Graph<&str, f64> = Graph::new_directed();
    let a = g.add_node("A");

    let mut tracer = NoTrace;
    assert!(!<NoTrace as Tracer<GraphEvent<'_>>>::enabled(&tracer));
    tracer.emit(GraphEvent::NodeVisited { node: a });
}

#[test]
fn closure_implements_tracer() {
    let mut g: Graph<&str, f64> = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");

    let mut visited = Vec::new();
    let mut tracer = |ev: GraphEvent<'_>| {
        if let GraphEvent::NodeVisited { node } = ev {
            visited.push(node);
        }
    };

    assert!(tracer.enabled());
    tracer.emit(GraphEvent::NodeVisited { node: a });
    tracer.emit(GraphEvent::NodeVisited { node: b });
    assert_eq!(visited, vec![a, b]);
}

#[test]
fn recorder_groups_events_by_step_begin() {
    let mut g = Graph::new_undirected();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let e = g.add_edge(a, b, 3.0).unwrap();

    let mut rec = TraceRecorder::new();
    assert!(rec.is_empty());

    // Evento antes do primeiro StepBegin cria passo implicito
    rec.emit(GraphEvent::Note("setup"));
    rec.emit(GraphEvent::StepBegin { label: "Visita A" });
    rec.emit(GraphEvent::NodeVisited { node: a });
    rec.emit(GraphEvent::EdgeExamined { edge: e });
    rec.emit(GraphEvent::StepBegin { label: "Visita B" });
    rec.emit(GraphEvent::NodeFinalized { node: b });
    rec.emit(GraphEvent::PathFound {
        nodes: &[a, b],
        edges: &[e],
        cost: 3.0,
    });

    assert_eq!(rec.step_count(), 3);
    assert_eq!(rec.steps()[0].label, "Inicio");
    assert_eq!(rec.steps()[0].events.len(), 1);
    assert_eq!(rec.steps()[1].label, "Visita A");
    assert_eq!(
        rec.steps()[1].events,
        vec![
            OwnedGraphEvent::NodeVisited { node: a },
            OwnedGraphEvent::EdgeExamined { edge: e },
        ]
    );
    assert_eq!(rec.steps()[2].label, "Visita B");
    assert_eq!(rec.all_events().count(), 5);

    rec.clear();
    assert!(rec.is_empty());
    assert_eq!(rec.group_count(), 0);
}

#[test]
fn recorder_nests_substeps_inside_major_group() {
    let mut g: Graph<&str, f64> = Graph::new_directed();
    let a = g.add_node("A");
    let b = g.add_node("B");
    let e = g.add_edge(a, b, 1.0).unwrap();

    let mut rec = TraceRecorder::new();
    rec.emit(GraphEvent::StepBegin { label: "Expande A" });
    rec.emit(GraphEvent::NodeVisited { node: a });
    rec.emit(GraphEvent::SubstepBegin {
        label: "Examina A->B",
    });
    rec.emit(GraphEvent::EdgeExamined { edge: e });
    rec.emit(GraphEvent::SubstepBegin {
        label: "Finaliza A",
    });
    rec.emit(GraphEvent::NodeFinalized { node: a });

    assert_eq!(rec.group_count(), 1);
    assert_eq!(rec.step_count(), 3);
    assert!(!rec.steps()[0].is_substep);
    assert!(rec.steps()[1].is_substep);
    assert!(rec.steps()[2].is_substep);
    assert_eq!(rec.steps()[0].parent_group, 0);
    assert_eq!(rec.steps()[1].parent_group, 0);
    assert_eq!(rec.steps()[2].parent_group, 0);
}

#[test]
fn algorithm_info_const_construction() {
    const PARAMS: &[ParamSpec] = &[ParamSpec::Float {
        id: "alpha",
        label: "Alpha",
        min: 0.0,
        max: 5.0,
        default: 1.0,
    }];
    const INFO: AlgorithmInfo = AlgorithmInfo {
        id: "demo",
        name: "Demo",
        author: "DharioNewbery",
        description: "Algoritmo de exemplo",
        requirements: Requirements {
            direction: DirectionReq::Any,
            weights: WeightReq::NonNegative,
            needs_source: true,
            needs_target: TargetReq::Optional,
            distinct_endpoints: false,
            warn_undirected_negative: false,
            min_nodes: 1,
        },
        params: PARAMS,
    };

    assert_eq!(INFO.id, "demo");
    assert_eq!(INFO.params.len(), 1);
}
