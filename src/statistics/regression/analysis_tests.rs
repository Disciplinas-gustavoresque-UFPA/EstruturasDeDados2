// Testes de `analysis.rs`.

use super::{AnalysisError, AnalysisWarning, regress_on_each};
use crate::statistics::regression::test_support::assert_rel;
use crate::statistics::regression::{DataTable, RegressionError};

/// nota = resposta; horas explica bem; sono não explica; turma é constante.
fn tabela_escola() -> DataTable {
    DataTable::from_text(
        "horas,nota,sono,turma\n\
         1,2,7,1\n\
         2,4,5,1\n\
         3,5,8,1\n\
         4,7,6,1\n\
         5,8,7,1\n",
    )
    .unwrap()
}

#[test]
fn test_regresses_response_on_each_other_column_in_order() {
    let a = regress_on_each(&tabela_escola(), "nota", 0.05).unwrap();
    assert_eq!(a.response, "nota");
    assert_eq!(a.n, 5);
    let nomes: Vec<&str> = a.results.iter().map(|r| r.explanatory.as_str()).collect();
    assert_eq!(nomes, vec!["horas", "sono", "turma"]);
}

#[test]
fn test_response_is_y_and_column_is_x() {
    // nota = 0,7 + 1,5·horas (se x e y fossem trocados, a inclinação seria 0,658).
    let a = regress_on_each(&tabela_escola(), "nota", 0.05).unwrap();
    let modelo = a.results[0]
        .outcome
        .as_ref()
        .unwrap()
        .model
        .as_ref()
        .unwrap();
    assert_rel(modelo.slope.estimate, 1.5, 1e-12);
    assert_rel(modelo.intercept.estimate, 0.7, 1e-12);
}

#[test]
fn test_non_significant_and_constant_columns_do_not_stop_the_others() {
    let a = regress_on_each(&tabela_escola(), "nota", 0.05).unwrap();
    let sono = a.results[1].outcome.as_ref().unwrap();
    assert!(!sono.test.significant);
    assert!(sono.model.is_none());
    assert_eq!(a.results[2].outcome, Err(RegressionError::ConstantX));
}

#[test]
fn test_rejects_missing_response() {
    assert_eq!(
        regress_on_each(&tabela_escola(), "Nota", 0.05).err(),
        Some(AnalysisError::ResponseNotFound {
            name: "Nota".to_string()
        })
    );
    assert_eq!(
        regress_on_each(&DataTable::new(), "y", 0.05).err(),
        Some(AnalysisError::ResponseNotFound {
            name: "y".to_string()
        })
    );
}

#[test]
fn test_rejects_table_with_only_the_response() {
    let t = DataTable::from_text("y\n1\n2\n3\n").unwrap();
    assert_eq!(
        regress_on_each(&t, "y", 0.05).err(),
        Some(AnalysisError::NoExplanatory)
    );
}

#[test]
fn test_rejects_fewer_than_three_rows() {
    let t = DataTable::from_text("x,y\n1,2\n3,5\n").unwrap();
    assert_eq!(
        regress_on_each(&t, "y", 0.05).err(),
        Some(AnalysisError::TooFewRows { n: 2 })
    );
}

#[test]
fn test_rejects_constant_response_all_zeros_and_all_ones() {
    for valor in ["0", "1"] {
        let texto = format!("x,y\n1,{valor}\n2,{valor}\n3,{valor}\n4,{valor}\n");
        let t = DataTable::from_text(&texto).unwrap();
        assert_eq!(
            regress_on_each(&t, "y", 0.05).err(),
            Some(AnalysisError::ConstantResponse {
                name: "y".to_string()
            })
        );
    }
}

#[test]
fn test_rejects_everything_zero() {
    let t = DataTable::from_text("a,b,c\n0,0,0\n0,0,0\n0,0,0\n0,0,0\n").unwrap();
    assert_eq!(
        regress_on_each(&t, "b", 0.05).err(),
        Some(AnalysisError::ConstantResponse {
            name: "b".to_string()
        })
    );
}

#[test]
fn test_rejects_invalid_alpha() {
    for alfa in [0.0, 1.0, f64::NAN] {
        assert_eq!(
            regress_on_each(&tabela_escola(), "nota", alfa).err(),
            Some(AnalysisError::InvalidAlpha)
        );
    }
}

#[test]
fn test_warns_small_sample_and_multiple_tests() {
    let a = regress_on_each(&tabela_escola(), "nota", 0.05).unwrap();
    assert!(a.warnings.contains(&AnalysisWarning::SmallSample { n: 5 }));
    // 3 testes a 5%: chance de pelo menos um falso positivo = 1 − 0,95³ = 0,142625.
    let multiplos = a
        .warnings
        .iter()
        .find_map(|w| match w {
            AnalysisWarning::MultipleTests { count, chance } => Some((*count, *chance)),
            _ => None,
        })
        .expect("deveria avisar sobre os vários testes");
    assert_eq!(multiplos.0, 3);
    assert_rel(multiplos.1, 0.142_625, 1e-12);
}

#[test]
fn test_warns_perfect_fit_by_name() {
    let t = DataTable::from_text("x,y,dobro\n1,2,4\n2,3,6\n3,7,14\n4,8,16\n").unwrap();
    let a = regress_on_each(&t, "y", 0.05).unwrap();
    assert!(a.warnings.contains(&AnalysisWarning::PerfectFit {
        explanatory: "dobro".to_string()
    }));
}

#[test]
fn test_no_warnings_for_a_good_single_regression() {
    let x: Vec<f64> = (1..=20).map(|i| i as f64).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|v| 3.0 + 2.0 * v + if (*v as i64) % 2 == 0 { 0.5 } else { -0.5 })
        .collect();
    let mut t = DataTable::new();
    t.add_column("x", x).unwrap();
    t.add_column("y", y).unwrap();
    let a = regress_on_each(&t, "y", 0.05).unwrap();
    assert_eq!(a.warnings, vec![]);
}

#[test]
fn test_big_table() {
    // 100 mil linhas e 5 colunas: roda e acha a relação plantada em "x1".
    let n = 100_000;
    let mut estado: u64 = 2026;
    let mut sorteio = || {
        estado = estado
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (estado >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut t = DataTable::new();
    let x1: Vec<f64> = (0..n).map(|_| sorteio()).collect();
    let ruido: Vec<f64> = (0..n).map(|_| sorteio() - 0.5).collect();
    let y: Vec<f64> = (0..n).map(|i| 10.0 + 4.0 * x1[i] + ruido[i]).collect();
    t.add_column("y", y).unwrap();
    t.add_column("x1", x1).unwrap();
    for nome in ["x2", "x3", "x4"] {
        t.add_column(nome, (0..n).map(|_| sorteio()).collect())
            .unwrap();
    }
    let a = regress_on_each(&t, "y", 0.05).unwrap();
    let m = a.results[0]
        .outcome
        .as_ref()
        .unwrap()
        .model
        .as_ref()
        .unwrap();
    assert!(
        (m.slope.estimate - 4.0).abs() < 0.05,
        "inclinação {}",
        m.slope.estimate
    );
}

#[test]
fn test_messages_tell_what_to_do() {
    let msg = AnalysisError::TooFewRows { n: 2 }.to_string();
    assert!(msg.contains('2') && msg.contains('3'), "{msg}");
    let msg = AnalysisWarning::MultipleTests {
        count: 3,
        chance: 0.142_625,
    }
    .to_string();
    assert!(msg.contains("14%"), "{msg}");
}
