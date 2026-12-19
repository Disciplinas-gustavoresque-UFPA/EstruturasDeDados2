//! Resultado do Floyd–Warshall: a tabela de distâncias e a de predecessores.

use crate::graph_core::NodeId;
use std::num::NonZeroU32;

/// Um vértice da tabela de predecessores, guardado em 4 bytes: o número do
/// vértice mais 1. O 0 fica livre para "nenhum vértice anterior", e o
/// `Option` aproveita esse 0 sem gastar espaço a mais: `Option<Predecessor>`
/// ocupa 4 bytes, contra 16 de um `Option<NodeId>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Predecessor(NonZeroU32);

impl Predecessor {
    /// Guarda `node`. Sempre cabe: as tabelas n × n só existem se n × n cabe
    /// num `usize`, então n < 2³², e o número do vértice mais 1 cabe num `u32`.
    pub(super) fn new(node: NodeId) -> Self {
        let plus_one = u32::try_from(node.index() + 1).expect("com tabelas n × n, n < 2³²");
        Self(NonZeroU32::new(plus_one).expect("o número do vértice mais 1 nunca é 0"))
    }

    /// O vértice guardado.
    pub(super) fn node(self) -> NodeId {
        NodeId::new(self.0.get() as usize - 1)
    }
}

/// Menores distâncias entre todos os pares de vértices, com os caminhos.
///
/// É o que [`floyd_warshall`](super::floyd_warshall) devolve. Os vértices são
/// os `NodeId` do grafo de origem; um `NodeId` que não existe nele (de outro
/// grafo, por exemplo) dá `None` em todos os métodos, nunca um `panic`.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortestPaths {
    /// Número de vértices `n` (cada tabela tem `n × n` casas).
    pub(super) node_count: usize,
    /// Tabela `n × n` guardada linha após linha: a casa `i * n + j` é a menor
    /// distância de `i` até `j` (`f64::INFINITY` quando não há caminho).
    pub(super) distances: Vec<f64>,
    /// Matriz de predecessores do livro (Π): a casa `i * n + j` é o vértice
    /// que vem logo antes de `j` no menor caminho de `i` até `j`, guardado em
    /// 4 bytes ([`Predecessor`]).
    pub(super) predecessors: Vec<Option<Predecessor>>,
}

impl ShortestPaths {
    /// Número de vértices do grafo de origem.
    ///
    /// Complexidade: O(1).
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// Menor distância de `source` até `target`.
    ///
    /// A distância de um vértice até ele mesmo é 0. Devolve `None` quando não
    /// há caminho ou quando um dos dois vértices não existe no grafo.
    ///
    /// Complexidade: O(1).
    pub fn distance(&self, source: NodeId, target: NodeId) -> Option<f64> {
        let distance = *self.distances_from(source)?.get(target.index())?;
        if distance.is_finite() {
            Some(distance)
        } else {
            None
        }
    }

    /// Um menor caminho de `source` até `target`: a lista dos vértices, das
    /// duas pontas inclusive, sem repetir vértice.
    ///
    /// O caminho de um vértice até ele mesmo é só ele. Se houver mais de um
    /// menor caminho, devolve um deles. Devolve `None` nos mesmos casos de
    /// [`distance`](Self::distance).
    ///
    /// Complexidade: O(tamanho do caminho), no máximo O(n): o caminho é
    /// remontado de trás para a frente, de predecessor em predecessor.
    pub fn path(&self, source: NodeId, target: NodeId) -> Option<Vec<NodeId>> {
        self.distance(source, target)?; // ids válidos e existe caminho
        let row = source.index() * self.node_count;
        let mut path = vec![target];
        let mut current = target;
        while current != source {
            // Proteção: um caminho simples tem no máximo n vértices.
            if path.len() >= self.node_count {
                return None;
            }
            current = self.predecessors[row + current.index()]?.node();
            path.push(current);
        }
        path.reverse();
        Some(path)
    }

    /// Todas as menores distâncias a partir de `source`, na ordem dos
    /// vértices: a posição `j` é a distância até o vértice de índice `j`, e
    /// `f64::INFINITY` quer dizer "sem caminho".
    ///
    /// Devolve `None` se `source` não existe no grafo.
    ///
    /// Complexidade: O(1), porque devolve um pedaço da tabela, sem copiar.
    pub fn distances_from(&self, source: NodeId) -> Option<&[f64]> {
        let n = self.node_count;
        if source.index() >= n {
            return None;
        }
        let start = source.index() * n;
        Some(&self.distances[start..start + n])
    }
}
