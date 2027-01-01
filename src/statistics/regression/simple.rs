//! Regressão linear simples de **um par** de variáveis: x (explicativa) e y (resposta).

use std::fmt;

use super::student_t::{t_critical_value, t_two_sided_p_value};
use crate::statistics::{correlation, mean};

/// O resultado do **teste de correlação**: existe relação linear entre x e y?
///
/// As hipóteses são:
///
/// ```text
/// H₀: ρ = 0   (não há relação linear; o que aparece nos dados é acaso)
/// H₁: ρ ≠ 0   (há relação linear, crescente ou decrescente)
/// ```
///
/// em que ρ (rô) é a correlação "verdadeira", da população, e r é a
/// correlação calculada na amostra.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrelationTest {
    /// Número de pares (x, y) usados.
    pub n: usize,
    /// Correlação de Pearson da amostra, entre −1 e 1.
    pub r: f64,
    /// Estatística do teste: `t = r·√(n − 2) ÷ √(1 − r²)`. É infinita quando
    /// |r| = 1 (todos os pontos sobre uma reta).
    pub t: f64,
    /// Graus de liberdade: n − 2.
    pub degrees_of_freedom: u64,
    /// p-valor bilateral: a chance de aparecer um |t| tão grande se ρ = 0.
    pub p_value: f64,
    /// Nível de significância usado na decisão (por exemplo, 0,05).
    pub alpha: f64,
    /// `true` quando p-valor < α: há evidência de relação linear.
    pub significant: bool,
}

/// Um parâmetro estimado da reta (o intercepto β̂₀ ou a inclinação β̂₁).
#[derive(Debug, Clone, PartialEq)]
pub struct Coefficient {
    /// O valor estimado.
    pub estimate: f64,
    /// O erro-padrão: o quanto a estimativa "balançaria" de uma amostra para
    /// outra.
    pub std_error: f64,
    /// `estimativa ÷ erro-padrão`. `None` quando o erro-padrão é 0 (ajuste
    /// perfeito): aí o teste não se aplica.
    pub t: Option<f64>,
    /// p-valor do teste "este parâmetro é zero?". `None` nos mesmos casos do `t`.
    pub p_value: Option<f64>,
    /// Limite inferior do intervalo de confiança (de nível 1 − α).
    pub ci_lower: f64,
    /// Limite superior do intervalo de confiança.
    pub ci_upper: f64,
}

/// A reta ajustada, `ŷ = β̂₀ + β̂₁·x`, e as medidas de qualidade do ajuste.
#[derive(Debug, Clone, PartialEq)]
pub struct FittedModel {
    /// β̂₀: o valor previsto de y quando x = 0.
    pub intercept: Coefficient,
    /// β̂₁: quanto y muda, em média, quando x aumenta 1 unidade.
    pub slope: Coefficient,
    /// R² = r²: a fração da variação de y "explicada" pela reta (de 0 a 1).
    pub r_squared: f64,
    /// Erro-padrão residual: a distância típica de um ponto até a reta, na
    /// unidade de y.
    pub residual_std_error: f64,
    /// Nível dos intervalos de confiança: 1 − α (0,95 quando α = 0,05).
    pub confidence_level: f64,
    /// `true` quando todos os pontos estão exatamente sobre a reta (|r| = 1).
    pub perfect_fit: bool,
}

impl FittedModel {
    /// Prevê y para um x novo: `ŷ = β̂₀ + β̂₁·x`.
    ///
    /// Cuidado ao usar valores de x muito fora da faixa observada: a reta
    /// só foi conferida dentro dela (extrapolar é arriscado).
    pub fn predict(&self, x: f64) -> f64 {
        self.intercept.estimate + self.slope.estimate * x
    }
}

/// O resultado completo: o teste sempre; o modelo só quando o teste é
/// significativo.
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleRegression {
    /// O teste de correlação.
    pub test: CorrelationTest,
    /// A reta ajustada: `Some` quando p-valor < α, `None` caso contrário.
    pub model: Option<FittedModel>,
}

/// Os motivos pelos quais a regressão não pode ser feita com os dados recebidos.
#[derive(Debug, Clone, PartialEq)]
pub enum RegressionError {
    /// x e y têm tamanhos diferentes.
    DifferentLengths {
        /// Quantos valores tem x.
        x_len: usize,
        /// Quantos valores tem y.
        y_len: usize,
    },
    /// Menos de 3 pares: com n − 2 = 0 graus de liberdade não há teste.
    TooFewPairs {
        /// Quantos pares foram recebidos.
        n: usize,
    },
    /// Um valor é `NaN` ou infinito.
    NotFinite {
        /// Em qual variável: `"x"` ou `"y"`.
        variable: &'static str,
        /// A posição do valor, contando a partir de 0.
        index: usize,
    },
    /// Todos os valores de x são iguais.
    ConstantX,
    /// Todos os valores de y são iguais.
    ConstantY,
    /// α fora do intervalo aberto (0, 1).
    InvalidAlpha,
    /// Escalas tão extremas que algum resultado não cabe no `f64`.
    OutOfRange,
}

impl fmt::Display for RegressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegressionError::DifferentLengths { x_len, y_len } => write!(
                f,
                "x tem {x_len} valores e y tem {y_len}: cada valor de x precisa de um par em y."
            ),
            RegressionError::TooFewPairs { n } => write!(
                f,
                "Há só {n} par(es) de valores. A regressão precisa de pelo menos 3, \
                 porque o teste usa n − 2 graus de liberdade."
            ),
            RegressionError::NotFinite { variable, index } => write!(
                f,
                "O {}º valor de {variable} não é um número válido (NaN ou infinito).",
                index + 1
            ),
            RegressionError::ConstantX => write!(
                f,
                "Todos os valores de x são iguais: sem variação em x, não existe \
                 inclinação para estimar."
            ),
            RegressionError::ConstantY => write!(
                f,
                "Todos os valores de y são iguais: não há variação em y para explicar."
            ),
            RegressionError::InvalidAlpha => write!(
                f,
                "O nível de significância α precisa estar entre 0 e 1 (por exemplo, 0,05)."
            ),
            RegressionError::OutOfRange => write!(
                f,
                "Os números estão em escalas tão extremas que os resultados não cabem no \
                 computador. Tente mudar a unidade de medida (por exemplo, de metros para \
                 quilômetros)."
            ),
        }
    }
}

/// Faz a **regressão linear simples** de y em x: primeiro o teste de
/// correlação; se ele for significativo, a reta `ŷ = β̂₀ + β̂₁·x`.
///
/// # O modelo
///
/// ```text
/// y = β₀ + β₁·x + erro
/// ```
///
/// - y é a **variável resposta** (ou dependente): o que queremos explicar.
/// - x é a **variável explicativa** (ou independente, ou preditora).
/// - β₀ (intercepto) e β₁ (inclinação) são desconhecidos; a função os
///   **estima** a partir dos dados (por isso o "chapéu": β̂₀ e β̂₁).
///
/// # Passo a passo
///
/// 1. **Conferir os dados** (veja "Quando dá erro").
/// 2. **Calcular os números-resumo**: as médias x̄ e ȳ, a correlação r e
///    as somas Sxx = Σ(xᵢ − x̄)², Syy = Σ(yᵢ − ȳ)² e Sxy = Σ(xᵢ − x̄)(yᵢ − ȳ).
/// 3. **Ajustar a reta candidata e medir os resíduos** (método dos mínimos
///    quadrados: a reta que deixa a menor soma de resíduos ao quadrado):
///
/// ```text
/// β̂₁ = Sxy ÷ Sxx                   (a inclinação)
/// β̂₀ = ȳ − β̂₁·x̄                     (a reta passa pelo ponto médio)
/// resíduo eᵢ = yᵢ − (β̂₀ + β̂₁·xᵢ)     (o quanto cada ponto fica fora da reta)
/// SQRes = Σ eᵢ²                      (soma dos quadrados dos resíduos)
/// s = √(SQRes ÷ (n − 2))             (erro-padrão residual)
/// EP(β̂₁) = s ÷ √Sxx                  (erro-padrão da inclinação)
/// ```
///
/// 4. **Testar**: `t = β̂₁ ÷ EP(β̂₁)`, com n − 2 graus de liberdade, e o
///    p-valor da t de Student.
/// 5. **Decidir**: se p-valor < α, há evidência de relação linear e o
///    modelo é devolvido. Senão, a função devolve só o teste
///    (`model` = `None`).
/// 6. **Completar o modelo**:
///
/// ```text
/// EP(β̂₀) = s·√(1/n + x̄² ÷ Sxx)
/// intervalo de confiança = estimativa ± t*·EP   (t* = valor crítico da t, nível 1 − α)
/// R² = 1 − SQRes ÷ Syy
/// ```
///
/// # Um fato que simplifica: o teste de β₁ é o teste de r
///
/// Na regressão **simples**, três contas dão exatamente o mesmo número:
///
/// ```text
/// t = β̂₁ ÷ EP(β̂₁) = r·√(n − 2) ÷ √(1 − r²)        e      R² = r²
/// ```
///
/// Então testar "β₁ = 0" (a inclinação é zero?) e testar "ρ = 0" (a
/// correlação é zero?) é o **mesmo teste**. Por isso o `t` e o `p_value` da
/// inclinação são os do próprio teste de correlação; e, quando o teste é
/// significativo, o intervalo de confiança de β₁ nunca contém o zero.
///
/// O código calcula o t pela forma com os resíduos (β̂₁ ÷ EP(β̂₁)): ela perde
/// menos dígitos quando r está muito perto de ±1.
///
/// # Exemplo, passo a passo
///
/// ```text
/// x = 1, 2, 3, 4, 5        y = 2, 4, 5, 7, 8        n = 5
/// x̄ = 3      ȳ = 5,2      Sxx = 10      Syy = 22,8      Sxy = 15
/// r   = 15 ÷ √(10 × 22,8) = 0,9934
/// β̂₁ = 15 ÷ 10 = 1,5        β̂₀ = 5,2 − 1,5 × 3 = 0,7       ŷ = 0,7 + 1,5·x
/// resíduos = 2 − 2,2, 4 − 3,7, 5 − 5,2, 7 − 6,7, 8 − 8,2 = −0,2, 0,3, −0,2, 0,3, −0,2
/// SQRes = 0,3       s = √(0,3 ÷ 3) = 0,3162       EP(β̂₁) = 0,3162 ÷ √10 = 0,1
/// t = 1,5 ÷ 0,1 = 15       gl = 3       p-valor = 0,00064 < 0,05 → há relação linear
/// R² = 1 − 0,3 ÷ 22,8 = 0,9868
/// ```
///
/// # Contas seguras com números enormes ou minúsculos
///
/// Como na [`correlation()`](crate::statistics::correlation()), cada lista é
/// dividida pelo seu maior valor absoluto antes de elevar ao quadrado. Assim
/// as somas não estouram (valores como 10³⁰⁰) nem somem (valores como
/// 10⁻³⁰⁰). No fim, a divisão é desfeita: a inclinação e os erros-padrão são
/// multiplicados pela razão entre as escalas (escala de y ÷ escala de x).
///
/// # Quando dá erro
///
/// | Situação | Erro |
/// |---|---|
/// | x e y com tamanhos diferentes | [`RegressionError::DifferentLengths`] |
/// | menos de 3 pares | [`RegressionError::TooFewPairs`] |
/// | algum `NaN` ou infinito | [`RegressionError::NotFinite`] |
/// | x constante (todos iguais: tudo 0, tudo 1, …) | [`RegressionError::ConstantX`] |
/// | y constante | [`RegressionError::ConstantY`] |
/// | α fora de (0, 1) | [`RegressionError::InvalidAlpha`] |
/// | escalas que estouram o `f64` (ex.: x ~ 10⁻²⁰⁰ e y ~ 10²⁰⁰) | [`RegressionError::OutOfRange`] |
///
/// # Casos que rodam, mas pedem atenção
///
/// - **Ajuste perfeito** (todos os pontos sobre a reta): t infinito,
///   p-valor 0, r = ±1, erros-padrão 0 e intervalos de largura zero. O campo
///   `perfect_fit` avisa. Na prática, o computador arredonda: a reta é
///   considerada perfeita quando os resíduos têm o tamanho do arredondamento
///   do `f64` (a soma dos seus quadrados fica abaixo de uns 10⁻³⁰ de Syy por
///   par). Um ruído de verdade, mesmo de um milionésimo, não é "perfeito".
/// - **r = 0**: t = 0 e p-valor = 1; não há modelo.
///
/// # O que esta função NÃO verifica
///
/// Os pressupostos da regressão (normalidade e variância constante dos
/// erros, independência das observações) e a análise de resíduos ficam para
/// versões futuras. Uma relação forte, mas curva, pode ter r perto de 0.
///
/// # Complexidade
///
/// - Tempo: O(n) para os números-resumo e os resíduos (um número fixo de
///   passadas pelos dados), mais O(n) para o p-valor e O(n × voltas) para o
///   valor crítico (veja `student_t.rs`).
/// - Espaço: O(1): nenhuma cópia dos dados.
pub fn simple_linear_regression(
    x: &[f64],
    y: &[f64],
    alpha: f64,
) -> Result<SimpleRegression, RegressionError> {
    // Passo 1: conferir os dados, do problema mais grave para o mais sutil.
    if x.len() != y.len() {
        return Err(RegressionError::DifferentLengths {
            x_len: x.len(),
            y_len: y.len(),
        });
    }
    let n = x.len();
    if n < 3 {
        return Err(RegressionError::TooFewPairs { n });
    }
    if let Some(index) = first_not_finite(x) {
        return Err(RegressionError::NotFinite {
            variable: "x",
            index,
        });
    }
    if let Some(index) = first_not_finite(y) {
        return Err(RegressionError::NotFinite {
            variable: "y",
            index,
        });
    }
    // `alpha > 0.0 && alpha < 1.0` também recusa NaN.
    if !(alpha > 0.0 && alpha < 1.0) {
        return Err(RegressionError::InvalidAlpha);
    }
    if is_constant(x) {
        return Err(RegressionError::ConstantX);
    }
    if is_constant(y) {
        return Err(RegressionError::ConstantY);
    }

    // Passo 2: os números-resumo. `mean` e `correlation` são as funções do
    // módulo de estatística descritiva; com os dados já conferidos, elas
    // sempre respondem.
    let mean_x = mean(x).ok_or(RegressionError::OutOfRange)?;
    let mean_y = mean(y).ok_or(RegressionError::OutOfRange)?;
    let r = correlation(x, y).ok_or(RegressionError::OutOfRange)?;
    // Daqui em diante, as contas usam os dados divididos pela escala (o maior
    // valor absoluto de cada lista); veja "Contas seguras" na documentação.
    let scaled = ScaledSums::new(x, y, mean_x, mean_y);

    // Passo 3: a reta "candidata" e os resíduos, ainda na escala dividida.
    let slope_scaled = scaled.sxy / scaled.sxx;
    let sse = scaled.residual_sum_of_squares(x, y, slope_scaled);
    let degrees_of_freedom = (n - 2) as u64;
    let gl = degrees_of_freedom as f64;
    // Ajuste perfeito: resíduos do tamanho do arredondamento do computador.
    let perfect_fit = sse <= n as f64 * ROUNDING_NOISE * scaled.syy;

    // Passo 4: o teste. t = β̂₁ ÷ EP(β̂₁), que é o mesmo número que
    // r·√(n − 2) ÷ √(1 − r²), mas calculado pelos resíduos, o que perde menos
    // dígitos quando r está perto de ±1.
    let residual_scaled = if perfect_fit { 0.0 } else { (sse / gl).sqrt() };
    let slope_std_error_scaled = residual_scaled / scaled.sxx.sqrt();
    let t = if perfect_fit {
        // Todos os pontos sobre a reta: o t "explode".
        if slope_scaled > 0.0 {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        }
    } else {
        slope_scaled / slope_std_error_scaled
    };
    let p_value = t_two_sided_p_value(t, degrees_of_freedom).ok_or(RegressionError::OutOfRange)?;
    let test = CorrelationTest {
        n,
        // No ajuste perfeito, o r calculado pode sair 0,9999999999999999 por
        // arredondamento; o valor certo é ±1.
        r: if perfect_fit { r.signum() } else { r },
        t,
        degrees_of_freedom,
        p_value,
        alpha,
        significant: p_value < alpha,
    };

    // Passo 5: decidir.
    if !test.significant {
        return Ok(SimpleRegression { test, model: None });
    }

    // Passo 6: a reta na unidade original. `ratio` desfaz a divisão pelas
    // escalas.
    let ratio = scaled.scale_y / scaled.scale_x;
    if !(ratio.is_finite() && ratio > 0.0) {
        return Err(RegressionError::OutOfRange);
    }
    let slope = slope_scaled * ratio;
    let intercept = mean_y - slope * mean_x;
    let residual_std_error = residual_scaled * scaled.scale_y;
    let slope_std_error = slope_std_error_scaled * ratio;
    let scaled_mean_x = mean_x / scaled.scale_x;
    let intercept_std_error =
        residual_std_error * (1.0 / n as f64 + scaled_mean_x * scaled_mean_x / scaled.sxx).sqrt();
    let t_star = t_critical_value(alpha, degrees_of_freedom).ok_or(RegressionError::OutOfRange)?;

    // A inclinação usa o t e o p-valor do próprio teste (são iguais; veja a
    // documentação). O intercepto tem o seu próprio teste.
    let slope_coefficient = Coefficient {
        estimate: slope,
        std_error: slope_std_error,
        t: (slope_std_error > 0.0).then_some(t),
        p_value: (slope_std_error > 0.0).then_some(p_value),
        ci_lower: slope - t_star * slope_std_error,
        ci_upper: slope + t_star * slope_std_error,
    };
    let intercept_coefficient =
        coefficient(intercept, intercept_std_error, degrees_of_freedom, t_star);

    let model = FittedModel {
        intercept: intercept_coefficient,
        slope: slope_coefficient,
        // R² = 1 − SQRes ÷ Syy (é o mesmo que r²).
        r_squared: (1.0 - sse / scaled.syy).clamp(0.0, 1.0),
        residual_std_error,
        confidence_level: 1.0 - alpha,
        perfect_fit,
    };
    if !all_finite(&model) {
        return Err(RegressionError::OutOfRange);
    }
    Ok(SimpleRegression {
        test,
        model: Some(model),
    })
}

/// Monta um parâmetro com o seu teste (t = estimativa ÷ erro-padrão) e o
/// intervalo de confiança.
fn coefficient(estimate: f64, std_error: f64, degrees_of_freedom: u64, t_star: f64) -> Coefficient {
    let (t, p_value) = if std_error > 0.0 {
        let t = estimate / std_error;
        (Some(t), t_two_sided_p_value(t, degrees_of_freedom))
    } else {
        (None, None)
    };
    Coefficient {
        estimate,
        std_error,
        t,
        p_value,
        ci_lower: estimate - t_star * std_error,
        ci_upper: estimate + t_star * std_error,
    }
}

/// A posição do primeiro valor que não é um número finito, se houver.
fn first_not_finite(data: &[f64]) -> Option<usize> {
    data.iter().position(|value| !value.is_finite())
}

/// Confere se todos os valores são iguais ao primeiro (tudo 0, tudo 1, …).
fn is_constant(data: &[f64]) -> bool {
    data.iter().all(|&value| value == data[0])
}

/// Ruído de arredondamento, ao quadrado, por par: (4·ε)², em que ε ≈ 2,2·10⁻¹⁶
/// é a precisão do `f64`. Resíduos com soma de quadrados abaixo de
/// n × isto × Syy são só arredondamento: o ajuste é perfeito.
const ROUNDING_NOISE: f64 = 16.0 * f64::EPSILON * f64::EPSILON;

/// As somas de quadrados e de produtos com os dados divididos pela escala.
///
/// Cada lista é dividida pelo seu maior valor absoluto (a "escala"); assim,
/// todo valor dividido fica entre −1 e 1 e os quadrados não estouram nem
/// somem.
struct ScaledSums {
    scale_x: f64,
    scale_y: f64,
    mean_x: f64,
    mean_y: f64,
    /// Σ (x'ᵢ − x̄')², com x' = x ÷ escala de x.
    sxx: f64,
    /// Σ (y'ᵢ − ȳ')².
    syy: f64,
    /// Σ (x'ᵢ − x̄')·(y'ᵢ − ȳ').
    sxy: f64,
}

impl ScaledSums {
    fn new(x: &[f64], y: &[f64], mean_x: f64, mean_y: f64) -> ScaledSums {
        let scale_x = largest_absolute(x);
        let scale_y = largest_absolute(y);
        let mut sums = ScaledSums {
            scale_x,
            scale_y,
            mean_x: mean_x / scale_x,
            mean_y: mean_y / scale_y,
            sxx: 0.0,
            syy: 0.0,
            sxy: 0.0,
        };
        for i in 0..x.len() {
            let dx = x[i] / scale_x - sums.mean_x;
            let dy = y[i] / scale_y - sums.mean_y;
            sums.sxx += dx * dx;
            sums.syy += dy * dy;
            sums.sxy += dx * dy;
        }
        sums
    }

    /// SQRes na escala dividida: Σ (dy − inclinação·dx)², a soma dos
    /// quadrados dos resíduos.
    fn residual_sum_of_squares(&self, x: &[f64], y: &[f64], slope_scaled: f64) -> f64 {
        let mut sum = 0.0;
        for i in 0..x.len() {
            let dx = x[i] / self.scale_x - self.mean_x;
            let dy = y[i] / self.scale_y - self.mean_y;
            let residual = dy - slope_scaled * dx;
            sum += residual * residual;
        }
        sum
    }
}

/// O maior valor absoluto da lista.
fn largest_absolute(data: &[f64]) -> f64 {
    let mut largest = 0.0;
    for &value in data {
        if value.abs() > largest {
            largest = value.abs();
        }
    }
    largest
}

/// Confere se todos os números do modelo são finitos.
fn all_finite(model: &FittedModel) -> bool {
    let coefficient_ok = |c: &Coefficient| {
        c.estimate.is_finite()
            && c.std_error.is_finite()
            && c.ci_lower.is_finite()
            && c.ci_upper.is_finite()
    };
    coefficient_ok(&model.intercept)
        && coefficient_ok(&model.slope)
        && model.residual_std_error.is_finite()
}

#[cfg(test)]
#[path = "simple_tests.rs"]
mod tests;
