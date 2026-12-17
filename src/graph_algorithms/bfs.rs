use std::collections::{HashMap, VecDeque};

use crate::graph_core::{Graph, GraphError, NodeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BfsResult {
    pub visited: Vec<NodeId>,
    pub distances: HashMap<NodeId, usize>,
    pub predecessors: HashMap<NodeId, Option<NodeId>>,
}

impl BfsResult {
    #[must_use]
    pub fn distance(&self, node: NodeId) -> Option<usize> {
        self.distances.get(&node).copied()
    }

    #[must_use]
    pub fn predecessor(&self, node: NodeId) -> Option<Option<NodeId>> {
        self.predecessors.get(&node).copied()
    }
}

pub fn bfs<N, E>(graph: &Graph<N, E>, start: NodeId) -> Result<BfsResult, GraphError> {
    if !graph.contains_node(start) {
        return Err(GraphError::NodeNotFound(start));
    }

    let mut queue = VecDeque::from([start]);
    let mut distances = HashMap::new();
    let mut predecessors = HashMap::new();
    let mut visited = Vec::new();

    distances.insert(start, 0);
    predecessors.insert(start, None);

    while let Some(node) = queue.pop_front() {
        visited.push(node);

        for neighbor in graph.neighbors(node) {
            if distances.contains_key(&neighbor) {
                continue;
            }

            distances.insert(neighbor, distances[&node] + 1);
            predecessors.insert(neighbor, Some(node));
            queue.push_back(neighbor);
        }
    }

    Ok(BfsResult {
        visited,
        distances,
        predecessors,
    })
}

#[must_use]
pub fn reconstruct_path(
    result: &BfsResult,
    start: NodeId,
    target: NodeId,
) -> Option<Vec<NodeId>> {
    if result.distance(start).is_none() || result.distance(target).is_none() {
        return None;
    }

    let mut path = Vec::new();
    let mut current = target;

    loop {
        path.push(current);
        if current == start {
            path.reverse();
            return Some(path);
        }

        current = match result.predecessors.get(&current).copied() {
            Some(Some(parent)) => parent,
            _ => return None,
        };
    }
}
