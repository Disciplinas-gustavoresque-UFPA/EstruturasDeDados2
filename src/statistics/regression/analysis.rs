//! A análise completa: a variável resposta contra **cada** outra coluna da
//! tabela, uma de cada vez.

use std::fmt;

use super::{DataTable, RegressionError, SimpleRegression, simple_linear_regression};

/// Abaixo deste número de linhas, a análise roda, mas avisa que a amostra é
/// pequena (regra prática, não uma lei da estatística).
const SMALL_SAMPLE: usize = 10;

/// O resultado de uma variável explicativa.
#[derive(Debug, Clone, PartialEq)]
pub struct VariableResult {
    /// O nome da coluna usada como x.
    pub explanatory: String,
    /// A regressão da resposta nessa coluna, ou o motivo de não ter sido
    /// possível fazê-la (por exemplo, a coluna é constante).
    pub outcome: Result<SimpleRegression, RegressionError>,
}

/// O resultado da análise de uma tabela.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    /// O nome da variável resposta (y).
    pub response: String,
    /// O número de linhas (observações).
    pub n: usize,
    /// O nível de significância usado em todos os testes.
    pub alpha: f64,
    /// Um resultado por variável explicativa, na ordem das colunas da tabela.
    pub results: Vec<VariableResult>,
    /// Avisos: a análise rodou, mas algo pede atenção.
    pub warnings: Vec<AnalysisWarning>,
}

/// Situações em que a análise roda, mas o resultado pede cuidado.
#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisWarning {
    /// Menos de 10 observações.
    SmallSample {
        /// O número de observações.
        n: usize,
    },
    /// Uma explicativa com todos os pontos exatamente sobre a reta.
    PerfectFit {
        /// O nome da coluna.
        explanatory: String,
    },
    /// Vários testes feitos de uma vez (veja a documentação de
    /// [`regress_on_each`]).
    MultipleTests {
        /// Quantos testes foram feitos.
        count: usize,
        /// A chance de pelo menos um falso "significativo" se nenhuma relação
        /// for real: 1 − (1 − α)^count.
        chance: f64,
    },
}

impl fmt::Display for AnalysisWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalysisWarning::SmallSample { n } => write!(
                f,
                "Amostra pequena (n = {n}): com menos de {SMALL_SAMPLE} observações, o teste \
                 tem pouco poder para detectar relações, e os resultados mudam muito de uma \
                 amostra para outra. Interprete com cautela."
            ),
            AnalysisWarning::PerfectFit { explanatory } => write!(
                f,
                "\"{explanatory}\": todos os pontos estão exatamente sobre uma reta. Confira se \
                 essa coluna não é a própria resposta, ou uma conta feita a partir dela."
            ),
            AnalysisWarning::MultipleTests { count, chance } => write!(
                f,
                "Foram feitos {count} testes de uma vez. Mesmo que nenhuma relação seja real, \
                 a chance de pelo menos um dar \"significativo\" por acaso é de cerca de {}%.",
                (chance * 100.0).round()
            ),
        }
    }
}

/// Os motivos que impedem a análise. A mensagem de cada um diz o que fazer.
#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisError {
    /// A variável resposta não é uma coluna da tabela.
    ResponseNotFound {
        /// O nome procurado.
        name: String,
    },
    /// A tabela só tem a variável resposta.
    NoExplanatory,
    /// Menos de 3 linhas.
    TooFewRows {
        /// O número de linhas.
        n: usize,
    },
    /// Todos os valores da resposta são iguais.
    ConstantResponse {
        /// O nome da resposta.
        name: String,
    },
    /// α fora do intervalo aberto (0, 1).
    InvalidAlpha,
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalysisError::ResponseNotFound { name } => write!(
                f,
                "A variável resposta \"{name}\" não está na tabela. Confira o nome \
                 (maiúsculas e minúsculas fazem diferença)."
            ),
            AnalysisError::NoExplanatory => write!(
                f,
                "A tabela só tem a variável resposta. É preciso pelo menos mais uma coluna \
                 (a variável explicativa)."
            ),
            AnalysisError::TooFewRows { n } => write!(
                f,
                "A tabela tem só {n} linha(s). A regressão precisa de pelo menos 3, porque o \
                 teste usa n − 2 graus de liberdade. Use um conjunto de dados maior."
            ),
            AnalysisError::ConstantResponse { name } => write!(
                f,
                "Todos os valores da variável resposta \"{name}\" são iguais: não há variação \
                 para explicar. Escolha outra resposta ou outro conjunto de dados."
            ),
            AnalysisError::InvalidAlpha => write!(
                f,
                "O nível de significância α precisa estar entre 0 e 1 (por exemplo, 0,05)."
            ),
        }
    }
}

/// Faz a regressão linear simples da **variável resposta** contra **cada**
/// outra coluna da tabela, separadamente.
///
/// # O que acontece
///
/// Com uma tabela de colunas `horas, nota, sono` e a resposta `nota`, a
/// função faz duas regressões simples:
///
/// ```text
/// nota = β₀ + β₁·horas      (horas é a variável explicativa)
/// nota = β₀ + β₁·sono       (sono é a variável explicativa)
/// ```
///
/// Cada uma tem o seu teste de correlação e, se for significativa, o seu
/// modelo (veja [`simple_linear_regression`]). Isto **não** é uma regressão
/// múltipla: cada explicativa é olhada sozinha, sem levar as outras em conta.
///
/// # Quando a análise não roda (e pede outro conjunto de dados)
///
/// | Situação | Erro |
/// |---|---|
/// | a resposta não é uma coluna da tabela | [`AnalysisError::ResponseNotFound`] |
/// | a tabela só tem a resposta | [`AnalysisError::NoExplanatory`] |
/// | menos de 3 linhas | [`AnalysisError::TooFewRows`] |
/// | a resposta é constante (tudo 0, tudo 1, …) | [`AnalysisError::ConstantResponse`] |
/// | α fora de (0, 1) | [`AnalysisError::InvalidAlpha`] |
///
/// Problemas no texto da tabela (valor faltando, texto no lugar de número…)
/// já são barrados antes, ao montar a [`DataTable`].
///
/// # Quando uma explicativa não roda, mas as outras sim
///
/// Uma coluna constante, ou com escalas extremas, recebe o erro dela em
/// [`VariableResult::outcome`]; as demais seguem normalmente.
///
/// # Avisos
///
/// - **Amostra pequena** (menos de 10 linhas).
/// - **Ajuste perfeito** numa explicativa: quase sempre é a própria
///   resposta repetida, ou uma conta feita a partir dela.
/// - **Vários testes**: cada teste tem chance α de dar "significativo" por
///   puro acaso. Com k testes independentes, a chance de **pelo menos um**
///   falso positivo é `1 − (1 − α)^k`: com α = 0,05, são 10% com 2 testes,
///   23% com 5 e 40% com 10. Esta versão não corrige isso (correções como a
///   de Bonferroni ficam para o futuro); ela só avisa.
///
/// # Complexidade
///
/// Com n linhas e k colunas explicativas: tempo O(k·n) (uma regressão
/// simples por coluna) e espaço O(k) para os resultados (os dados não são
/// copiados).
pub fn regress_on_each(
    table: &DataTable,
    response: &str,
    alpha: f64,
) -> Result<Analysis, AnalysisError> {
    // Passo 1: conferir a tabela e a resposta.
    let y = table
        .column(response)
        .ok_or_else(|| AnalysisError::ResponseNotFound {
            name: response.to_string(),
        })?;
    if table.n_columns() < 2 {
        return Err(AnalysisError::NoExplanatory);
    }
    let n = table.n_rows();
    if n < 3 {
        return Err(AnalysisError::TooFewRows { n });
    }
    if y.iter().all(|&value| value == y[0]) {
        return Err(AnalysisError::ConstantResponse {
            name: response.to_string(),
        });
    }
    if !(alpha > 0.0 && alpha < 1.0) {
        return Err(AnalysisError::InvalidAlpha);
    }

    // Passo 2: uma regressão simples por coluna explicativa, na ordem da tabela.
    let mut results = Vec::new();
    let mut warnings = Vec::new();
    if n < SMALL_SAMPLE {
        warnings.push(AnalysisWarning::SmallSample { n });
    }
    for name in table.column_names() {
        if name == response {
            continue;
        }
        // A tabela garante que a coluna existe.
        let x = table.column(name).unwrap_or(&[]);
        let outcome = simple_linear_regression(x, y, alpha);
        let perfect_fit = matches!(
            &outcome,
            Ok(SimpleRegression { model: Some(model), .. }) if model.perfect_fit
        );
        if perfect_fit {
            warnings.push(AnalysisWarning::PerfectFit {
                explanatory: name.to_string(),
            });
        }
        results.push(VariableResult {
            explanatory: name.to_string(),
            outcome,
        });
    }

    // Passo 3: o aviso dos vários testes.
    let count = results.len();
    if count > 1 {
        warnings.push(AnalysisWarning::MultipleTests {
            count,
            chance: 1.0 - (1.0 - alpha).powi(count as i32),
        });
    }

    Ok(Analysis {
        response: response.to_string(),
        n,
        alpha,
        results,
        warnings,
    })
}

#[cfg(test)]
#[path = "analysis_tests.rs"]
mod tests;
