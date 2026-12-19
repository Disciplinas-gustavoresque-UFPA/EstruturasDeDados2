use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::f64::consts::E;
use std::fmt;
use std::hash::{Hash, Hasher};

const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const SECOND_HASH_XOR: u64 = 0x517C_C1B7_2722_0A95;

/// Erro retornado ao tentar mesclar dois sketches incompatíveis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeError {
    DimensionMismatch {
        expected: (usize, usize),
        found: (usize, usize),
    },
    SeedMismatch {
        expected: u64,
        found: u64,
    },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::DimensionMismatch { expected, found } => write!(
                f,
                "dimensões incompatíveis para merge: esperado {}x{}, recebido {}x{}",
                expected.0, expected.1, found.0, found.1
            ),
            Self::SeedMismatch { expected, found } => write!(
                f,
                "seeds incompatíveis para merge: esperado {expected:#x}, recebido {found:#x}"
            ),
        }
    }
}

impl Error for MergeError {}

/// Count-Min Sketch para estimativa de frequência em fluxos de dados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CountMinSketch {
    width: usize,
    depth: usize,
    seed: u64,
    // Matriz linearizada em row-major: índice = row * width + col.
    table: Vec<u64>,
    total_count: u64,
}

impl CountMinSketch {
    /// Cria um sketch vazio com `width` colunas e `depth` linhas.
    pub fn new(width: usize, depth: usize) -> Self {
        Self::with_seed(width, depth, DEFAULT_SEED)
    }

    /// Cria um sketch vazio com dimensões explícitas e seed customizada.
    pub fn with_seed(width: usize, depth: usize, seed: u64) -> Self {
        assert!(width > 0, "width deve ser maior que zero");
        assert!(depth > 0, "depth deve ser maior que zero");
        let len = width
            .checked_mul(depth)
            .expect("dimensões excedem o limite de tamanho");

        Self {
            width,
            depth,
            seed,
            table: vec![0; len],
            total_count: 0,
        }
    }

    /// Cria um sketch dimensionado para margem de erro `epsilon` e probabilidade de falha `delta`.
    pub fn with_error_bounds(epsilon: f64, delta: f64) -> Self {
        Self::with_error_bounds_and_seed(epsilon, delta, DEFAULT_SEED)
    }

    /// Cria um sketch a partir de `epsilon`, `delta` e seed customizada.
    pub fn with_error_bounds_and_seed(epsilon: f64, delta: f64, seed: u64) -> Self {
        assert!(
            epsilon.is_finite() && epsilon > 0.0 && epsilon < 1.0,
            "epsilon deve estar no intervalo (0, 1)"
        );
        assert!(
            delta.is_finite() && delta > 0.0 && delta < 1.0,
            "delta deve estar no intervalo (0, 1)"
        );

        let width_f = (E / epsilon).ceil();
        let depth_f = (1.0 / delta).ln().ceil();
        assert!(
            width_f.is_finite() && width_f < usize::MAX as f64,
            "epsilon muito pequeno para o limite de usize"
        );
        assert!(
            depth_f.is_finite() && depth_f < usize::MAX as f64,
            "delta muito pequeno para o limite de usize"
        );

        let width = (width_f as usize).max(1);
        let depth = (depth_f as usize).max(1);
        Self::with_seed(width, depth, seed)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn total_count(&self) -> u64 {
        self.total_count
    }

    pub fn is_empty(&self) -> bool {
        self.total_count == 0
    }

    /// Zera todos os contadores preservando dimensões e seed.
    pub fn clear(&mut self) {
        self.table.fill(0);
        self.total_count = 0;
    }

    /// Incrementa em 1 a contagem estimada de `item`.
    pub fn insert<T: Hash + ?Sized>(&mut self, item: &T) {
        self.add(item, 1);
    }

    /// Incrementa em `count` a contagem estimada de `item`.
    pub fn add<T: Hash + ?Sized>(&mut self, item: &T, count: u64) {
        if count == 0 {
            return;
        }

        let (h1, h2) = self.base_hashes(item);
        for row in 0..self.depth {
            let col = self.column_index(h1, h2, row);
            let cell = &mut self.table[row * self.width + col];
            *cell = cell.saturating_add(count);
        }
        self.total_count = self.total_count.saturating_add(count);
    }

    /// Retorna a frequência estimada de `item` (mínimo entre as linhas).
    pub fn estimate<T: Hash + ?Sized>(&self, item: &T) -> u64 {
        if self.total_count == 0 {
            return 0;
        }

        let (h1, h2) = self.base_hashes(item);
        (0..self.depth)
            .map(|row| {
                let col = self.column_index(h1, h2, row);
                self.table[row * self.width + col]
            })
            .min()
            .unwrap_or(0)
    }

    /// Soma os contadores de `other` em `self`, exigindo mesmas dimensões e seed.
    pub fn merge(&mut self, other: &Self) -> Result<(), MergeError> {
        if self.width != other.width || self.depth != other.depth {
            return Err(MergeError::DimensionMismatch {
                expected: (self.width, self.depth),
                found: (other.width, other.depth),
            });
        }
        if self.seed != other.seed {
            return Err(MergeError::SeedMismatch {
                expected: self.seed,
                found: other.seed,
            });
        }

        for (dst, &src) in self.table.iter_mut().zip(&other.table) {
            *dst = dst.saturating_add(src);
        }
        self.total_count = self.total_count.saturating_add(other.total_count);
        Ok(())
    }

    fn base_hashes<T: Hash + ?Sized>(&self, item: &T) -> (u64, u64) {
        let mut h1 = DefaultHasher::new();
        self.seed.hash(&mut h1);
        item.hash(&mut h1);

        let mut h2 = DefaultHasher::new();
        (self.seed ^ SECOND_HASH_XOR).hash(&mut h2);
        item.hash(&mut h2);

        (h1.finish(), h2.finish())
    }

    #[inline]
    fn column_index(&self, h1: u64, h2: u64, row: usize) -> usize {
        // Combina os dois hashes base por linha e aplica SplitMix64 para espalhamento.
        let combined = h1.wrapping_add((row as u64).wrapping_mul(h2 | 1));
        (splitmix64(combined) % self.width as u64) as usize
    }
}

impl<T: Hash> Extend<T> for CountMinSketch {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.insert(&item);
        }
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
#[path = "count_min_sketch_tests.rs"]
mod tests;
