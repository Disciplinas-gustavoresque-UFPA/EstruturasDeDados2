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
