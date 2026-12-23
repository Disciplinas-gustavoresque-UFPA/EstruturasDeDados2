use crate::graph_core::{Direction, NodeId};
use crate::graph_trace::{GraphEvent, TraceRecorder, Tracer};
use crate::graph_visualizer::{
    AlgorithmCatalog, Compatibility, CompiledGraph, EditError, EditableGraph, GeneratorConfig,
    GraphKind, GraphPreset, GraphProperties, GraphStyle, PlaybackSpeed, PlayerState, RunParams,
    TracePlayer, Weighting, apply_steps_up_to, check_compatibility, generate_graph,
};

#[test]
fn flow_capacity_forces_directed() {
    let kind = GraphKind::new(Direction::Undirected, Weighting::FlowCapacity);
    assert!(kind.is_directed());
}

#[test]
fn editable_graph_validates_simple_graph_and_weights() {
    let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
    let mut g = EditableGraph::new(kind);
    let a = g.add_node_auto([0.0, 0.0]);
    let b = g.add_node_auto([0.5, 0.0]);

    assert_eq!(g.add_edge(a, a, 1.0), Err(EditError::SelfLoopNotAllowed));
    assert!(matches!(
        g.add_edge(a, b, -2.0),
        Err(EditError::InvalidWeight(_))
    ));
    let e = g.add_edge(a, b, 3.5).unwrap();
    // Em nao orientado, b -> a e duplicata de a -> b
    assert_eq!(g.add_edge(b, a, 1.0), Err(EditError::DuplicateEdge));
    assert_eq!(g.edge_count(), 1);

    g.set_edge_weight(e, 5.0).unwrap();
    assert_eq!(g.edge(e).unwrap().weight, 5.0);

    // Remocao de vertice remove arestas incidentes
    g.remove_node(a).unwrap();
    assert_eq!(g.node_count(), 1);
    assert_eq!(g.edge_count(), 0);
}

#[test]
fn compile_preserves_mapping_after_node_removal() {
    let kind = GraphKind::new(Direction::Directed, Weighting::Signed);
    let mut g = EditableGraph::new(kind);
    let a = g.add_node("A", [0.0, 0.0]);
    let b = g.add_node("B", [0.2, 0.0]);
    let c = g.add_node("C", [0.4, 0.0]);
    g.add_edge(a, b, 1.0).unwrap();
    let e_bc = g.add_edge(b, c, -4.0).unwrap();
    g.remove_node(a).unwrap();

    let compiled = CompiledGraph::compile(&g);
    assert_eq!(compiled.graph.node_count(), 2);
    assert_eq!(compiled.graph.edge_count(), 1);
    let b_id = compiled.node_id(b).unwrap();
    let c_id = compiled.node_id(c).unwrap();
    let e_id = compiled.edge_id(e_bc).unwrap();
    assert_eq!(compiled.node_key(b_id), Some(b));
    assert_eq!(compiled.node_key(c_id), Some(c));
    assert_eq!(compiled.edge_key(e_id), Some(e_bc));
    assert_eq!(compiled.graph.edge_weight(e_id), Some(&-4.0));
}

#[test]
fn generators_and_properties_work_for_all_presets() {
    let directed = GraphKind::new(Direction::Directed, Weighting::NonNegative);
    let cfg = GeneratorConfig {
        n: 5,
        m: 3,
        ..GeneratorConfig::default()
    };

    for &preset in GraphPreset::ALL {
        let mut preset_cfg = cfg.clone();
        preset_cfg.preset = preset;
        let g = generate_graph(directed, &preset_cfg);
        let props = GraphProperties::analyze(&g);
        assert_eq!(props.node_count, g.node_count());
        assert_eq!(props.edge_count, g.edge_count());
        if preset == GraphPreset::RandomDag {
            assert!(props.is_acyclic);
        }
    }
}

#[test]
fn compatibility_matrix_enforces_algorithm_limits() {
    let catalog = AlgorithmCatalog::builtin();

    // 1. Nao orientado com peso negativo
    let signed_undirected = GraphKind::new(Direction::Undirected, Weighting::Signed);
    let mut g_neg = EditableGraph::new(signed_undirected);
    let a = g_neg.add_node_auto([0.0, 0.0]);
    let b = g_neg.add_node_auto([0.5, 0.0]);
    g_neg.add_edge(a, b, -3.0).unwrap();
    let props_neg = GraphProperties::analyze(&g_neg);

    let dijkstra = catalog.find("dijkstra").unwrap();
    assert!(matches!(
        check_compatibility(&dijkstra.info.requirements, &signed_undirected, &props_neg),
        Compatibility::Incompatible(_)
    ));

    let bf = catalog.find("bellman_ford").unwrap();
    assert!(matches!(
        check_compatibility(&bf.info.requirements, &signed_undirected, &props_neg),
        Compatibility::Warning(_)
    ));

    let prim = catalog.find("prim").unwrap();
    assert_eq!(
        check_compatibility(&prim.info.requirements, &signed_undirected, &props_neg),
        Compatibility::Compatible
    );

    let dinic = catalog.find("dinic").unwrap();
    assert!(matches!(
        check_compatibility(&dinic.info.requirements, &signed_undirected, &props_neg),
        Compatibility::Incompatible(_)
    ));

    // 2. Rede de fluxo (orientada)
    let flow_kind = GraphKind::new(Direction::Directed, Weighting::FlowCapacity);
    let mut g_flow = EditableGraph::new(flow_kind);
    let s = g_flow.add_node_auto([0.0, 0.0]);
    let t = g_flow.add_node_auto([0.5, 0.0]);
    g_flow.add_edge(s, t, 10.0).unwrap();
    let props_flow = GraphProperties::analyze(&g_flow);

    assert_eq!(
        check_compatibility(&dinic.info.requirements, &flow_kind, &props_flow),
        Compatibility::Compatible
    );
    assert!(matches!(
        check_compatibility(&prim.info.requirements, &flow_kind, &props_flow),
        Compatibility::Incompatible(_)
    ));

    // 3. Multiplos motivos de bloqueio coletados simultaneamente
    let empty_undirected = GraphKind::new(Direction::Undirected, Weighting::Unweighted);
    let g_empty = EditableGraph::new(empty_undirected);
    let props_empty = GraphProperties::analyze(&g_empty);
    let dinic_compat =
        check_compatibility(&dinic.info.requirements, &empty_undirected, &props_empty);
    assert!(matches!(dinic_compat, Compatibility::Incompatible(_)));
    assert!(
        dinic_compat.reasons().len() >= 3,
        "esperava >= 3 motivos (orientacao, rede de fluxo e vertices), obteve {:?}",
        dinic_compat.reasons()
    );
}

#[test]
fn player_transitions_and_three_speeds() {
    let mut rec = TraceRecorder::new();
    for i in 0..4 {
        rec.emit(GraphEvent::StepBegin {
            label: if i == 0 { "s0" } else { "step" },
        });
        rec.emit(GraphEvent::Note("ok"));
    }

    let mut player = TracePlayer::new();
    assert_eq!(player.state(), PlayerState::Empty);

    player.load(rec.into_steps());
    assert_eq!(player.state(), PlayerState::Ready);
    assert_eq!(player.current_step(), Some(0));

    assert!(player.step_forward());
    assert_eq!(player.current_step(), Some(1));
    assert_eq!(player.state(), PlayerState::Paused);

    assert!(player.step_backward());
    assert_eq!(player.current_step(), Some(0));

    // Velocidade lenta: 1 passo/s
    player.set_speed(PlaybackSpeed::Slow);
    player.play();
    assert!(!player.tick(0.5));
    assert!(player.tick(0.6));
    assert_eq!(player.current_step(), Some(1));

    // Velocidade rapida: 10 passos/s -> 0.5s termina o traco
    player.set_speed(PlaybackSpeed::Fast);
    assert!(player.tick(0.5));
    assert_eq!(player.current_step(), Some(3));
    assert_eq!(player.state(), PlayerState::Finished);

    player.reset();
    assert_eq!(player.state(), PlayerState::Ready);
    assert_eq!(player.current_step(), Some(0));
}

#[test]
fn generic_mapper_applies_events_to_style_and_inspector() {
    let kind = GraphKind::new(Direction::Directed, Weighting::NonNegative);
    let mut g = EditableGraph::new(kind);
    let a = g.add_node("A", [0.0, 0.0]);
    let b = g.add_node("B", [0.5, 0.0]);
    g.add_edge(a, b, 2.0).unwrap();
    let compiled = CompiledGraph::compile(&g);

    let mut rec = TraceRecorder::new();
    rec.emit(GraphEvent::StepBegin { label: "Expande A" });
    rec.emit(GraphEvent::FrontierPush {
        node: NodeId::new(0),
        priority: Some(0.0),
    });
    rec.emit(GraphEvent::NodeVisited {
        node: NodeId::new(0),
    });
    rec.emit(GraphEvent::NodeValue {
        node: NodeId::new(0),
        key: "d",
        value: 0.0,
    });
    rec.emit(GraphEvent::StepBegin { label: "Fecha B" });
    rec.emit(GraphEvent::FrontierPop {
        node: NodeId::new(0),
    });
    rec.emit(GraphEvent::NodeFinalized {
        node: NodeId::new(1),
    });

    let mut style = GraphStyle::for_graph(&compiled.graph);
    let inspector = apply_steps_up_to(&compiled.graph, rec.steps(), 1, &mut style);
    assert_eq!(inspector.step_label, "Fecha B");
    assert!(inspector.frontier.is_empty());
    assert_eq!(inspector.node_values[0].get("d"), Some(&0.0));
}

#[test]
fn catalog_runners_execute_without_panic() {
    let catalog = AlgorithmCatalog::builtin();
    let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
    let g = generate_graph(kind, &GeneratorConfig::default());
    let compiled = CompiledGraph::compile(&g);
    let props = GraphProperties::analyze(&g);

    for entry in catalog.entries() {
        assert!(
            !entry.info.author.is_empty(),
            "algoritmo {} deve informar author",
            entry.info.id
        );
        if check_compatibility(&entry.info.requirements, &kind, &props).is_runnable() {
            let params = RunParams::from_info(entry.info, compiled.graph.node_count());
            let outcome = (entry.runner)(&compiled.graph, &compiled.positions, &params);
            assert!(!outcome.is_error, "erro inesperado em {}", entry.info.id);
        }
    }
}

#[test]
fn bfs_traced_matches_official_and_emits_steps() {
    use crate::graph_algorithms::{bfs_all, bfs_all_traced, bfs_path, bfs_path_traced};
    use crate::graph_trace::OwnedGraphEvent;

    let kind = GraphKind::new(Direction::Undirected, Weighting::Unweighted);
    let g = generate_graph(kind, &GeneratorConfig::default());
    let compiled = CompiledGraph::compile(&g);
    let start = NodeId::new(0);
    let target = NodeId::new(7);

    // Equivalencia bfs_all vs bfs_all_traced
    let official = bfs_all(&compiled.graph, start).unwrap();
    let mut rec = TraceRecorder::new();
    let traced = bfs_all_traced(&compiled.graph, start, &mut rec).unwrap();
    assert_eq!(official.visit_order(), traced.visit_order());
    assert_eq!(official.depths(), traced.depths());
    assert!(rec.step_count() > 1, "BFS deve emitir multiplos passos");

    let visited_events: Vec<NodeId> = rec
        .all_events()
        .filter_map(|ev| match ev {
            OwnedGraphEvent::NodeVisited { node } => Some(*node),
            _ => None,
        })
        .collect();
    assert_eq!(visited_events, official.visit_order());

    // Equivalencia bfs_path vs bfs_path_traced
    let path_official = bfs_path(&compiled.graph, start, target).unwrap();
    let mut path_rec = TraceRecorder::new();
    let path_traced = bfs_path_traced(&compiled.graph, start, target, &mut path_rec).unwrap();
    assert_eq!(path_official, path_traced);
    assert!(
        path_rec
            .all_events()
            .any(|ev| matches!(ev, OwnedGraphEvent::PathFound { .. }))
    );

    // Catalogo produz multiplos passos automaticamente via bfs_all_traced
    let catalog = AlgorithmCatalog::builtin();
    let bfs_entry = catalog.find("bfs").unwrap();
    let params = RunParams::from_info(bfs_entry.info, compiled.graph.node_count());
    let outcome = (bfs_entry.runner)(&compiled.graph, &compiled.positions, &params);
    assert!(!outcome.is_error);
    assert!(outcome.steps.len() > 2);
}

#[test]
fn astar_traced_matches_official_and_emits_steps() {
    use crate::graph_algorithms::{astar_search, astar_search_traced};
    use crate::graph_trace::OwnedGraphEvent;

    let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
    let g = generate_graph(kind, &GeneratorConfig::default());
    let compiled = CompiledGraph::compile(&g);
    let start = NodeId::new(0);
    let target = NodeId::new(7);
    let heuristic = |a: NodeId, b: NodeId| -> f64 {
        let pa = compiled.positions[a.index()];
        let pb = compiled.positions[b.index()];
        f64::from((pa[0] - pb[0]).hypot(pa[1] - pb[1]))
    };

    let official = astar_search(&compiled.graph, start, target, heuristic).unwrap();
    let mut rec = TraceRecorder::new();
    let traced = astar_search_traced(&compiled.graph, start, target, heuristic, &mut rec).unwrap();

    assert_eq!(official.path(), traced.path());
    assert_eq!(official.expanded_nodes(), traced.expanded_nodes());
    assert_eq!(official.g_scores(), traced.g_scores());
    assert!(rec.step_count() > 2);
    assert!(
        rec.all_events()
            .any(|ev| matches!(ev, OwnedGraphEvent::PathFound { .. }))
    );

    let catalog = AlgorithmCatalog::builtin();
    let entry = catalog.find("astar").unwrap();
    let params = RunParams::from_info(entry.info, compiled.graph.node_count());
    let outcome = (entry.runner)(&compiled.graph, &compiled.positions, &params);
    assert!(!outcome.is_error);
    assert!(outcome.steps.len() > 2);
}

#[test]
fn aco_traced_matches_official_and_emits_iteration_steps() {
    use crate::graph_algorithms::{AcoConfig, aco_search, aco_search_traced};
    use crate::graph_trace::OwnedGraphEvent;

    let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
    let g = generate_graph(kind, &GeneratorConfig::default());
    let compiled = CompiledGraph::compile(&g);
    let start = NodeId::new(0);
    let target = NodeId::new(7);
    let cfg = AcoConfig {
        num_ants: 10,
        iterations: 12,
        seed: Some(77),
        ..AcoConfig::default()
    };

    let official = aco_search(&compiled.graph, start, target, &cfg).unwrap();
    let mut rec = TraceRecorder::new();
    let traced = aco_search_traced(&compiled.graph, start, target, &cfg, &mut rec).unwrap();

    assert_eq!(official.best_path(), traced.best_path());
    assert_eq!(official.pheromones(), traced.pheromones());
    assert_eq!(official.best_cost_history(), traced.best_cost_history());
    // 1 passo inicial + 12 iteracoes (cada iteracao contem subpassos finos)
    assert_eq!(rec.group_count(), 13);
    assert!(rec.step_count() > 13);
    let phase_count = rec
        .all_events()
        .filter(|ev| matches!(ev, OwnedGraphEvent::Phase { name, .. } if name == "iteracao"))
        .count();
    assert_eq!(phase_count, 12);
}

#[test]
fn step_grouping_computes_fine_progress_k_of_n() {
    use crate::graph_visualizer::group_trace_steps;

    let mut rec = TraceRecorder::new();
    rec.emit(GraphEvent::StepBegin { label: "Init" });
    rec.emit(GraphEvent::StepBegin { label: "Expande" });
    rec.emit(GraphEvent::SubstepBegin { label: "Aresta 1" });
    rec.emit(GraphEvent::SubstepBegin { label: "Aresta 2" });
    rec.emit(GraphEvent::SubstepBegin { label: "Finaliza" });
    rec.emit(GraphEvent::StepBegin { label: "Fim" });

    let groups = group_trace_steps(rec.steps());
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].fine_progress(0), (0, 0));
    assert_eq!(groups[1].header_index, 1);
    assert_eq!(groups[1].substep_indices, vec![2, 3, 4]);
    assert_eq!(groups[1].fine_progress(0), (0, 3));
    assert_eq!(groups[1].fine_progress(1), (0, 3));
    assert_eq!(groups[1].fine_progress(2), (1, 3));
    assert_eq!(groups[1].fine_progress(3), (2, 3));
    assert_eq!(groups[1].fine_progress(4), (3, 3));
    assert_eq!(groups[1].fine_progress(5), (3, 3));
}

#[test]
fn bellman_ford_traced_matches_official_and_traces_negative_cycle() {
    use crate::graph_algorithms::{
        SearchError, bellman_ford_all, bellman_ford_all_traced, bellman_ford_path,
        bellman_ford_path_traced,
    };
    use crate::graph_trace::OwnedGraphEvent;

    // 1. Grafo orientado com peso negativo sem ciclo negativo
    let kind = GraphKind::new(Direction::Directed, Weighting::Signed);
    let mut g = EditableGraph::new(kind);
    let a = g.add_node("A", [0.0, 0.0]);
    let b = g.add_node("B", [0.3, 0.0]);
    let c = g.add_node("C", [0.6, 0.0]);
    g.add_edge(a, b, 4.0).unwrap();
    g.add_edge(a, c, 5.0).unwrap();
    g.add_edge(b, c, -2.0).unwrap();
    let compiled = CompiledGraph::compile(&g);
    let start = NodeId::new(0);
    let target = NodeId::new(2);

    let official = bellman_ford_all(&compiled.graph, start).unwrap();
    let mut rec = TraceRecorder::new();
    let traced = bellman_ford_all_traced(&compiled.graph, start, &mut rec).unwrap();
    assert_eq!(official.distances(), traced.distances());
    assert!(rec.step_count() > 2);

    let path_off = bellman_ford_path(&compiled.graph, start, target).unwrap();
    let mut path_rec = TraceRecorder::new();
    let path_tr = bellman_ford_path_traced(&compiled.graph, start, target, &mut path_rec).unwrap();
    assert_eq!(path_off, path_tr);
    assert!(
        path_rec
            .all_events()
            .any(|ev| matches!(ev, OwnedGraphEvent::PathFound { .. }))
    );

    // 2. Ciclo negativo alcancavel emite NegativeCycle
    g.add_edge(c, a, -3.0).unwrap();
    let compiled_neg = CompiledGraph::compile(&g);
    let mut neg_rec = TraceRecorder::new();
    let err = bellman_ford_all_traced(&compiled_neg.graph, start, &mut neg_rec).unwrap_err();
    assert_eq!(err, SearchError::NegativeCycle);
    assert!(
        neg_rec
            .all_events()
            .any(|ev| matches!(ev, OwnedGraphEvent::NegativeCycle))
    );
}

#[test]
fn dijkstra_traced_matches_official_and_emits_substeps() {
    use crate::graph_algorithms::{
        dijkstra_all, dijkstra_all_traced, dijkstra_path, dijkstra_path_traced,
    };
    use crate::graph_trace::OwnedGraphEvent;

    let kind = GraphKind::new(Direction::Undirected, Weighting::NonNegative);
    let g = generate_graph(kind, &GeneratorConfig::default());
    let compiled = CompiledGraph::compile(&g);
    let start = NodeId::new(0);
    let target = NodeId::new(7);

    let official = dijkstra_all(&compiled.graph, start).unwrap();
    let mut rec = TraceRecorder::new();
    let traced = dijkstra_all_traced(&compiled.graph, start, &mut rec).unwrap();
    assert_eq!(official.distances(), traced.distances());
    assert!(rec.group_count() > 2);
    assert!(rec.step_count() > rec.group_count());

    let path_off = dijkstra_path(&compiled.graph, start, target).unwrap();
    let mut path_rec = TraceRecorder::new();
    let path_tr = dijkstra_path_traced(&compiled.graph, start, target, &mut path_rec).unwrap();
    assert_eq!(path_off, path_tr);
    assert!(
        path_rec
            .all_events()
            .any(|ev| matches!(ev, OwnedGraphEvent::PathFound { .. }))
    );

    let catalog = AlgorithmCatalog::builtin();
    let entry = catalog.find("dijkstra").unwrap();
    let params = RunParams::from_info(entry.info, compiled.graph.node_count());
    let outcome = (entry.runner)(&compiled.graph, &compiled.positions, &params);
    assert!(!outcome.is_error);
    assert!(outcome.steps.len() > 2);
}
