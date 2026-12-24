//! # Regressão linear simples
//!
//! Responde a perguntas do tipo "quando x aumenta, y tende a aumentar (ou
//! diminuir) junto?". Primeiro testa se a relação linear entre x e y é forte
//! o bastante para não ser acaso (teste da correlação, com o p-valor da t de
//! Student); se for, ajusta a reta `ŷ = β̂₀ + β̂₁·x` pelo método dos mínimos
//! quadrados.
//!
//! Com uma tabela de várias colunas, a variável resposta (y) é cruzada com
//! cada outra coluna, uma de cada vez ([`regress_on_each`]).
//!
//! | Arquivo | O que tem |
//! |---|---|
//! | `student_t.rs` | o p-valor e o valor crítico da t de Student, calculados à mão |
//! | `simple.rs` | a regressão de um par (x, y): teste, reta, erros-padrão e intervalos |
//! | `table.rs` | a tabela de dados (o "data frame"), lida de um texto de planilha |
//! | `analysis.rs` | a resposta contra cada outra coluna, com os avisos |
//! | `plot.rs` | os gráficos de dispersão e de resíduos em SVG |
//!
//! O guia completo, com um exemplo feito à mão, a lista das situações
//! especiais e a página no navegador, está em
//! `docs/estatistica/regressao_linear_simples.md`.

mod analysis;
mod plot;
mod simple;
mod student_t;
mod table;

pub use analysis::{Analysis, AnalysisError, AnalysisWarning, VariableResult, regress_on_each};
pub use plot::{MAX_POINTS, PlotLabels, residual_plot_svg, scatter_plot_svg};
// Funções de apoio dos gráficos, usadas também pelo histograma do bootstrap
// (`src/statistics/bootstrap/plot.rs`). `pub(in crate::statistics)` quer
// dizer: visíveis só dentro do módulo de estatística.
pub(in crate::statistics) use plot::{
    escape, format_decimal, group_thousands, nice_step, nice_ticks, padded_range, tick_label,
};
pub use simple::{
    Coefficient, CorrelationTest, FittedModel, RegressionError, SimpleRegression,
    simple_linear_regression,
};
pub use student_t::{t_critical_value, t_two_sided_p_value};
pub use table::{DataTable, TableError};

#[cfg(test)]
pub(crate) mod test_support {
    /// Confere `obtido ≈ esperado` com tolerância **relativa** (`tolerancia` × |esperado|),
    /// ou absoluta quando o esperado é 0.
    pub(crate) fn assert_rel(obtido: f64, esperado: f64, tolerancia: f64) {
        let limite = if esperado == 0.0 {
            tolerancia
        } else {
            tolerancia * esperado.abs()
        };
        assert!(
            (obtido - esperado).abs() <= limite,
            "esperado {esperado}, obtido {obtido} (diferença {} > {limite})",
            (obtido - esperado).abs()
        );
    }
}
