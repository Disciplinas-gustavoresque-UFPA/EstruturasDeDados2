//! # Regressão linear simples
//!
//! (em construção)

mod analysis;
mod plot;
mod simple;
mod student_t;
mod table;

pub use analysis::{Analysis, AnalysisError, AnalysisWarning, VariableResult, regress_on_each};
pub use plot::{MAX_POINTS, PlotLabels, residual_plot_svg, scatter_plot_svg};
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
