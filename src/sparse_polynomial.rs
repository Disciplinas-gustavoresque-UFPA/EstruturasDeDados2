//! Polinômios em uma variável com coeficientes i64.
//! Operações verificadas devolvem None se um resultado intermediário não couber.
use std::collections::BTreeMap;

/// Armazena somente coeficientes não nulos, por expoente crescente.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Polynomial(BTreeMap<u32, i64>);
impl Polynomial {
    pub fn from_terms(terms: impl IntoIterator<Item = (u32, i64)>) -> Option<Self> {
        let mut result = Self::default();
        for (e, c) in terms {
            result.accumulate(e, c)?
        }
        Some(result)
    }
    fn accumulate(&mut self, e: u32, c: i64) -> Option<()> {
        let value = self.coefficient(e).checked_add(c)?;
        if value == 0 {
            self.0.remove(&e);
        } else {
            self.0.insert(e, value);
        }
        Some(())
    }
    pub fn coefficient(&self, e: u32) -> i64 {
        self.0.get(&e).copied().unwrap_or(0)
    }
    /// O polinômio zero não tem grau.
    pub fn degree(&self) -> Option<u32> {
        self.0.last_key_value().map(|(&e, _)| e)
    }
}
#[test]
fn canonical() {
    let p = Polynomial::from_terms([(2, 4), (2, -4), (9, 0)]).unwrap();
    assert_eq!(p.degree(), None);
    assert!(Polynomial::from_terms([(0, i64::MAX), (0, 1)]).is_none());
}
