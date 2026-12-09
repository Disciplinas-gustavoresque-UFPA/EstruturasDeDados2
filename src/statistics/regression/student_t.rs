//! A distribuição **t de Student**: o p-valor e o valor crítico, calculados à mão.
//!
//! A regressão usa a t de Student para responder a uma pergunta: "a relação
//! que vi nos dados é forte o bastante para não ser só obra do acaso?". As
//! duas funções deste arquivo fazem a parte de "consultar a tabela da t", que
//! nos livros é feita numa tabela impressa no fim do capítulo.

use std::f64::consts::PI;

/// Calcula o **p-valor bilateral** da t de Student: a chance de, só por
/// acaso, aparecer um valor tão longe de zero quanto `t` (para cima **ou**
/// para baixo).
///
/// # O que é
///
/// Imagine a curva em forma de sino da t de Student, centrada em zero. O
/// p-valor é a **área das duas pontas** da curva: a área à direita de |t|
/// somada à área à esquerda de −|t|.
///
/// ```text
///                 ▁▂▄▆█▆▄▂▁
///          ░░▁▂▄██████████████▄▂▁░░
///     ─────┴──────────┴──────────┴─────
///        −|t|         0         |t|
///     ░░ = p-valor (as duas pontas)
/// ```
///
/// - p-valor perto de 1: `t` perto de zero, nada de especial.
/// - p-valor perto de 0: `t` muito longe de zero, difícil de acontecer por acaso.
///
/// A forma da curva depende dos **graus de liberdade** (gl). Na regressão
/// simples, gl = n − 2, em que n é o número de pares (x, y).
///
/// # Como a conta é feita
///
/// Para gl **inteiro** existe uma fórmula exata com uma soma finita (livro de
/// Abramowitz e Stegun, fórmulas 26.7.3 e 26.7.4). Primeiro, um ângulo:
///
/// ```text
/// θ = arco-tangente( t ÷ √gl )        (um ângulo entre 0 e 90 graus)
/// ```
///
/// Depois, a área do **meio** da curva, entre −t e t, que chamamos de A:
///
/// ```text
/// gl = 1:          A = (2/π)·θ
/// gl ímpar ≥ 3:    A = (2/π)·[ θ + sen θ·cos θ·(1 + (2/3)·cos²θ + (2·4)/(3·5)·cos⁴θ + …) ]
/// gl par:          A = sen θ·[ 1 + (1/2)·cos²θ + (1·3)/(2·4)·cos⁴θ + … ]
/// ```
///
/// A soma entre colchetes tem um número **fixo** de parcelas:
/// (gl − 3)/2 parcelas depois do 1 quando gl é ímpar e (gl − 2)/2 quando gl é par.
/// O p-valor é o que sobra fora do meio:
///
/// ```text
/// p-valor = 1 − A
/// ```
///
/// # Exemplo, passo a passo (t = 2, gl = 3)
///
/// ```text
/// θ     = arco-tangente(2 ÷ √3)       = 0,8571 radiano
/// sen θ = 2 ÷ √7 = 0,7559     cos θ = √3 ÷ √7 = 0,6547
/// gl = 3 é ímpar, e a soma entre colchetes tem só o 1:
/// A     = (2/π)·(0,8571 + 0,7559 × 0,6547 × 1) = (2/π)·1,3520 = 0,8607
/// p     = 1 − 0,8607 = 0,1393
/// ```
///
/// Ou seja, com 3 graus de liberdade, um t de 2 aparece por acaso em cerca de
/// 14% das vezes: não é raro.
///
/// # Um atalho que não muda o resultado
///
/// Cada parcela da soma é a anterior multiplicada por um número menor que
/// cos²θ (que é menor que 1). Então, depois de uma parcela de valor `termo`,
/// **tudo o que falta somar** é menor que `termo ÷ (1 − cos²θ)`. Quando isso
/// fica abaixo de 10⁻¹⁷ da soma, as parcelas restantes já não mudam nenhum
/// dígito do `f64`, e a conta para. Com muitos graus de liberdade, isso
/// economiza a maior parte do trabalho.
///
/// # Casos especiais
///
/// - `t = 0` → p-valor 1 (nada mais comum que o próprio centro).
/// - `t` infinito → p-valor 0.
/// - `t` negativo → o mesmo p-valor de `−t` (a curva é simétrica).
/// - `t` = `NaN` ou gl = 0 → `None` (não existe resposta).
/// - p-valores menores que uns 10⁻¹⁵ são só ruído de arredondamento (podem
///   até aparecer como 0): o `f64` guarda uns 16 dígitos, e `1 − A` com A
///   quase igual a 1 perde os últimos. Para decidir um teste com α = 0,05,
///   isso não faz diferença: leia como "p-valor praticamente zero".
///
/// # Complexidade
///
/// - Tempo: O(gl) no pior caso (uma parcela por vez, até gl/2 parcelas);
///   em geral bem menos, por causa do atalho.
/// - Espaço: O(1).
pub fn t_two_sided_p_value(t: f64, degrees_of_freedom: u64) -> Option<f64> {
    if t.is_nan() || degrees_of_freedom == 0 {
        return None;
    }
    if t.is_infinite() {
        return Some(0.0);
    }
    if t == 0.0 {
        return Some(1.0);
    }
    let t = t.abs();
    let gl = degrees_of_freedom as f64;

    // sen²θ = t² ÷ (gl + t²) e cos²θ = gl ÷ (gl + t²). Para t grande, t²
    // poderia estourar o f64; por isso, quando t ≥ 1, a conta é feita com
    // q = gl ÷ t², que é a mesma fração reescrita.
    let (sin_squared, cos_squared) = if t >= 1.0 {
        let q = gl / (t * t);
        (1.0 / (1.0 + q), q / (1.0 + q))
    } else {
        let total = gl + t * t;
        (t * t / total, gl / total)
    };
    let sin = sin_squared.sqrt();
    let cos = cos_squared.sqrt();

    let middle_area = if degrees_of_freedom.is_multiple_of(2) {
        // gl par: A = sen θ·[1 + (1/2)cos²θ + (1·3)/(2·4)cos⁴θ + …]
        let terms = (degrees_of_freedom - 2) / 2;
        let sum = finite_series(cos_squared, terms, |k| (2 * k - 1) as f64 / (2 * k) as f64);
        sin * sum
    } else {
        // gl ímpar: θ entra na conta. atan2(t, √gl) = arco-tangente(t ÷ √gl),
        // sem dividir (não estoura quando t é enorme).
        let theta = t.atan2(gl.sqrt());
        if degrees_of_freedom == 1 {
            2.0 * theta / PI
        } else {
            let terms = (degrees_of_freedom - 3) / 2;
            let sum = finite_series(cos_squared, terms, |k| (2 * k) as f64 / (2 * k + 1) as f64);
            2.0 / PI * (theta + sin * cos * sum)
        }
    };

    // O arredondamento pode deixar A um tiquinho acima de 1; o p-valor nunca
    // é negativo.
    Some((1.0 - middle_area).clamp(0.0, 1.0))
}

/// A soma `1 + c·f(1) + c²·f(1)·f(2) + …`, com `terms` parcelas depois do 1.
///
/// Cada parcela é a anterior × `ratio(k)` × `cos_squared`. Para no atalho
/// descrito em [`t_two_sided_p_value`]: quando o que falta somar não muda
/// mais o resultado.
fn finite_series(cos_squared: f64, terms: u64, ratio: impl Fn(u64) -> f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let gap = 1.0 - cos_squared;
    for k in 1..=terms {
        term *= ratio(k) * cos_squared;
        sum += term;
        if gap > 0.0 && term < 1e-17 * sum * gap {
            break;
        }
    }
    sum
}

/// Calcula o **valor crítico bilateral** da t de Student: o número `t*` tal
/// que o p-valor de `t*` é exatamente `alpha`.
///
/// # Para que serve
///
/// É o número da "tabela da t" usado nos intervalos de confiança. Com
/// α = 0,05 e 10 graus de liberdade, o valor é 2,228: só 5% da área da curva
/// fica além de ±2,228. Um intervalo de confiança de 95% para um parâmetro é:
///
/// ```text
/// estimativa ± t* × erro-padrão
/// ```
///
/// # Como a conta é feita: bissecção
///
/// O p-valor só diminui quando `t` cresce (de 1, em t = 0, até perto de 0).
/// Então basta "chutar e cortar ao meio":
///
/// 1. Começar com o intervalo [0, 1] e dobrar o lado direito até o p-valor
///    ficar abaixo de α (assim o `t*` procurado está dentro do intervalo).
/// 2. Olhar o meio do intervalo. Se o p-valor do meio ainda é maior que α, o
///    `t*` está à direita; senão, à esquerda. Jogar fora a metade errada.
/// 3. Repetir até o intervalo não poder mais encolher no `f64`.
///
/// Cada volta divide o intervalo por 2; umas 60 voltas bastam para chegar ao
/// último dígito do `f64`.
///
/// # Quando a resposta é `None`
///
/// - `alpha` fora do intervalo aberto (0, 1), `NaN` ou infinito;
/// - gl = 0.
///
/// # Complexidade
///
/// - Tempo: O(gl × voltas), com umas 60 a 70 voltas (cada volta calcula um
///   p-valor).
/// - Espaço: O(1).
pub fn t_critical_value(alpha: f64, degrees_of_freedom: u64) -> Option<f64> {
    // `alpha > 0.0 && alpha < 1.0` também recusa NaN (toda comparação com NaN
    // é falsa).
    if !(alpha > 0.0 && alpha < 1.0) || degrees_of_freedom == 0 {
        return None;
    }
    let p_value = |t: f64| t_two_sided_p_value(t, degrees_of_freedom).unwrap_or(0.0);

    // Passo 1: achar um lado direito com p-valor abaixo de α.
    let mut low = 0.0;
    let mut high = 1.0;
    while p_value(high) > alpha {
        low = high;
        high *= 2.0;
        if high.is_infinite() {
            return None;
        }
    }
    // Passos 2 e 3: cortar ao meio até o intervalo não encolher mais.
    loop {
        let middle = low + (high - low) / 2.0;
        if middle <= low || middle >= high {
            break;
        }
        if p_value(middle) > alpha {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(low + (high - low) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::{t_critical_value, t_two_sided_p_value};
    use crate::statistics::regression::test_support::assert_rel;

    fn p(t: f64, gl: u64) -> f64 {
        t_two_sided_p_value(t, gl).expect("deveria haver p-valor")
    }

    #[test]
    fn test_p_value_matches_table_for_odd_and_even_degrees_of_freedom() {
        // (t, gl, p bilateral) conferidos com uma tabela de referência.
        let casos = [
            (2.0, 1, 0.295_167_235_300_866_4),
            (2.0, 2, 0.183_503_419_072_273_9),
            (2.0, 3, 0.139_325_968_558_843_1),
            (2.0, 4, 0.116_116_523_516_815_5),
            (2.0, 10, 0.073_388_034_770_740_39),
            (2.5, 101, 0.014_029_321_352_564_14),
            (0.5, 7, 0.632_407_135_689_284_2),
            (15.0, 3, 0.000_643_119_326_933_665_1),
            (40.0, 2, 0.000_624_414_672_184_740_6),
            (3.7, 25, 0.001_065_910_494_874_308),
        ];
        for (t, gl, esperado) in casos {
            assert_rel(p(t, gl), esperado, 1e-12);
        }
    }

    #[test]
    fn test_p_value_is_symmetric_in_t() {
        assert_rel(p(-2.0, 3), 0.139_325_968_558_843_1, 1e-12);
    }

    #[test]
    fn test_p_value_at_zero_is_one() {
        assert_eq!(p(0.0, 7), 1.0);
        assert_eq!(p(0.0, 8), 1.0);
    }

    #[test]
    fn test_p_value_of_infinite_t_is_zero() {
        assert_eq!(p(f64::INFINITY, 5), 0.0);
        assert_eq!(p(f64::NEG_INFINITY, 6), 0.0);
    }

    #[test]
    fn test_p_value_with_huge_degrees_of_freedom() {
        // Um milhão de graus de liberdade: a t já é quase a normal (p ≈ 0,0455).
        assert_rel(p(2.0, 1_000_000), 0.045_500_533_851_319_16, 1e-9);
        assert_rel(p(2.0, 999_999), 0.045_500_533_851_589_12, 1e-9);
        assert_rel(p(1e-8, 1000), 0.999_999_992_023_148_8, 1e-12);
    }

    #[test]
    fn test_p_value_rejects_nan_and_zero_degrees_of_freedom() {
        assert_eq!(t_two_sided_p_value(f64::NAN, 5), None);
        assert_eq!(t_two_sided_p_value(2.0, 0), None);
    }

    #[test]
    fn test_p_value_stays_between_zero_and_one() {
        for gl in 1..=60 {
            for passo in 0..=400 {
                let valor = p(passo as f64 * 0.25, gl);
                assert!(
                    (0.0..=1.0).contains(&valor),
                    "t = {}, gl = {gl}: p = {valor}",
                    passo as f64 * 0.25
                );
            }
        }
    }

    #[test]
    fn test_p_value_decreases_as_t_grows() {
        for gl in [1, 2, 3, 9, 30] {
            let mut anterior = p(0.0, gl);
            for passo in 1..=200 {
                let atual = p(passo as f64 * 0.1, gl);
                // Tolerância de 10⁻¹⁴: abaixo disso o p-valor é só ruído de
                // arredondamento (veja "Casos especiais" na documentação).
                assert!(
                    atual <= anterior + 1e-14,
                    "gl = {gl}: p subiu de {anterior} para {atual}"
                );
                anterior = atual;
            }
        }
    }

    #[test]
    fn test_critical_value_matches_table() {
        // (α, gl, valor crítico bilateral) conferidos com uma tabela de referência.
        let casos = [
            (0.05, 1, 12.706_204_736_174_69),
            (0.05, 10, 2.228_138_851_986_274),
            (0.05, 30, 2.042_272_456_301_238),
            (0.01, 5, 4.032_142_983_555_229),
            (0.10, 3, 2.353_363_434_801_825),
            (1e-6, 2, 999.999_250_040_977),
            (0.5, 8, 0.706_386_612_644_838_6),
            (0.05, 100_000, 1.959_987_707_534_609),
        ];
        for (alfa, gl, esperado) in casos {
            assert_rel(
                t_critical_value(alfa, gl).expect("deveria haver valor crítico"),
                esperado,
                1e-10,
            );
        }
    }

    #[test]
    fn test_critical_value_rejects_invalid_alpha() {
        for alfa in [0.0, 1.0, -0.1, 1.5, f64::NAN, f64::INFINITY] {
            assert_eq!(t_critical_value(alfa, 5), None, "α = {alfa}");
        }
        assert_eq!(t_critical_value(0.05, 0), None);
    }
}
