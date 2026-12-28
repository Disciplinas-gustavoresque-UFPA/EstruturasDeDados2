use std::collections::hash_map::{DefaultHasher, RandomState};
use std::error::Error;
use std::f64::consts::E;
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};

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
///
/// Mantém uma matriz `depth × width` de contadores saturados (`u64`) que nunca subestima
/// a frequência real de um elemento (`estimate(x) >= freq(x)`).
///
/// # Garantias probabilísticas e entradas adversariais
/// Os construtores padrão ([`CountMinSketch::new`] e [`CountMinSketch::with_error_bounds`])
/// utilizam uma seed determinística fixa (`DEFAULT_SEED`), facilitando reprodutibilidade e
/// [`CountMinSketch::merge`] entre instâncias compatíveis. Por isso, **as garantias
/// probabilísticas `(epsilon, delta)` não cobrem entradas adversariais** escolhidas por quem
/// conhece a seed fixa. Para cenários com entradas não confiáveis, utilize
/// [`CountMinSketch::with_random_seed`], [`CountMinSketch::with_error_bounds_random_seed`] ou
/// [`CountMinSketch::with_seed`] com uma seed aleatória secreta.
///
/// Além disso, o hash interno usa [`DefaultHasher`], cuja saída não tem estabilidade garantida
/// entre versões distintas do compilador Rust (relevante caso se persista ou mescle sketches
/// produzidos por binários compilados com versões diferentes).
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
    /// Cria um sketch vazio com `width` colunas e `depth` linhas usando a seed determinística padrão.
    ///
    /// Para proteção contra colisões adversariais, prefira [`CountMinSketch::with_random_seed`].
    pub fn new(width: usize, depth: usize) -> Self {
        Self::with_seed(width, depth, DEFAULT_SEED)
    }

    /// Cria um sketch vazio com `width` colunas, `depth` linhas e seed aleatória por instância.
    pub fn with_random_seed(width: usize, depth: usize) -> Self {
        Self::with_seed(width, depth, random_seed())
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

    /// Cria um sketch dimensionado para margem de erro `epsilon` e probabilidade de falha `delta`,
    /// usando a seed determinística padrão.
    ///
    /// As garantias probabilísticas pressupõem entradas independentes da seed; para entradas
    /// potencialmente adversariais, prefira [`CountMinSketch::with_error_bounds_random_seed`].
    pub fn with_error_bounds(epsilon: f64, delta: f64) -> Self {
        Self::with_error_bounds_and_seed(epsilon, delta, DEFAULT_SEED)
    }

    /// Cria um sketch a partir de `epsilon` e `delta` com seed aleatória por instância.
    pub fn with_error_bounds_random_seed(epsilon: f64, delta: f64) -> Self {
        Self::with_error_bounds_and_seed(epsilon, delta, random_seed())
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

    /// Retorna o número de colunas (`width`) da matriz de contadores.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Retorna o número de linhas/funções hash (`depth`) da matriz de contadores.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Retorna a seed utilizada pelas funções hash deste sketch.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Retorna a soma saturada de todas as contagens registradas no sketch.
    pub fn total_count(&self) -> u64 {
        self.total_count
    }

    /// Retorna `true` se nenhum evento tiver sido contabilizado.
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
fn random_seed() -> u64 {
    RandomState::new().hash_one(0u64)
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
