use std::collections::VecDeque;

use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::{SearchPath, reconstruct_path};
use crate::graph_core::{EdgeId, Graph, NodeId};

/// Resultado da execucao de BFS (Busca em Largura) a partir de um vertice de origem.
#[derive(Debug, Clone)]
pub struct BfsResult {
    start: NodeId,
    visit_order: Vec<NodeId>,
    depths: Vec<Option<usize>>,
    prev_node: Vec<Option<NodeId>>,
    prev_edge: Vec<Option<EdgeId>>,
}

impl BfsResult {
    /// Retorna o vertice de origem usado na busca.
    #[inline]
    #[must_use]
    pub fn start(&self) -> NodeId {
        self.start
    }

    /// Retorna os vertices na ordem em que foram visitados pela busca em largura.
    #[inline]
    #[must_use]
    pub fn visit_order(&self) -> &[NodeId] {
        &self.visit_order
    }

    /// Retorna o slice completo de profundidades (numero de saltos) indexado por `NodeId::index()`.
    /// Vertices inalcancaveis possuem `None`.
    #[inline]
    #[must_use]
    pub fn depths(&self) -> &[Option<usize>] {
        &self.depths
    }

    /// Retorna a profundidade (menor numero de saltos) ate `target`, ou `None` se for inalcancavel ou invalido.
    #[must_use]
    pub fn depth(&self, target: NodeId) -> Option<usize> {
        *self.depths.get(target.index())?
    }

    /// Retorna `true` se `target` e alcancavel a partir do vertice de origem.
    #[inline]
    #[must_use]
    pub fn is_reachable(&self, target: NodeId) -> bool {
        self.depth(target).is_some()
    }

    /// Reconstroi o caminho minimo em numero de saltos da origem ate `target`, se alcancavel.
    ///
    /// O campo `total_cost` do [`SearchPath`] retornado representa o numero de saltos (`depth as f64`).
    #[must_use]
    pub fn path_to(&self, target: NodeId) -> Option<SearchPath> {
        let depth = self.depth(target)?;
        reconstruct_path(
            self.start,
            target,
            &self.prev_node,
            &self.prev_edge,
            depth as f64,
        )
    }
}

/// Executa a busca em largura (BFS) a partir de `start` em um grafo qualquer.
///
/// Explora todos os vertices alcancaveis por camadas, calculando a menor profundidade
/// (numero de saltos) e os predecessores para reconstrucao de caminhos minimos.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` nao existir no grafo.
pub fn bfs_all<N, E>(graph: &Graph<N, E>, start: NodeId) -> Result<BfsResult, SearchError> {
    run_bfs(graph, start, None)
}

/// Encontra o caminho minimo em numero de saltos entre `start` e `target` usando BFS.
///
/// Interrompe a busca antecipadamente assim que `target` e descoberto.
/// Retorna `Ok(None)` se `target` nao for alcancavel a partir de `start`.
///
/// # Erros
/// [`SearchError::NodeNotFound`] se `start` ou `target` nao existirem no grafo.
pub fn bfs_path<N, E>(
    graph: &Graph<N, E>,
    start: NodeId,
    target: NodeId,
) -> Result<Option<SearchPath>, SearchError> {
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }
    if !graph.contains_node(target) {
        return Err(SearchError::NodeNotFound(target));
    }
    if start == target {
        return Ok(Some(SearchPath::new(vec![start], Vec::new(), 0.0)));
    }

    let result = run_bfs(graph, start, Some(target))?;
    Ok(result.path_to(target))
}

fn run_bfs<N, E>(
    graph: &Graph<N, E>,
    start: NodeId,
    stop_at: Option<NodeId>,
) -> Result<BfsResult, SearchError> {
    if !graph.contains_node(start) {
        return Err(SearchError::NodeNotFound(start));
    }

    let n = graph.node_count();
    let mut visit_order = Vec::new();
    let mut depths = vec![None; n];
    let mut prev_node = vec![None; n];
    let mut prev_edge = vec![None; n];
    let mut queue = VecDeque::new();

    depths[start.index()] = Some(0);
    queue.push_back(start);

    'bfs: while let Some(node) = queue.pop_front() {
        visit_order.push(node);

        if stop_at == Some(node) {
            break;
        }

        let Some(current_depth) = depths[node.index()] else {
            continue;
        };

        for edge in graph.edges_from(node) {
            let next = edge.target();
            if depths[next.index()].is_none() {
                depths[next.index()] = Some(current_depth + 1);
                prev_node[next.index()] = Some(node);
                prev_edge[next.index()] = Some(edge.id());

                if stop_at == Some(next) {
                    visit_order.push(next);
                    break 'bfs;
                }

                queue.push_back(next);
            }
        }
    }

    Ok(BfsResult {
        start,
        visit_order,
        depths,
        prev_node,
        prev_edge,
    })
}
