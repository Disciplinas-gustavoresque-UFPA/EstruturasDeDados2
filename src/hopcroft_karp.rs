//! Emparelhamento bipartido com numeração local a cada lado, iniciada em zero.
#[derive(Debug, Clone)]
pub struct Bipartite {
    edges: Vec<Vec<usize>>,
    right: usize,
}
impl Bipartite {
    /// Arestas repetidas são permitidas e contam para o custo de percurso.
    pub fn new(left: usize, right: usize, edges: &[(usize, usize)]) -> Option<Self> {
        let mut adj = vec![vec![]; left];
        for &(u, v) in edges {
            if v >= right {
                return None;
            }
            adj.get_mut(u)?.push(v);
        }
        Some(Self { edges: adj, right })
    }
    pub fn sizes(&self) -> (usize, usize) {
        (self.edges.len(), self.right)
    }
}
#[test]
fn domains() {
    assert!(Bipartite::new(1, 2, &[(1, 0)]).is_none());
    assert!(Bipartite::new(2, 1, &[(0, 1)]).is_none());
    assert_eq!(Bipartite::new(2, 0, &[]).unwrap().sizes(), (2, 0));
}

impl Bipartite {
    pub fn transpose(&self) -> Self {
        let mut edges = vec![vec![]; self.right];
        for (u, row) in self.edges.iter().enumerate() {
            for &v in row {
                edges[v].push(u)
            }
        }
        Self {
            edges,
            right: self.edges.len(),
        }
    }
}
#[test]
fn reverse() {
    let g = Bipartite::new(1, 3, &[(0, 2)]).unwrap().transpose();
    assert_eq!(g.edges, [vec![], vec![], vec![0]]);
}

#[derive(Debug, Clone)]
pub struct Matching {
    left: Vec<Option<usize>>,
    right: Vec<Option<usize>>,
}
impl Matching {
    pub fn pairs(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.left
            .iter()
            .enumerate()
            .filter_map(|(u, &v)| v.map(|v| (u, v)))
    }
}
impl Bipartite {
    /// Solução inicial maximal, possivelmente de cardinalidade inferior à ótima.
    pub fn greedy(&self) -> Matching {
        let mut m = Matching {
            left: vec![None; self.edges.len()],
            right: vec![None; self.right],
        };
        for (u, row) in self.edges.iter().enumerate() {
            if let Some(&v) = row.iter().find(|&&v| m.right[v].is_none()) {
                m.left[u] = Some(v);
                m.right[v] = Some(u);
            }
        }
        m
    }
}
#[test]
fn greedy_trap() {
    let g = Bipartite::new(2, 2, &[(0, 0), (0, 1), (1, 0)]).unwrap();
    assert_eq!(g.greedy().pairs().count(), 1);
}

impl Bipartite {
    pub fn is_matching(&self, pairs: &[(usize, usize)]) -> bool {
        let mut used = vec![false; self.right];
        let mut seen = vec![false; self.edges.len()];
        pairs.iter().all(|&(u, v)| {
            u < seen.len()
                && !std::mem::replace(&mut seen[u], true)
                && self.edges[u].contains(&v)
                && !std::mem::replace(&mut used[v], true)
        })
    }
}
#[test]
fn conflicts() {
    let g = Bipartite::new(2, 1, &[(0, 0), (1, 0)]).unwrap();
    assert!(!g.is_matching(&[(0, 0), (1, 0)]));
    assert!(!g.is_matching(&[(0, usize::MAX)]));
    assert!(g.is_matching(&[(1, 0)]));
}

impl Bipartite {
    // Cada camada conta uma aresta até a direita e, se necessário, o retorno pelo par.
    fn layers(&self, m: &Matching) -> (Vec<usize>, usize) {
        let mut dist = vec![usize::MAX; self.edges.len()];
        let mut queue = std::collections::VecDeque::new();
        for (u, partner) in m.left.iter().enumerate() {
            if partner.is_none() {
                dist[u] = 0;
                queue.push_back(u)
            }
        }
        let mut limit = usize::MAX;
        while let Some(u) = queue.pop_front() {
            if dist[u] >= limit {
                continue;
            }
            for &v in &self.edges[u] {
                match m.right[v] {
                    None => limit = dist[u] + 1,
                    Some(w) if dist[w] == usize::MAX => {
                        dist[w] = dist[u] + 1;
                        queue.push_back(w)
                    }
                    _ => {}
                }
            }
        }
        (dist, limit)
    }
    /// Número de arestas de um caminho aumentante mínimo após a etapa gulosa.
    pub fn greedy_distance(&self) -> Option<usize> {
        let (_, d) = self.layers(&self.greedy());
        (d != usize::MAX).then(|| 2 * d - 1)
    }
}
#[test]
fn alternating_distance() {
    let g = Bipartite::new(2, 2, &[(0, 0), (0, 1), (1, 0)]).unwrap();
    assert_eq!(g.greedy_distance(), Some(3));
    assert_eq!(Bipartite::new(0, 0, &[]).unwrap().greedy_distance(), None);
}

impl Bipartite {
    /// Emparelhamento máximo em O((V+E) √V), com O(V) de memória auxiliar.
    pub fn maximum(&self) -> Matching {
        let mut m = self.greedy();
        loop {
            let (mut dist, limit) = self.layers(&m);
            if limit == usize::MAX {
                return m;
            }
            let mut next = vec![0; self.edges.len()];
            for start in 0..self.edges.len() {
                if m.left[start].is_some() {
                    continue;
                }
                let mut stack = vec![start];
                while let Some(&u) = stack.last() {
                    let Some(&v) = self.edges[u].get(next[u]) else {
                        dist[u] = usize::MAX;
                        stack.pop();
                        continue;
                    };
                    next[u] += 1;
                    match m.right[v] {
                        Some(w) if dist[u] + 1 < limit && dist[w] == dist[u] + 1 => stack.push(w),
                        None if dist[u] + 1 == limit => {
                            // O antigo parceiro de cada vértice passa ao anterior na pilha.
                            let mut free = v;
                            while let Some(w) = stack.pop() {
                                dist[w] = usize::MAX;
                                m.right[free] = Some(w);
                                if let Some(old) = m.left[w].replace(free) {
                                    free = old
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
#[test]
fn reroute() {
    let g = Bipartite::new(2, 2, &[(0, 0), (0, 1), (1, 0)]).unwrap();
    assert_eq!(g.maximum().pairs().collect::<Vec<_>>(), [(0, 1), (1, 0)]);
}

impl Matching {
    pub fn unmatched(&self) -> (Vec<usize>, Vec<usize>) {
        let free = |side: &[Option<usize>]| {
            side.iter()
                .enumerate()
                .filter_map(|(i, v)| v.is_none().then_some(i))
                .collect()
        };
        (free(&self.left), free(&self.right))
    }
}
#[test]
fn isolated() {
    assert_eq!(
        Bipartite::new(2, 3, &[(1, 2)])
            .unwrap()
            .maximum()
            .unmatched(),
        (vec![0], vec![0, 1])
    );
}

impl Bipartite {
    /// Devolve os índices escolhidos de cada lado.
    pub fn minimum_vertex_cover(&self) -> (Vec<usize>, Vec<usize>) {
        let m = self.maximum();
        let (dist, _) = self.layers(&m);
        // Na ausência de caminhos aumentantes, as camadas percorrem toda a
        // região alternante Z. A cobertura é (L menos Z) união (R interseção Z).
        let l = (0..self.edges.len())
            .filter(|&u| dist[u] == usize::MAX)
            .collect();
        let r = (0..self.right)
            .filter(|&v| m.right[v].is_some_and(|u| dist[u] != usize::MAX))
            .collect();
        (l, r)
    }
}
#[test]
fn star() {
    let g = Bipartite::new(3, 1, &[(0, 0), (1, 0), (2, 0)]).unwrap();
    assert_eq!(g.minimum_vertex_cover(), (vec![], vec![0]));
}

impl Bipartite {
    pub fn maximum_independent_set(&self) -> (Vec<usize>, Vec<usize>) {
        let (l, r) = self.minimum_vertex_cover();
        let complement = |n: usize, selected: Vec<usize>| {
            let mut keep = vec![true; n];
            for i in selected {
                keep[i] = false
            }
            (0..n).filter(|&i| keep[i]).collect()
        };
        (complement(self.edges.len(), l), complement(self.right, r))
    }
}
#[test]
fn independent() {
    let g = Bipartite::new(2, 2, &[(1, 1)]).unwrap();
    assert_eq!(g.maximum_independent_set(), (vec![0], vec![0, 1]));
}

impl Bipartite {
    /// Quando não há saturação, devolve S e sua vizinhança com |N(S)| menor que |S|.
    pub fn hall_witness(&self) -> Option<(Vec<usize>, Vec<usize>)> {
        let (cover, neighbors) = self.minimum_vertex_cover();
        let mut selected = vec![true; self.edges.len()];
        for u in cover {
            selected[u] = false
        }
        let subset: Vec<_> = (0..selected.len()).filter(|&i| selected[i]).collect();
        (subset.len() > neighbors.len()).then_some((subset, neighbors))
    }
}
#[test]
fn hall() {
    let g = Bipartite::new(3, 3, &[(0, 0), (1, 0), (2, 2)]).unwrap();
    assert_eq!(g.hall_witness(), Some((vec![0, 1], vec![0])));
    assert!(
        Bipartite::new(1, 2, &[(0, 1)])
            .unwrap()
            .hall_witness()
            .is_none()
    );
}

impl Bipartite {
    /// None se algum vértice estiver isolado.
    pub fn minimum_edge_cover(&self) -> Option<Vec<(usize, usize)>> {
        let m = self.maximum();
        let mut result: Vec<_> = m.pairs().collect();
        let (left, right) = m.unmatched();
        for u in left {
            result.push((u, *self.edges[u].first()?))
        }
        let rev = self.transpose();
        for v in right {
            result.push((*rev.edges[v].first()?, v))
        }
        Some(result)
    }
}
#[test]
fn edge_cover() {
    let g = Bipartite::new(2, 1, &[(0, 0), (1, 0)]).unwrap();
    assert_eq!(g.minimum_edge_cover().unwrap().len(), 2);
    assert!(
        Bipartite::new(0, 1, &[])
            .unwrap()
            .minimum_edge_cover()
            .is_none()
    );
}

#[test]
fn brute_force() {
    fn optimum(rows: &[Vec<usize>], used: usize) -> usize {
        let Some((row, rest)) = rows.split_first() else {
            return 0;
        };
        let mut best = optimum(rest, used);
        for &v in row {
            if used & (1 << v) == 0 {
                best = best.max(1 + optimum(rest, used | 1 << v));
            }
        }
        best
    }
    for mask in 0..512 {
        let edges: Vec<_> = (0..9)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| (i / 3, i % 3))
            .collect();
        let g = Bipartite::new(3, 3, &edges).unwrap();
        let pairs: Vec<_> = g.maximum().pairs().collect();
        assert!(g.is_matching(&pairs));
        assert_eq!(pairs.len(), optimum(&g.edges, 0));
    }
}

#[test]
fn certificates() {
    for mask in 0..256 {
        let edges: Vec<_> = (0..8)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| (i / 2, i % 2))
            .collect();
        let g = Bipartite::new(4, 2, &edges).unwrap();
        let (l, r) = g.minimum_vertex_cover();
        assert_eq!(l.len() + r.len(), g.maximum().pairs().count());
        assert!(edges.iter().all(|(u, v)| l.contains(u) || r.contains(v)));
        let (s, n) = g.hall_witness().unwrap();
        assert!(s.len() > n.len());
        for v in 0..2 {
            assert_eq!(n.contains(&v), s.iter().any(|&u| g.edges[u].contains(&v)));
        }
    }
}

#[test]
fn long_chain() {
    let n = 10000;
    let mut edges: Vec<_> = (0..n - 1).flat_map(|i| [(i, i), (i, i + 1)]).collect();
    edges.push((n - 1, 0));
    let g = Bipartite::new(n, n, &edges).unwrap();
    assert_eq!(g.greedy_distance(), Some(2 * n - 1));
    assert_eq!(g.maximum().pairs().count(), n);
}

#[test]
fn phases() {
    let edges = [
        (0, 0),
        (0, 0),
        (0, 1),
        (1, 0),
        (2, 2),
        (2, 3),
        (3, 3),
        (3, 4),
        (4, 2),
    ];
    let g = Bipartite::new(5, 5, &edges).unwrap();
    assert_eq!(g.greedy_distance(), Some(3));
    assert_eq!(g.maximum().pairs().count(), 5);
    assert_eq!(g.transpose().maximum().pairs().count(), 5);
}
