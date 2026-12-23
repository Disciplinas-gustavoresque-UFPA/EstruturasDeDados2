use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Precisão mínima suportada (`2^4 = 16` registradores).
pub const MIN_PRECISION: u8 = 4;
/// Precisão máxima suportada (`2^18 = 262.144` registradores).
pub const MAX_PRECISION: u8 = 18;
/// Precisão padrão (`2^14 = 16.384` registradores, erro padrão ~0,81%).
pub const DEFAULT_PRECISION: u8 = 14;

const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Erro retornado ao tentar mesclar dois estimadores incompatíveis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeError {
    PrecisionMismatch { expected: u8, found: u8 },
    SeedMismatch { expected: u64, found: u64 },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::PrecisionMismatch { expected, found } => write!(
                f,
                "precisões incompatíveis para merge: esperado {expected}, recebido {found}"
            ),
            Self::SeedMismatch { expected, found } => write!(
                f,
                "seeds incompatíveis para merge: esperado {expected:#x}, recebido {found:#x}"
            ),
        }
    }
}

impl Error for MergeError {}

/// Estimador probabilístico HyperLogLog para contagem de elementos distintos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperLogLog {
    precision: u8,
    seed: u64,
    registers: Vec<u8>,
    zero_registers: usize,
}

impl HyperLogLog {
    /// Cria um estimador vazio com `2^precision` registradores (`precision` em `4..=18`).
    #[must_use]
    pub fn new(precision: u8) -> Self {
        Self::with_seed(precision, DEFAULT_SEED)
    }

    /// Cria um estimador vazio com precisão e seed customizadas.
    #[must_use]
    pub fn with_seed(precision: u8, seed: u64) -> Self {
        assert!(
            (MIN_PRECISION..=MAX_PRECISION).contains(&precision),
            "precision deve estar no intervalo {MIN_PRECISION}..={MAX_PRECISION}"
        );

        let register_count = 1usize << precision;
        Self {
            precision,
            seed,
            registers: vec![0; register_count],
            zero_registers: register_count,
        }
    }

    #[must_use]
    pub fn precision(&self) -> u8 {
        self.precision
    }

    #[must_use]
    pub fn register_count(&self) -> usize {
        self.registers.len()
    }

    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.zero_registers == self.registers.len()
    }

    /// Zera todos os registradores preservando precisão e seed.
    pub fn clear(&mut self) {
        self.registers.fill(0);
        self.zero_registers = self.registers.len();
    }

    /// Registra um elemento no estimador em tempo `O(1)`.
    pub fn insert<T: Hash + ?Sized>(&mut self, item: &T) {
        let hash = self.hash64(item);
        // Os `p` bits mais significativos selecionam o registrador; os `64 - p` restantes definem o posto `rho`.
        let idx = (hash >> (64 - self.precision)) as usize;
        let remaining_bits = 64 - u32::from(self.precision);
        let rho = ((hash << self.precision).leading_zeros().min(remaining_bits) + 1) as u8;

        let reg = &mut self.registers[idx];
        if *reg == 0 {
            self.zero_registers -= 1;
        }
        if rho > *reg {
            *reg = rho;
        }
    }

    /// Retorna a estimativa atual de elementos distintos em tempo `O(2^p)`.
    #[must_use]
    pub fn estimate(&self) -> f64 {
        if self.is_empty() {
            return 0.0;
        }

        let m = self.registers.len() as f64;
        let harmonic_sum: f64 = self
            .registers
            .iter()
            .map(|&r| 2.0_f64.powi(-i32::from(r)))
            .sum();
        let raw = alpha(self.registers.len()) * m * m / harmonic_sum;

        // Correção de Linear Counting para baixas cardinalidades quando ainda há registradores zerados.
        if raw <= 2.5 * m && self.zero_registers > 0 {
            m * (m / self.zero_registers as f64).ln()
        } else {
            raw
        }
    }

    /// Combina `other` em `self` mantendo o máximo por registrador, em tempo `O(2^p)`.
    pub fn merge(&mut self, other: &Self) -> Result<(), MergeError> {
        if self.precision != other.precision {
            return Err(MergeError::PrecisionMismatch {
                expected: self.precision,
                found: other.precision,
            });
        }
        if self.seed != other.seed {
            return Err(MergeError::SeedMismatch {
                expected: self.seed,
                found: other.seed,
            });
        }

        let mut zeros = 0usize;
        for (dst, &src) in self.registers.iter_mut().zip(&other.registers) {
            if src > *dst {
                *dst = src;
            }
            if *dst == 0 {
                zeros += 1;
            }
        }
        self.zero_registers = zeros;
        Ok(())
    }

    fn hash64<T: Hash + ?Sized>(&self, item: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.seed.hash(&mut hasher);
        item.hash(&mut hasher);
        splitmix64(hasher.finish())
    }
}

impl Default for HyperLogLog {
    fn default() -> Self {
        Self::new(DEFAULT_PRECISION)
    }
}

impl<T: Hash> Extend<T> for HyperLogLog {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(&item);
        }
    }
}

#[inline]
fn alpha(m: usize) -> f64 {
    match m {
        16 => 0.673,
        32 => 0.697,
        64 => 0.709,
        _ => 0.7213 / (1.0 + 1.079 / m as f64),
    }
}

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
#[path = "hyperloglog_tests.rs"]
mod tests;
