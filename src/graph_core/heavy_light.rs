//! Heavy-Light Decomposition iterativa de uma árvore não direcionada.
//!
//! Pré-processamento e memória O(n). LCA e decomposição de um caminho usam
//! O(log n); cada subárvore ocupa um intervalo contíguo. Não contém árvore de
//! segmentos nem define uma operação de agregação: os intervalos permitem
//! conectar essa decomposição a uma estrutura de consultas escolhida pelo usuário.
//!
//! ```
//! use estruturas_de_dados2::graph_core::heavy_light::HeavyLight;
//! let hld = HeavyLight::new(4, 0, &[(0, 1), (1, 2), (1, 3)]).unwrap();
//! assert_eq!(hld.lca(2, 3), Some(1));
//! let mut path = Vec::new();
//! for segment in hld.path_segments(2, 3).unwrap() {
//!     let positions: Vec<_> = if segment.reversed {
//!         segment.range.rev().collect()
//!     } else { segment.range.collect() };
//!     path.extend(positions.into_iter().map(|i| hld.vertex_at(i).unwrap()));
//! }
//! assert_eq!(path, [2, 1, 3]);
//! ```

use std::ops::Range;

/// Falha de validação de uma árvore não vazia.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeError {
    EmptyTree,
    InvalidRoot { root: usize, len: usize },
    WrongEdgeCount { expected: usize, actual: usize },
    InvalidVertex { vertex: usize, len: usize },
    Cycle,
    Disconnected,
}
impl std::fmt::Display for TreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "árvore inválida: {self:?}")
    }
}
impl std::error::Error for TreeError {}

/// Intervalo semiaberto de posições. Se `reversed`, percorrer do fim ao começo.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PathSegment {
    pub range: Range<usize>,
    pub reversed: bool,
}

/// Decomposição imutável para vértices numerados de zero a n-1.
#[derive(Clone, Debug)]
pub struct HeavyLight {
    root: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    size: Vec<usize>,
    head: Vec<usize>,
    position: Vec<usize>,
    inverse: Vec<usize>,
}
impl HeavyLight {
    /// Valida e decompõe a árvore em O(n), sem DFS recursiva.
    ///
    /// # Errors
    /// Rejeita entrada vazia, raiz/vértice inválido, quantidade de arestas
    /// diferente de n-1, ciclos (inclusive laços/paralelas) e desconexão.
    pub fn new(n: usize, root: usize, edges: &[(usize, usize)]) -> Result<Self, TreeError> {
        if n == 0 {
            return Err(TreeError::EmptyTree);
        }
        if root >= n {
            return Err(TreeError::InvalidRoot { root, len: n });
        }
        if edges.len() != n - 1 {
            return Err(TreeError::WrongEdgeCount {
                expected: n - 1,
                actual: edges.len(),
            });
        }
        let mut adjacency = vec![Vec::new(); n];
        for (id, &(a, b)) in edges.iter().enumerate() {
            for vertex in [a, b] {
                if vertex >= n {
                    return Err(TreeError::InvalidVertex { vertex, len: n });
                }
            }
            adjacency[a].push((b, id));
            adjacency[b].push((a, id));
        }
        let mut parent = vec![usize::MAX; n];
        let mut parent_edge = vec![None; n];
        let mut depth = vec![0; n];
        let mut order = Vec::with_capacity(n);
        let mut stack = vec![root];
        parent[root] = root;
        while let Some(v) = stack.pop() {
            order.push(v);
            for &(next, edge) in &adjacency[v] {
                if Some(edge) == parent_edge[v] {
                    continue;
                }
                if parent[next] != usize::MAX {
                    return Err(TreeError::Cycle);
                }
                parent[next] = v;
                parent_edge[next] = Some(edge);
                depth[next] = depth[v] + 1;
                stack.push(next);
            }
        }
        if order.len() != n {
            return Err(TreeError::Disconnected);
        }
        let mut size = vec![1; n];
        let mut heavy = vec![None; n];
        for &v in order.iter().rev() {
            for &(child, _) in &adjacency[v] {
                if parent[child] == v && child != v {
                    size[v] += size[child];
                    if heavy[v].is_none_or(|old| size[child] > size[old]) {
                        heavy[v] = Some(child);
                    }
                }
            }
        }
        let mut head = vec![0; n];
        let mut position = vec![0; n];
        let mut inverse = Vec::with_capacity(n);
        let mut pending = vec![(root, root)];
        while let Some((mut v, chain)) = pending.pop() {
            loop {
                head[v] = chain;
                position[v] = inverse.len();
                inverse.push(v);
                for &(child, _) in &adjacency[v] {
                    if parent[child] == v && Some(child) != heavy[v] {
                        pending.push((child, child));
                    }
                }
                if let Some(next) = heavy[v] {
                    v = next;
                } else {
                    break;
                }
            }
        }
        Ok(Self {
            root,
            parent,
            depth,
            size,
            head,
            position,
            inverse,
        })
    }
    /// Número de vértices.
    pub fn len(&self) -> usize {
        self.parent.len()
    }
    /// Uma árvore construída com sucesso nunca é vazia.
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }
    /// Raiz escolhida na construção.
    pub fn root(&self) -> usize {
        self.root
    }
    /// Posição de um vértice na linearização, em O(1).
    pub fn position(&self, vertex: usize) -> Option<usize> {
        self.position.get(vertex).copied()
    }
    /// Vértice em uma posição da linearização, em O(1).
    pub fn vertex_at(&self, position: usize) -> Option<usize> {
        self.inverse.get(position).copied()
    }
    /// Intervalo contíguo da subárvore, incluindo o próprio vértice, em O(1).
    pub fn subtree_range(&self, vertex: usize) -> Option<Range<usize>> {
        let start = self.position(vertex)?;
        Some(start..start + self.size[vertex])
    }
    /// Menor ancestral comum em O(log n), ou None para vértice inválido.
    pub fn lca(&self, mut a: usize, mut b: usize) -> Option<usize> {
        if a >= self.len() || b >= self.len() {
            return None;
        }
        while self.head[a] != self.head[b] {
            if self.depth[self.head[a]] >= self.depth[self.head[b]] {
                a = self.parent[self.head[a]];
            } else {
                b = self.parent[self.head[b]];
            }
        }
        Some(if self.depth[a] <= self.depth[b] { a } else { b })
    }
    /// Segmentos na ordem exata de a até b, ambos incluídos, em O(log n).
    /// A orientação permite também agregações não comutativas. Nenhum vértice
    /// aparece duas vezes. A saída ocupa O(log n), e None indica índice inválido.
    pub fn path_segments(&self, mut a: usize, mut b: usize) -> Option<Vec<PathSegment>> {
        if a >= self.len() || b >= self.len() {
            return None;
        }
        let (mut prefix, mut suffix) = (Vec::new(), Vec::new());
        while self.head[a] != self.head[b] {
            if self.depth[self.head[a]] >= self.depth[self.head[b]] {
                prefix.push(PathSegment {
                    range: self.position[self.head[a]]..self.position[a] + 1,
                    reversed: true,
                });
                a = self.parent[self.head[a]];
            } else {
                suffix.push(PathSegment {
                    range: self.position[self.head[b]]..self.position[b] + 1,
                    reversed: false,
                });
                b = self.parent[self.head[b]];
            }
        }
        let reversed = self.depth[a] >= self.depth[b];
        let (left, right) = if reversed { (b, a) } else { (a, b) };
        prefix.push(PathSegment {
            range: self.position[left]..self.position[right] + 1,
            reversed,
        });
        prefix.extend(suffix.into_iter().rev());
        Some(prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::{HeavyLight, TreeError};
    use std::collections::VecDeque;

    fn check(n: usize, root: usize, edges: &[(usize, usize)]) {
        let h = HeavyLight::new(n, root, edges).unwrap();
        assert_eq!(h.len(), n);
        assert_eq!(h.root(), root);
        let mut adjacency = vec![Vec::new(); n];
        for &(a, b) in edges {
            adjacency[a].push(b);
            adjacency[b].push(a);
        }
        let mut parent = vec![usize::MAX; n];
        parent[root] = root;
        let mut queue = VecDeque::from([root]);
        while let Some(v) = queue.pop_front() {
            for &to in &adjacency[v] {
                if parent[to] == usize::MAX {
                    parent[to] = v;
                    queue.push_back(to);
                }
            }
        }
        for a in 0..n {
            assert_eq!(h.vertex_at(h.position(a).unwrap()), Some(a));
            let mut ancestors = vec![a];
            while *ancestors.last().unwrap() != root {
                ancestors.push(parent[*ancestors.last().unwrap()]);
            }
            for b in 0..n {
                let mut tail = Vec::new();
                let mut ancestor = b;
                while !ancestors.contains(&ancestor) {
                    tail.push(ancestor);
                    ancestor = parent[ancestor];
                }
                let cut = ancestors.iter().position(|&v| v == ancestor).unwrap();
                let mut expected = ancestors[..=cut].to_vec();
                expected.extend(tail.into_iter().rev());
                let mut actual = Vec::new();
                for part in h.path_segments(a, b).unwrap() {
                    let positions: Vec<_> = if part.reversed {
                        part.range.rev().collect()
                    } else {
                        part.range.collect()
                    };
                    actual.extend(positions.into_iter().map(|p| h.vertex_at(p).unwrap()));
                }
                assert_eq!(actual, expected, "root={root} a={a} b={b} edges={edges:?}");
                assert_eq!(h.lca(a, b), Some(ancestor));
            }
            let mut expected = Vec::new();
            for (original, _) in parent.iter().enumerate() {
                let mut v = original;
                while v != a && v != root {
                    v = parent[v];
                }
                if v == a {
                    expected.push(original);
                }
            }
            let mut actual: Vec<_> = h
                .subtree_range(a)
                .unwrap()
                .map(|p| h.vertex_at(p).unwrap())
                .collect();
            actual.sort_unstable();
            assert_eq!(actual, expected);
        }
        assert_eq!(h.lca(0, n), None);
        assert_eq!(h.path_segments(n, 0), None);
        assert_eq!(h.subtree_range(n), None);
    }
    #[test]
    fn all_increasing_parent_trees_up_to_seven_vertices() {
        for n in 1usize..=7 {
            let count: usize = (1..n).product();
            for code in 0..count {
                let mut digits = code;
                let edges: Vec<_> = (1..n)
                    .map(|v| {
                        let p = digits % v;
                        digits /= v;
                        (p, v)
                    })
                    .collect();
                check(n, code % n, &edges);
            }
        }
    }
    #[test]
    fn stars_and_large_chain_without_recursive_dfs() {
        let star: Vec<_> = (1..50).map(|v| (0, v)).collect();
        check(50, 0, &star);
        check(50, 17, &star);
        let n = 100_000;
        let chain: Vec<_> = (1..n).map(|v| (v - 1, v)).collect();
        for root in [0, n - 1] {
            let h = HeavyLight::new(n, root, &chain).unwrap();
            assert_eq!(h.path_segments(0, n - 1).unwrap().len(), 1);
            assert_eq!(h.lca(0, n - 1), Some(root));
            assert_eq!(h.subtree_range(root), Some(0..n));
        }
    }
    #[test]
    fn malformed_graphs_are_rejected() {
        assert!(matches!(
            HeavyLight::new(0, 0, &[]),
            Err(TreeError::EmptyTree)
        ));
        assert!(matches!(
            HeavyLight::new(1, 1, &[]),
            Err(TreeError::InvalidRoot { .. })
        ));
        assert!(matches!(
            HeavyLight::new(2, 0, &[]),
            Err(TreeError::WrongEdgeCount { .. })
        ));
        assert!(matches!(
            HeavyLight::new(2, 0, &[(0, 2)]),
            Err(TreeError::InvalidVertex { .. })
        ));
        assert!(matches!(
            HeavyLight::new(2, 0, &[(0, 0)]),
            Err(TreeError::Cycle)
        ));
        assert!(matches!(
            HeavyLight::new(3, 0, &[(0, 1), (0, 1)]),
            Err(TreeError::Cycle)
        ));
        assert!(matches!(
            HeavyLight::new(4, 3, &[(0, 1), (1, 2), (2, 0)]),
            Err(TreeError::Disconnected)
        ));
    }
}
