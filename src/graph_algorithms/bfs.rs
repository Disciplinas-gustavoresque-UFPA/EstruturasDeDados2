use crate::graph_algorithms::result::{SearchPath, reconstruct_path};
use crate::graph_core::{EdgeId, NodeId};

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
