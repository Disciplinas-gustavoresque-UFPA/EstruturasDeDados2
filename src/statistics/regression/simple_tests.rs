// Testes de `simple.rs` (arquivo separado para o código principal ficar curto).
// Os valores esperados foram conferidos com uma referência independente.

use super::{RegressionError, SimpleRegression, simple_linear_regression};
use crate::statistics::regression::test_support::assert_rel;

const TOL: f64 = 1e-10;

fn rodar(x: &[f64], y: &[f64], alfa: f64) -> SimpleRegression {
    simple_linear_regression(x, y, alfa).expect("deveria rodar")
}

// Exemplo feito à mão no guia: x = 1..5, y = 2, 4, 5, 7, 8.
const X_A: [f64; 5] = [1.0, 2.0, 3.0, 4.0, 5.0];
const Y_A: [f64; 5] = [2.0, 4.0, 5.0, 7.0, 8.0];

#[test]
fn test_hand_example_correlation_test() {
    let r = rodar(&X_A, &Y_A, 0.05);
    assert_eq!(r.test.n, 5);
    assert_eq!(r.test.degrees_of_freedom, 3);
    assert_rel(r.test.r, 0.993_399_267_798_782_6, TOL);
    assert_rel(r.test.t, 15.0, TOL);
    assert_rel(r.test.p_value, 0.000_643_119_326_933_661_6, 1e-9);
    assert!(r.test.significant);
}

#[test]
fn test_hand_example_model() {
    let m = rodar(&X_A, &Y_A, 0.05)
        .model
        .expect("p < α: deveria haver modelo");
    assert_rel(m.intercept.estimate, 0.7, TOL);
    assert_rel(m.intercept.std_error, 0.331_662_479_035_539_3, TOL);
    assert_rel(m.intercept.t.unwrap(), 2.110_579_412_044_356, TOL);
    assert_rel(m.intercept.p_value.unwrap(), 0.125_298_086_657_690_4, 1e-9);
    assert_rel(m.intercept.ci_lower, -0.355_498_031_007_885_1, 1e-9);
    assert_rel(m.intercept.ci_upper, 1.755_498_031_007_889, 1e-9);
    assert_rel(m.slope.estimate, 1.5, TOL);
    assert_rel(m.slope.std_error, 0.1, TOL);
    assert_rel(m.slope.t.unwrap(), 15.0, TOL);
    assert_rel(m.slope.ci_lower, 1.181_755_369_471_63, 1e-9);
    assert_rel(m.slope.ci_upper, 1.818_244_630_528_37, 1e-9);
    assert_rel(m.r_squared, 0.986_842_105_263_157_9, TOL);
    assert_rel(m.residual_std_error, 0.316_227_766_016_837_4, TOL);
    assert_rel(m.confidence_level, 0.95, TOL);
    assert!(!m.perfect_fit);
}

#[test]
fn test_slope_test_is_the_correlation_test() {
    // Na regressão simples, testar β₁ = 0 é o mesmo que testar ρ = 0.
    let r = rodar(&X_A, &Y_A, 0.05);
    let m = r.model.unwrap();
    assert_eq!(m.slope.t, Some(r.test.t));
    assert_eq!(m.slope.p_value, Some(r.test.p_value));
}

#[test]
fn test_not_significant_has_no_model() {
    let r = rodar(&X_A, &[2.0, 4.0, 5.0, 4.0, 5.0], 0.05);
    assert_rel(r.test.r, 0.774_596_669_241_483_4, TOL);
    assert_rel(r.test.t, 2.121_320_343_559_643, TOL);
    assert_rel(r.test.p_value, 0.124_027_062_657_554_5, 1e-9);
    assert!(!r.test.significant);
    assert!(r.model.is_none());
}

#[test]
fn test_anscombe_quartet() {
    // Quatro conjuntos com quase a mesma reta (ŷ ≈ 3 + 0,5x) e r ≈ 0,816.
    let x = [10.0, 8.0, 13.0, 9.0, 11.0, 14.0, 6.0, 4.0, 12.0, 7.0, 5.0];
    let x4 = [8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 19.0, 8.0, 8.0, 8.0];
    // (x, y, r, p-valor, β̂₀, β̂₁)
    type Caso<'a> = (&'a [f64], [f64; 11], f64, f64, f64, f64);
    let casos: [Caso; 4] = [
        (
            &x,
            [
                8.04, 6.95, 7.58, 8.81, 8.33, 9.96, 7.24, 4.26, 10.84, 4.82, 5.68,
            ],
            0.816_420_516_344_839_9,
            0.002_169_628_873_078_792,
            3.000_090_909_090_91,
            0.500_090_909_090_909_1,
        ),
        (
            &x,
            [
                9.14, 8.14, 8.74, 8.77, 9.26, 8.10, 6.13, 3.10, 9.13, 7.26, 4.74,
            ],
            0.816_236_506_000_242_9,
            0.002_178_816_236_910_791,
            3.000_909_090_909_092,
            0.5,
        ),
        (
            &x,
            [
                7.46, 6.77, 12.74, 7.11, 7.81, 8.84, 6.08, 5.39, 8.15, 6.42, 5.73,
            ],
            0.816_286_739_489_598_2,
            0.002_176_305_279_228_026,
            3.002_454_545_454_545,
            0.499_727_272_727_272_7,
        ),
        (
            &x4,
            [
                6.58, 5.76, 7.71, 8.84, 8.47, 7.04, 5.25, 12.50, 5.56, 7.91, 6.89,
            ],
            0.816_521_436_888_503,
            0.002_164_602_347_197_21,
            3.001_727_272_727_27,
            0.499_909_090_909_091_1,
        ),
    ];
    for (x, y, r_esp, p_esp, b0, b1) in casos {
        let r = rodar(x, &y, 0.05);
        assert_rel(r.test.r, r_esp, TOL);
        assert_rel(r.test.p_value, p_esp, 1e-9);
        let m = r.model.unwrap();
        assert_rel(m.intercept.estimate, b0, 1e-9);
        assert_rel(m.slope.estimate, b1, 1e-9);
    }
}

#[test]
fn test_negative_relation() {
    let r = rodar(
        &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        &[9.1, 8.3, 8.4, 6.0, 5.2, 5.9, 3.1, 2.2],
        0.05,
    );
    assert_rel(r.test.r, -0.959_037_218_997_830_8, TOL);
    assert_rel(r.test.t, -8.292_682_285_726_622, 1e-9);
    let m = r.model.unwrap();
    assert_rel(m.slope.estimate, -0.983_333_333_333_333_1, TOL);
    assert_rel(m.intercept.estimate, 10.45, TOL);
    assert_rel(m.intercept.p_value.unwrap(), 2.269_944_495_640_754e-6, 1e-8);
    assert_rel(m.slope.ci_lower, -1.273_484_324_780_414, 1e-9);
    assert_rel(m.slope.ci_upper, -0.693_182_341_886_251_8, 1e-9);
}

#[test]
fn test_alpha_decides_and_sets_confidence_level() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let y = [1.2, 3.1, 2.2, 4.9, 3.4, 5.5];
    // p ≈ 0,0404: significativo a 5%, mas não a 1%.
    assert!(rodar(&x, &y, 0.05).model.is_some());
    let a1 = rodar(&x, &y, 0.01);
    assert!(!a1.test.significant);
    assert!(a1.model.is_none());
    // Com α = 0,01, o intervalo é de 99%.
    let m = rodar(&X_A, &Y_A, 0.01).model.unwrap();
    assert_rel(m.confidence_level, 0.99, TOL);
    assert_rel(m.slope.ci_lower, 0.915_909_069_026_665_4, 1e-9);
    assert_rel(m.slope.ci_upper, 2.084_090_930_973_334, 1e-9);
}

#[test]
fn test_perfect_line() {
    // y = 2x + 1: todos os pontos sobre a reta.
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let y = [3.0, 5.0, 7.0, 9.0, 11.0, 13.0];
    let r = rodar(&x, &y, 0.05);
    assert_eq!(r.test.r, 1.0);
    assert_eq!(r.test.t, f64::INFINITY);
    assert_eq!(r.test.p_value, 0.0);
    let m = r.model.unwrap();
    assert!(m.perfect_fit);
    assert_rel(m.slope.estimate, 2.0, TOL);
    assert_rel(m.intercept.estimate, 1.0, TOL);
    assert_eq!(m.slope.std_error, 0.0);
    assert_eq!(m.slope.t, None);
    assert_eq!(m.slope.p_value, None);
    assert_eq!(m.r_squared, 1.0);
    assert_eq!(m.residual_std_error, 0.0);
    assert_rel(m.slope.ci_lower, 2.0, TOL);
    assert_rel(m.slope.ci_upper, 2.0, TOL);
}

#[test]
fn test_almost_perfect_line_is_not_called_perfect() {
    // y = 2x + 1 com um ruído de um milionésimo: r = 0,99999999999997.
    // Não é ajuste perfeito: o erro-padrão é pequeno, mas existe.
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let ruido = [1e-6, -1e-6, 0.0, 1e-6, -1e-6, 0.0];
    let y: Vec<f64> = (0..6).map(|i| 2.0 * x[i] + 1.0 + ruido[i]).collect();
    let m = rodar(&x, &y, 0.05).model.unwrap();
    assert!(!m.perfect_fit);
    assert_rel(m.slope.estimate, 1.999_999_885_714_285_3, 1e-12);
    assert_rel(m.intercept.estimate, 1.000_000_400_000_000_2, 1e-12);
    assert_rel(m.slope.std_error, 2.321_153_830_042_57e-7, 1e-6);
}

#[test]
fn test_perfect_decreasing_line() {
    let r = rodar(&[0.0, 1.0, 2.0, 3.0], &[10.0, 7.0, 4.0, 1.0], 0.05);
    assert_eq!(r.test.r, -1.0);
    assert_eq!(r.test.t, f64::NEG_INFINITY);
    let m = r.model.unwrap();
    assert!(m.perfect_fit);
    assert_rel(m.slope.estimate, -3.0, TOL);
    assert_rel(m.intercept.estimate, 10.0, TOL);
}

#[test]
fn test_zero_correlation() {
    // Uma parábola simétrica: relação forte, mas nada linear (r = 0).
    let r = rodar(
        &[-2.0, -1.0, 0.0, 1.0, 2.0],
        &[4.0, 1.0, 0.0, 1.0, 4.0],
        0.05,
    );
    assert_eq!(r.test.r, 0.0);
    assert_eq!(r.test.t, 0.0);
    assert_eq!(r.test.p_value, 1.0);
    assert!(r.model.is_none());
}

#[test]
fn test_predict() {
    let m = rodar(&X_A, &Y_A, 0.05).model.unwrap();
    assert_rel(m.predict(6.0), 0.7 + 1.5 * 6.0, TOL);
    assert_rel(m.predict(0.0), 0.7, TOL);
}

#[test]
fn test_huge_and_tiny_values() {
    for escala in [1e200, 1e-200, 1e300, 1e-300] {
        let x: Vec<f64> = X_A.iter().map(|v| v * escala).collect();
        let y: Vec<f64> = Y_A.iter().map(|v| v * escala).collect();
        let r = rodar(&x, &y, 0.05);
        assert_rel(r.test.r, 0.993_399_267_798_782_6, 1e-9);
        assert_rel(r.test.t, 15.0, 1e-9);
        let m = r.model.unwrap();
        assert_rel(m.slope.estimate, 1.5, 1e-9);
        assert_rel(m.intercept.estimate, 0.7 * escala, 1e-9);
        assert_rel(m.slope.std_error, 0.1, 1e-9);
    }
}

#[test]
fn test_different_scales_that_fit() {
    // x em 10¹⁵⁰ e y em 10⁻¹⁵⁰: a inclinação é 1,5·10⁻³⁰⁰, que ainda cabe no f64.
    let x: Vec<f64> = X_A.iter().map(|v| v * 1e150).collect();
    let y: Vec<f64> = Y_A.iter().map(|v| v * 1e-150).collect();
    let m = rodar(&x, &y, 0.05).model.unwrap();
    assert_rel(m.slope.estimate, 1.5e-300, 1e-9);
}

#[test]
fn test_scales_that_do_not_fit() {
    // x em 10⁻²⁰⁰ e y em 10²⁰⁰: a inclinação seria 1,5·10⁴⁰⁰, maior que o maior f64.
    let x: Vec<f64> = X_A.iter().map(|v| v * 1e-200).collect();
    let y: Vec<f64> = Y_A.iter().map(|v| v * 1e200).collect();
    assert_eq!(
        simple_linear_regression(&x, &y, 0.05).err(),
        Some(RegressionError::OutOfRange)
    );
}

#[test]
fn test_rejects_different_lengths() {
    assert_eq!(
        simple_linear_regression(&[1.0, 2.0, 3.0], &[1.0, 2.0], 0.05).err(),
        Some(RegressionError::DifferentLengths { x_len: 3, y_len: 2 })
    );
}

#[test]
fn test_rejects_fewer_than_three_pairs() {
    for n in 0..3 {
        let v: Vec<f64> = (0..n).map(|i| i as f64).collect();
        assert_eq!(
            simple_linear_regression(&v, &v, 0.05).err(),
            Some(RegressionError::TooFewPairs { n })
        );
    }
}

#[test]
fn test_rejects_nan_and_infinity_with_position() {
    assert_eq!(
        simple_linear_regression(&[1.0, 2.0, f64::NAN, 4.0], &[1.0, 2.0, 3.0, 5.0], 0.05).err(),
        Some(RegressionError::NotFinite {
            variable: "x",
            index: 2
        })
    );
    assert_eq!(
        simple_linear_regression(&[1.0, 2.0, 3.0, 4.0], &[1.0, f64::INFINITY, 3.0, 5.0], 0.05)
            .err(),
        Some(RegressionError::NotFinite {
            variable: "y",
            index: 1
        })
    );
}

#[test]
fn test_rejects_constant_x_all_zeros_and_all_ones() {
    for valor in [0.0, 1.0, -7.5] {
        assert_eq!(
            simple_linear_regression(&[valor; 6], &[1.0, 2.0, 3.0, 4.0, 5.0, 7.0], 0.05).err(),
            Some(RegressionError::ConstantX)
        );
    }
}

#[test]
fn test_rejects_constant_y_all_zeros_and_all_ones() {
    for valor in [0.0, 1.0, 1e300] {
        assert_eq!(
            simple_linear_regression(&[1.0, 2.0, 3.0, 4.0, 5.0, 7.0], &[valor; 6], 0.05).err(),
            Some(RegressionError::ConstantY)
        );
    }
}

#[test]
fn test_rejects_invalid_alpha() {
    for alfa in [0.0, 1.0, -0.05, 1.5, f64::NAN, f64::INFINITY] {
        assert_eq!(
            simple_linear_regression(&X_A, &Y_A, alfa).err(),
            Some(RegressionError::InvalidAlpha),
            "α = {alfa}"
        );
    }
}

#[test]
fn test_error_messages_point_to_the_problem() {
    let msg = RegressionError::NotFinite {
        variable: "y",
        index: 4,
    }
    .to_string();
    assert!(
        msg.contains('5'),
        "a mensagem deve dizer a posição para quem lê (5ª): {msg}"
    );
    assert!(msg.contains('y'));
    let msg = RegressionError::DifferentLengths { x_len: 7, y_len: 9 }.to_string();
    assert!(msg.contains('7') && msg.contains('9'), "{msg}");
}
