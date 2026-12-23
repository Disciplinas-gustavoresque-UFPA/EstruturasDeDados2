//! # Bootstrap
//!
//! Responde à pergunta "quanto esta estimativa mudaria se eu tivesse colhido
//! outra amostra?" sem fórmula pronta e sem colher dados novos.
//!
//! A ideia: a amostra é a melhor imagem que temos da população. Então
//! sorteamos, **com reposição**, muitas listas do mesmo tamanho a partir da
//! própria amostra (as **reamostras**), calculamos a estatística em cada uma
//! (as **réplicas**) e olhamos como as réplicas variam. Daí saem o erro
//! padrão, o viés e um intervalo de confiança, para qualquer estatística:
//! média, mediana, desvio padrão, um quantil, ou uma função escrita por quem
//! usa.
//!
//! | Arquivo | O que tem |
//! |---|---|
//! | `algorithm.rs` | a função [`bootstrap`]: a receita, das conferências ao resumo |
//! | `config.rs` | as escolhas: quantas reamostras, a confiança e a semente |
//! | `error.rs` | os erros, com mensagens em português |
//! | `histogram.rs` | as faixas do histograma das réplicas (comum ao texto e ao gráfico) |
//! | `plot.rs` | o histograma em SVG: [`histogram_svg`] desenha as réplicas, o intervalo e a estimativa |
//! | `random.rs` | os sorteios, escritos à mão: o gerador SplitMix64 e a posição sem viés |
//! | `report.rs` | o relatório em texto: `println!("{r}")` mostra os números e o histograma |
//! | `result.rs` | o que a função devolve: estimativa, erro padrão, viés, intervalo e réplicas |
//!
//! O guia completo, com um exemplo feito à mão e a lista das situações
//! especiais, está em `docs/estatistica/bootstrap.md`.

mod algorithm;
mod config;
mod error;
mod histogram;
mod plot;
mod random;
mod report;
mod result;

#[cfg(test)]
mod tests;

pub use algorithm::bootstrap;
pub use config::BootstrapConfig;
pub use error::BootstrapError;
pub use plot::histogram_svg;
pub use result::{BootstrapResult, ConfidenceInterval};
