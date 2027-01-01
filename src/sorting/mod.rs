//! Algoritmos de ordenação sobre fatias mutáveis.
//!
//! [insertion_sort] e [merge_sort] exigem `Ord + Copy`; [shell_sort] exige
//! somente `Ord`, permitindo valores próprios, como String.
//! Comparações e cópias genéricas podem acrescentar custo ao limite em número
//! de operações. Consulte também `docs/ordenacao_generica.md` e o exemplo
//! `cargo run --example ordenacao_generica`.
//!
//! ```
//! use estruturas_de_dados2::sorting::shell_sort;
//! let mut palavras = ["uva", "abacate", "banana"].map(String::from);
//! shell_sort(&mut palavras);
//! assert_eq!(palavras, ["abacate", "banana", "uva"]);
//! ```
//!
//! ```
//! use estruturas_de_dados2::sorting::{insertion_sort, merge_sort};
//! let mut valores = [3, -1, 3, 0];
//! insertion_sort(&mut valores);
//! assert_eq!(valores, [-1, 0, 3, 3]);
//! merge_sort(&mut valores);
//! assert_eq!(valores, [-1, 0, 3, 3]);
//! ```
mod bubble_sort;
mod insertion_sort;
mod merge_sort;
mod selection_sort;
mod shell_sort;

pub use bubble_sort::bubble_sort;
pub use insertion_sort::insertion_sort;
pub use merge_sort::merge_sort;
pub use selection_sort::selection_sort;
pub use shell_sort::shell_sort;

pub mod sorting_visualization;
