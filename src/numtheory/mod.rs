//! Algoritmos de teoria dos números: gerador pseudoaleatório Xorshift,
//! fatoração rho de Pollard e redução clássica (ingênua) do algoritmo de Shor.

pub mod pollard_rho;
pub mod shor;
mod utils;
pub mod xorshift;

pub use pollard_rho::{factorize, pollard_rho};
pub use shor::{ShorError, shor};
pub use xorshift::{Xorshift, rng_xorshift};
