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
#[cfg(test)]
fn polynomial(terms: impl IntoIterator<Item = (u32, i64)>) -> Result<Polynomial, &'static str> {
    Polynomial::from_terms(terms).ok_or("Estouro ao construir o polinômio de teste")
}

#[test]
fn canonical() -> Result<(), &'static str> {
    let p = polynomial([(2, 4), (2, -4), (9, 0)])?;
    assert_eq!(p.degree(), None);
    assert!(Polynomial::from_terms([(0, i64::MAX), (0, 1)]).is_none());
    Ok(())
}

impl Polynomial {
    pub fn evaluate(&self, x: i64) -> Option<i64> {
        let mut prev = self.degree().unwrap_or(0);
        let mut value = 0i64;
        for (&e, &c) in self.0.iter().rev() {
            value = value
                .checked_mul(x.checked_pow(prev - e)?)?
                .checked_add(c)?;
            prev = e;
        }
        value.checked_mul(x.checked_pow(prev)?)
    }
}
#[test]
fn gaps() -> Result<(), &'static str> {
    let p = polynomial([(u32::MAX, 2), (1, 3)])?;
    assert_eq!(p.evaluate(-1), Some(-5));
    assert_eq!(p.evaluate(2), None);
    assert_eq!(p.evaluate(0), Some(0));
    Ok(())
}

impl Polynomial {
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        let mut sum = self.clone();
        for (&e, &c) in &other.0 {
            sum.accumulate(e, c)?
        }
        Some(sum)
    }
}
#[test]
fn cancellation() -> Result<(), &'static str> {
    let a = polynomial([(3, 2)])?;
    let b = polynomial([(3, -2), (2, 8)])?;
    assert_eq!(
        a.checked_add(&b)
            .ok_or("Operação polinomial válida retornou None")?
            .degree(),
        Some(2)
    );
    Ok(())
}

impl Polynomial {
    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        let mut diff = self.clone();
        diff.subtract_scaled(other, 0, 1)?;
        Some(diff)
    }

    // O destino é sempre temporário e descartado se algum termo transbordar.
    fn subtract_scaled(&mut self, other: &Self, shift: u32, scale: i64) -> Option<()> {
        for (&e, &c) in &other.0 {
            let degree = e.checked_add(shift)?;
            let value = self
                .coefficient(degree)
                .checked_sub(c.checked_mul(scale)?)?;
            if value == 0 {
                self.0.remove(&degree);
            } else {
                self.0.insert(degree, value);
            }
        }
        Some(())
    }
}
#[test]
fn minimum() -> Result<(), &'static str> {
    let p = polynomial([(1, i64::MIN)])?;
    assert_eq!(p.checked_sub(&p), Some(Polynomial::default()));
    assert!(Polynomial::default().checked_sub(&p).is_none());
    Ok(())
}

impl Polynomial {
    /// Multiplica por c vezes x elevado a e.
    pub fn shift_scale(&self, e: u32, c: i64) -> Option<Self> {
        if c == 0 {
            return Some(Self::default());
        }
        let mut p = Self::default();
        for (&j, &v) in &self.0 {
            p.0.insert(j.checked_add(e)?, v.checked_mul(c)?);
        }
        Some(p)
    }
}
#[test]
fn degree_limit() -> Result<(), &'static str> {
    let p = polynomial([(u32::MAX, 1)])?;
    assert!(p.shift_scale(1, 1).is_none());
    assert_eq!(p.shift_scale(1, 0), Some(Polynomial::default()));
    Ok(())
}

impl Polynomial {
    pub fn checked_mul(&self, other: &Self) -> Option<Self> {
        let mut product = Self::default();
        for (&e, &c) in &self.0 {
            for (&j, &v) in &other.0 {
                product.accumulate(e.checked_add(j)?, c.checked_mul(v)?)?
            }
        }
        Some(product)
    }
}
#[test]
fn difference_of_squares() -> Result<(), &'static str> {
    let p = polynomial([(1, 1), (0, -1)])?;
    let q = polynomial([(1, 1), (0, 1)])?;
    assert_eq!(p.checked_mul(&q), Polynomial::from_terms([(2, 1), (0, -1)]));
    Ok(())
}

impl Polynomial {
    pub fn derivative(&self) -> Option<Self> {
        let mut p = Self::default();
        for (&e, &v) in self.0.range(1..) {
            p.0.insert(e - 1, v.checked_mul(i64::from(e))?);
        }
        Some(p)
    }
}
#[test]
fn derivative() -> Result<(), &'static str> {
    let p = polynomial([(0, 7), (5, 2)])?;
    assert_eq!(p.derivative(), Polynomial::from_terms([(4, 10)]));
    Ok(())
}

impl Polynomial {
    /// Primitiva com constante zero. Rejeita coeficientes fracionários.
    pub fn integral(&self) -> Option<Self> {
        let mut p = Self::default();
        for (&e, &v) in &self.0 {
            let j = e.checked_add(1)?;
            let divisor = i64::from(j);
            if v % divisor != 0 {
                return None;
            }
            p.0.insert(j, v / divisor);
        }
        Some(p)
    }
}
#[test]
fn primitive() -> Result<(), &'static str> {
    let p = polynomial([(2, -6)])?;
    assert_eq!(
        p.integral()
            .ok_or("A primitiva de −6x² deve ser inteira")?
            .derivative(),
        Some(p)
    );
    assert!(polynomial([(1, 1)])?.integral().is_none());
    Ok(())
}

impl Polynomial {
    /// Expoente zero devolve um, inclusive para a base zero.
    pub fn power(&self, mut n: u32) -> Option<Self> {
        let mut out = Self::from_terms([(0, 1)])?;
        let mut factor = std::borrow::Cow::Borrowed(self);
        while n > 0 {
            if n & 1 != 0 {
                out = out.checked_mul(&factor)?
            }
            n >>= 1;
            if n > 0 {
                factor = std::borrow::Cow::Owned(factor.checked_mul(&factor)?)
            }
        }
        Some(out)
    }
}
#[test]
fn binomial() -> Result<(), &'static str> {
    let p = polynomial([(1, 1), (0, 1)])?;
    assert_eq!(
        p.power(5)
            .ok_or("Os coeficientes binomiais devem caber em i64")?
            .coefficient(2),
        10
    );
    assert_eq!(
        Polynomial::default()
            .power(0)
            .ok_or("Operação polinomial válida retornou None")?
            .coefficient(0),
        1
    );
    Ok(())
}

impl Polynomial {
    /// Substitui x por inner.
    pub fn compose(&self, inner: &Self) -> Option<Self> {
        let mut out = Self::default();
        let mut prev = self.degree().unwrap_or(0);
        for (&e, &v) in self.0.iter().rev() {
            out = out.checked_mul(&inner.power(prev - e)?)?;
            out.accumulate(0, v)?;
            prev = e;
        }
        out.checked_mul(&inner.power(prev)?)
    }
}
#[test]
fn substitution() -> Result<(), &'static str> {
    let p = polynomial([(2, 2), (1, -1)])?;
    let q = polynomial([(1, 1), (0, 3)])?;
    assert_eq!(
        p.compose(&q)
            .ok_or("Operação polinomial válida retornou None")?
            .evaluate(2),
        p.evaluate(5)
    );
    Ok(())
}

impl Polynomial {
    /// Retorna (quociente, resto) ou None se o divisor for zero, ocorrer
    /// estouro ou algum passo exigir coeficientes não inteiros.
    pub fn div_rem(&self, divisor: &Self) -> Option<(Self, Self)> {
        let (&d, &lead) = divisor.0.last_key_value()?;
        let mut q = Self::default();
        let mut r = self.clone();
        while let Some((&e, &c)) = r.0.last_key_value() {
            if e < d {
                break;
            }
            if c.checked_rem(lead)? != 0 {
                return None;
            }
            let v = c.checked_div(lead)?;
            q.0.insert(e - d, v);
            r.subtract_scaled(divisor, e - d, v)?;
        }
        Some((q, r))
    }
}
#[test]
fn division() -> Result<(), &'static str> {
    let p = polynomial([(3, 1), (0, 4)])?;
    let d = polynomial([(1, 1), (0, -1)])?;
    let (q, r) = p.div_rem(&d).ok_or("A divisão por x − 1 deve existir")?;
    assert_eq!(r.coefficient(0), 5);
    assert_eq!(
        q.checked_mul(&d)
            .ok_or("Operação polinomial válida retornou None")?
            .checked_add(&r),
        Some(p)
    );
    Ok(())
}

#[test]
fn invalid_divisors() -> Result<(), &'static str> {
    for (dividend, divisor) in [(1, 0), (3, 2), (i64::MIN, -1)] {
        let a = polynomial([(0, dividend)])?;
        let b = polynomial([(0, divisor)])?;
        assert!(a.div_rem(&b).is_none());
    }
    Ok(())
}

impl Polynomial {
    /// Resto módulo x elevado a limit.
    pub fn truncate(&self, limit: u32) -> Self {
        Self(self.0.range(..limit).map(|(&k, &v)| (k, v)).collect())
    }
}
#[test]
fn truncation() -> Result<(), &'static str> {
    let p = polynomial([(0, -1), (4, 3), (u32::MAX, 1)])?;
    assert_eq!(p.truncate(4).degree(), Some(0));
    assert_eq!(p.truncate(0).degree(), None);
    Ok(())
}

impl Polynomial {
    /// Calcula somente os termos de grau estritamente menor que limit.
    pub fn mul_truncated(&self, other: &Self, limit: u32) -> Option<Self> {
        let mut product = Self::default();
        for (&e, &c) in self.0.range(..limit) {
            for (&j, &v) in other.0.range(..limit - e) {
                product.accumulate(e + j, c.checked_mul(v)?)?
            }
        }
        Some(product)
    }
}
#[test]
fn skip_overflow() -> Result<(), &'static str> {
    let p = polynomial([(3, i64::MAX), (0, 1)])?;
    assert!(p.checked_mul(&p).is_none());
    assert_eq!(p.mul_truncated(&p, 3), Some(p.truncate(3)));
    Ok(())
}

#[test]
fn identities() -> Result<(), &'static str> {
    for a in -3..=3 {
        for b in -3..=3 {
            let p = polynomial([(3, a), (0, b)])?;
            let q = polynomial([(1, b), (2, a)])?;
            let product = p
                .checked_mul(&q)
                .ok_or("O produto de coeficientes pequenos deve caber em i64")?;
            for x in -4i64..=4 {
                assert_eq!(
                    product.evaluate(x),
                    Some((a * x.pow(3) + b) * (b * x + a * x * x))
                );
            }
            let left = p
                .derivative()
                .ok_or("Operação polinomial válida retornou None")?
                .checked_mul(&q)
                .ok_or("Operação polinomial válida retornou None")?;
            let right = q
                .derivative()
                .ok_or("Operação polinomial válida retornou None")?
                .checked_mul(&p)
                .ok_or("Operação polinomial válida retornou None")?;
            assert_eq!(left.checked_add(&right), product.derivative());
        }
    }
    Ok(())
}

#[test]
fn division_overflow_preserves_inputs() -> Result<(), &'static str> {
    let p = Polynomial::from_terms([(1, 2)]).ok_or("Dividendo inválido")?;
    let d = Polynomial::from_terms([(1, 1), (0, i64::MAX)]).ok_or("Divisor inválido")?;
    assert_eq!(p.div_rem(&d), None);
    assert_eq!(p.coefficient(1), 2);
    assert_eq!(d.coefficient(0), i64::MAX);
    Ok(())
}

#[test]
fn power_at_numeric_limits() -> Result<(), &'static str> {
    let p = polynomial([(u32::MAX, i64::MIN)])?;
    assert_eq!(p.power(0), Some(polynomial([(0, 1)])?));
    assert_eq!(p.power(1).as_ref(), Some(&p));
    assert_eq!(p.power(2), None);
    Ok(())
}
