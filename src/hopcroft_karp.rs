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
