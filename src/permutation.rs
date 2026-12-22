//! Permutações de 0..n. O elemento de índice i vai para image[i].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permutation(Vec<usize>);
impl Permutation {
    /// Rejeita destinos repetidos ou fora do domínio em O(n).
    pub fn new(image: Vec<usize>) -> Option<Self> {
        let mut seen = vec![false; image.len()];
        for &i in &image {
            if std::mem::replace(seen.get_mut(i)?, true) {
                return None;
            }
        }
        Some(Self(image))
    }
    pub fn image(&self) -> &[usize] {
        &self.0
    }
}
#[test]
fn bijection() {
    assert!(Permutation::new(vec![1, 1]).is_none());
    assert!(Permutation::new(vec![usize::MAX]).is_none());
    assert_eq!(Permutation::new(vec![1, 0]).unwrap().image(), [1, 0]);
}

impl Permutation {
    /// Cada ciclo começa pelo menor índice. Tempo e espaço O(n).
    pub fn cycles(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.0.len()];
        let mut result = Vec::new();
        for mut i in 0..self.0.len() {
            if seen[i] {
                continue;
            }
            let mut cycle = Vec::new();
            while !seen[i] {
                seen[i] = true;
                cycle.push(i);
                i = self.0[i];
            }
            result.push(cycle);
        }
        result
    }
}
#[test]
fn decomposition() {
    assert_eq!(
        Permutation::new(vec![2, 1, 3, 0]).unwrap().cycles(),
        [vec![0, 2, 3], vec![1]]
    );
}
