use crate::graph_core::{Graph, NodeId};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Erros que podem ocorrer durante a execução do algoritmo de Dijkstra.
#[derive(Debug, Clone, PartialEq)]
pub enum DijkstraError {
    InvalidStartNode(NodeId),
    NegativeWeight {
        source: NodeId,
        target: NodeId,
        weight: f64,
    },
    NonFiniteWeight {
        source: NodeId,
        target: NodeId,
        weight: f64,
    },
    DistanceOverflow {
        source: NodeId,
        target: NodeId,
    },
}

/// Resultado da execução do algoritmo de Dijkstra.
#[derive(Debug, Clone)]
pub struct DijkstraResult {
    start: NodeId,
    distances: Vec<Option<f64>>,
    predecessors: Vec<Option<NodeId>>,
}

impl DijkstraResult {
    /// Retorna o nó de origem utilizado no algoritmo.
    pub fn start(&self) -> NodeId {
        self.start
    }

    /// Retorna a distância mínima até um nó.
    ///
    /// Retorna None quando o nó não existe no resultado
    /// ou não é alcançável a partir da origem.
    pub fn distance_to(&self, node: NodeId) -> Option<f64> {
        self.distances.get(node.index()).copied().flatten()
    }

    /// Reconstrói o caminho mínimo entre a origem e um nó.
    ///
    /// Retorna None quando o destino não é alcançável.
    /// Quando origem e destino são iguais, retorna um caminho
    /// contendo apenas o nó de origem.
    pub fn path_to(&self, destination: NodeId) -> Option<Vec<NodeId>> {
        self.distance_to(destination)?;

        let mut path = Vec::new();
        let mut current = destination;

        path.push(current);

        while current != self.start {
            let predecessor = self.predecessors.get(current.index())?.as_ref()?;

            current = *predecessor;
            path.push(current);
        }

        path.reverse();
        Some(path)
    }
}

/// Estado utilizado na fila de prioridade.
///
/// BinaryHeap é uma max-heap por padrão. A implementação de Ord
/// inverte a comparação para priorizar a menor distância.
#[derive(Debug, Clone, Copy)]
struct QueueState {
    distance: f64,
    node: NodeId,
}

impl PartialEq for QueueState {
    fn eq(&self, other: &Self) -> bool {
        self.distance.total_cmp(&other.distance) == Ordering::Equal && self.node == other.node
    }
}

impl Eq for QueueState {}

impl PartialOrd for QueueState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.node.cmp(&self.node))
    }
}

/// Executa o algoritmo de Dijkstra em um grafo.
///
/// Calcula as menores distâncias a partir do nó `start`.
///
/// Os pesos das arestas devem ser finitos e não negativos.
///
/// # Complexidade
///
/// Tempo: O((V + E) log V), considerando a fila de prioridade.
/// Espaço: O(V + E), considerando a representação do grafo e a fila.
pub fn dijkstra<N>(graph: &Graph<N, f64>, start: NodeId) -> Result<DijkstraResult, DijkstraError> {
    if !graph.contains_node(start) {
        return Err(DijkstraError::InvalidStartNode(start));
    }

    // Valida todos os pesos, inclusive os de arestas desconectadas.
    for edge in graph.edges() {
        let weight = *edge.weight();

        if !weight.is_finite() {
            return Err(DijkstraError::NonFiniteWeight {
                source: edge.source(),
                target: edge.target(),
                weight,
            });
        }

        if weight < 0.0 {
            return Err(DijkstraError::NegativeWeight {
                source: edge.source(),
                target: edge.target(),
                weight,
            });
        }
    }

    let node_count = graph.node_count();

    let mut distances = vec![None; node_count];
    let mut predecessors = vec![None; node_count];

    let mut queue = BinaryHeap::new();

    distances[start.index()] = Some(0.0);

    queue.push(QueueState {
        distance: 0.0,
        node: start,
    });

    while let Some(state) = queue.pop() {
        let current_index = state.node.index();

        // Ignora entradas antigas da fila.
        if distances[current_index] != Some(state.distance) {
            continue;
        }

        // Examina as arestas que saem do nó atual.
        for edge in graph.edges_from(state.node) {
            let neighbor = edge.target();
            let weight = *edge.weight();

            let candidate_distance = state.distance + weight;

            if !candidate_distance.is_finite() {
                return Err(DijkstraError::DistanceOverflow {
                    source: state.node,
                    target: neighbor,
                });
            }

            let neighbor_index = neighbor.index();

            let should_update = distances[neighbor_index]
                .map_or(true, |known_distance| candidate_distance < known_distance);

            if should_update {
                distances[neighbor_index] = Some(candidate_distance);
                predecessors[neighbor_index] = Some(state.node);

                queue.push(QueueState {
                    distance: candidate_distance,
                    node: neighbor,
                });
            }
        }
    }

    Ok(DijkstraResult {
        start,
        distances,
        predecessors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_path() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());
        let b = graph.add_node(());
        let c = graph.add_node(());
        let d = graph.add_node(());

        graph.add_edge(a, b, 4.0).unwrap();
        graph.add_edge(a, c, 1.0).unwrap();
        graph.add_edge(c, b, 2.0).unwrap();
        graph.add_edge(b, d, 1.0).unwrap();
        graph.add_edge(c, d, 5.0).unwrap();

        let result = dijkstra(&graph, a).unwrap();

        assert_eq!(result.distance_to(a), Some(0.0));
        assert_eq!(result.distance_to(b), Some(3.0));
        assert_eq!(result.distance_to(c), Some(1.0));
        assert_eq!(result.distance_to(d), Some(4.0));

        assert_eq!(result.path_to(d), Some(vec![a, c, b, d]));
    }

    #[test]
    fn test_unreachable_node() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());
        let b = graph.add_node(());
        let c = graph.add_node(());

        graph.add_edge(a, b, 2.0).unwrap();

        let result = dijkstra(&graph, a).unwrap();

        assert_eq!(result.distance_to(c), None);
        assert_eq!(result.path_to(c), None);
    }

    #[test]
    fn test_path_to_start() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());

        let result = dijkstra(&graph, a).unwrap();

        assert_eq!(result.distance_to(a), Some(0.0));
        assert_eq!(result.path_to(a), Some(vec![a]));
    }

    #[test]
    fn test_negative_weight_rejected() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());
        let b = graph.add_node(());

        graph.add_edge(a, b, -2.0).unwrap();

        let result = dijkstra(&graph, a);

        assert!(matches!(result, Err(DijkstraError::NegativeWeight { .. })));
    }

    #[test]
    fn test_non_finite_weight_rejected() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());
        let b = graph.add_node(());

        graph.add_edge(a, b, f64::NAN).unwrap();

        let result = dijkstra(&graph, a);

        assert!(matches!(result, Err(DijkstraError::NonFiniteWeight { .. })));
    }

    #[test]
    fn test_zero_weight() {
        let mut graph = Graph::<(), f64>::new_directed();

        let a = graph.add_node(());
        let b = graph.add_node(());
        let c = graph.add_node(());

        graph.add_edge(a, b, 0.0).unwrap();
        graph.add_edge(b, c, 2.0).unwrap();

        let result = dijkstra(&graph, a).unwrap();

        assert_eq!(result.distance_to(c), Some(2.0));
        assert_eq!(result.path_to(c), Some(vec![a, b, c]));
    }

    #[test]
    fn test_undirected_graph() {
        let mut graph = Graph::<(), f64>::new_undirected();

        let a = graph.add_node(());
        let b = graph.add_node(());

        graph.add_edge(a, b, 3.0).unwrap();

        let result = dijkstra(&graph, b).unwrap();

        assert_eq!(result.distance_to(a), Some(3.0));
        assert_eq!(result.path_to(a), Some(vec![b, a]));
    }
}
