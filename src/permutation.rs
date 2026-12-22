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
