//! Os erros do bootstrap: cada situação em que ele não pode (ou não deve)
//! rodar, com uma mensagem em português que diz o que fazer.

use std::fmt;

/// Por que o bootstrap não rodou.
///
/// As conferências são feitas nesta ordem, e só o **primeiro** problema
/// encontrado é relatado: tamanho da lista → valores finitos → número de
/// reamostras → confiança → estatística nos dados → memória → reamostras.
///
/// Para ler a mensagem, use `erro.to_string()` ou `println!("{erro}")`.
#[derive(Debug, Clone, PartialEq)]
pub enum BootstrapError {
    /// A lista tem menos de 2 valores. Com um valor só, toda reamostra seria
    /// igual a ele, e o erro padrão daria 0 sem que isso queira dizer certeza.
    TooFewValues {
        /// Quantos valores a lista tem (0 ou 1).
        n: usize,
    },
    /// Um valor da lista é `NaN` ("não é um número") ou infinito.
    NotFinite {
        /// A posição do **primeiro** valor com problema, contando a partir
        /// de 0 (como os índices do Rust). A mensagem conta a partir de 1.
        index: usize,
    },
    /// Foram pedidas menos de 2 reamostras: o erro padrão divide por B − 1.
    TooFewResamples {
        /// Quantas reamostras foram pedidas (0 ou 1).
        resamples: usize,
    },
    /// A confiança não está entre 0 e 1 (sem os extremos), ou é `NaN`.
    InvalidConfidence {
        /// A confiança recebida.
        confidence: f64,
    },
    /// A estatística, aplicada aos dados originais, devolveu `None`, `NaN`
    /// ou infinito: não há o que estimar.
    StatisticUndefined,
    /// A estatística não teve resultado numa das reamostras. A reamostra
    /// **não** é descartada: descartar só as reamostras "difíceis" mudaria
    /// o resultado sem avisar.
    StatisticFailedOnResample {
        /// Qual reamostra falhou, contando a partir de 1 (a primeira é a 1).
        resample: usize,
        /// Quantas reamostras foram pedidas.
        resamples: usize,
    },
    /// Não há memória para guardar as réplicas (B pedido grande demais).
    TooManyResamples {
        /// Quantas reamostras foram pedidas.
        resamples: usize,
    },
    /// O erro padrão, o viés ou um limite do intervalo não cabe num `f64`
    /// (acontece com valores perto de ±1,8 × 10³⁰⁸).
    OutOfRange,
}

// `impl fmt::Display` "ensina" o erro a se escrever como texto. É o que
// `erro.to_string()` e `println!("{erro}")` usam.
impl fmt::Display for BootstrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `match` escolhe o texto de acordo com o tipo de erro. Os nomes entre
        // chaves, como `{n}`, são trocados pelo valor guardado no erro.
        match self {
            BootstrapError::TooFewValues { n: 0 } => write!(
                f,
                "A lista está vazia. O bootstrap precisa de pelo menos 2 valores."
            ),
            BootstrapError::TooFewValues { n } => write!(
                f,
                "A lista tem só {n} valor. Com um valor só, toda reamostra seria igual e não \
                 haveria variação para medir: o bootstrap precisa de pelo menos 2 valores."
            ),
            BootstrapError::NotFinite { index } => write!(
                f,
                "O {}º valor da lista não é um número finito: é NaN ou infinito. \
                 Retire ou corrija esse valor.",
                index + 1
            ),
            BootstrapError::TooFewResamples { resamples } => write!(
                f,
                "Foram pedidas {resamples} reamostra(s). São necessárias pelo menos 2, porque \
                 o erro padrão divide por B − 1. Para um intervalo confiável, use 1000 ou mais."
            ),
            BootstrapError::InvalidConfidence { confidence } => write!(
                f,
                "A confiança {confidence} não vale: ela precisa ficar entre 0 e 1, sem os \
                 extremos (por exemplo, 0.95 para 95%)."
            ),
            BootstrapError::StatisticUndefined => write!(
                f,
                "A estatística não tem resultado nos dados originais: devolveu None, NaN ou \
                 infinito. Confira se ela serve para estes dados."
            ),
            BootstrapError::StatisticFailedOnResample {
                resample,
                resamples,
            } => write!(
                f,
                "A estatística não teve resultado na reamostra {resample} de {resamples}: \
                 devolveu None, NaN ou infinito. A reamostra não foi descartada, para não \
                 enviesar o resultado; escolha uma estatística que funcione em qualquer \
                 reamostra destes dados."
            ),
            BootstrapError::TooManyResamples { resamples } => write!(
                f,
                "Não há memória para guardar {resamples} réplicas. Use menos reamostras."
            ),
            BootstrapError::OutOfRange => write!(
                f,
                "Os valores são grandes demais: o erro padrão, o viés ou o intervalo não \
                 cabem num número do computador (f64). Mude a escala dos dados, por exemplo \
                 dividindo todos por 1000."
            ),
        }
    }
}

// `std::error::Error` é o "contrato" comum dos erros no Rust. Cumpri-lo deixa
// o erro do bootstrap ser tratado junto com os de outras bibliotecas (por
// exemplo, guardado num `Box<dyn std::error::Error>`). Não há nada para
// escrever: a mensagem já vem do `Display`, acima.
impl std::error::Error for BootstrapError {}
