//! Algoritmos de teoria dos números: gerador pseudoaleatório Xorshift e
//! fatoração rho de Pollard.

pub mod pollard_rho;
mod utils;
pub mod xorshift;

pub use pollard_rho::{factorize, pollard_rho};
pub use xorshift::{Xorshift, rng_xorshift};
