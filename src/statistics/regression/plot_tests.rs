// Testes de `plot.rs`.

use super::{MAX_POINTS, PlotLabels, nice_ticks, residual_plot_svg, scatter_plot_svg};
use crate::statistics::regression::simple_linear_regression;

fn rotulos() -> PlotLabels<'static> {
    PlotLabels {
        title: "nota × horas",
        x_label: "horas",
        y_label: "nota",
    }
}

/// Os valores numéricos do atributo `nome="..."` de todas as tags `tag`.
fn atributos(svg: &str, tag: &str, nome: &str) -> Vec<f64> {
    let mut valores = Vec::new();
    for pedaco in svg.split(&format!("<{tag} ")).skip(1) {
        let fim = pedaco.find('>').unwrap();
        let tag_inteira = &pedaco[..fim];
        let chave = format!(" {nome}=\"");
        let inicio = tag_inteira
            .find(&chave)
            .map(|i| i + chave.len())
            .unwrap_or_else(|| {
                let chave0 = format!("{nome}=\"");
                assert!(
                    tag_inteira.starts_with(&chave0),
                    "sem {nome} em <{tag} {tag_inteira}>"
                );
                chave0.len()
            });
        let resto = &tag_inteira[inicio..];
        valores.push(resto[..resto.find('"').unwrap()].parse().unwrap());
    }
    valores
}

fn contar(svg: &str, trecho: &str) -> usize {
    svg.matches(trecho).count()
}

#[test]
fn test_scatter_has_one_circle_per_point_and_the_line() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0, 4.0, 5.0, 7.0, 8.0];
    let modelo = simple_linear_regression(&x, &y, 0.05)
        .unwrap()
        .model
        .unwrap();
    let svg = scatter_plot_svg(&x, &y, Some(&modelo), &rotulos());
    assert!(svg.starts_with("<svg "));
    assert!(svg.trim_end().ends_with("</svg>"));
    assert_eq!(contar(&svg, "<circle "), 5);
    assert_eq!(contar(&svg, "class=\"reta\""), 1);
}

#[test]
fn test_scatter_without_model_has_no_line() {
    let svg = scatter_plot_svg(&[1.0, 2.0, 3.0], &[2.0, 1.0, 3.0], None, &rotulos());
    assert_eq!(contar(&svg, "<circle "), 3);
    assert_eq!(contar(&svg, "class=\"reta\""), 0);
}

#[test]
fn test_points_of_a_perfect_line_are_drawn_on_the_line() {
    // Se a conversão de coordenadas estiver errada, os pontos saem da reta.
    let x = [-3.0, 0.5, 2.0, 7.0, 11.0];
    let y: Vec<f64> = x.iter().map(|v| 4.0 - 1.5 * v).collect();
    let modelo = simple_linear_regression(&x, &y, 0.05)
        .unwrap()
        .model
        .unwrap();
    let svg = scatter_plot_svg(&x, &y, Some(&modelo), &rotulos());
    let (cx, cy) = (
        atributos(&svg, "circle", "cx"),
        atributos(&svg, "circle", "cy"),
    );
    let reta = svg.split("class=\"reta\"").next().unwrap();
    let linha = &reta[reta.rfind("<line ").unwrap()..];
    let pegar = |nome: &str| atributos(&format!("{linha}>"), "line", nome)[0];
    let (x1, y1, x2, y2) = (pegar("x1"), pegar("y1"), pegar("x2"), pegar("y2"));
    for i in 0..cx.len() {
        // distância do ponto à reta que passa por (x1, y1) e (x2, y2)
        let d = ((y2 - y1) * cx[i] - (x2 - x1) * cy[i] + x2 * y1 - y2 * x1).abs()
            / ((y2 - y1).powi(2) + (x2 - x1).powi(2)).sqrt();
        assert!(d < 0.5, "ponto {i} a {d} pixels da reta");
    }
}

#[test]
fn test_points_stay_inside_the_drawing_area() {
    let x = [1e300, -1e300, 5e299, 0.0];
    let y = [1e-300, 3e-300, -2e-300, 0.0];
    let svg = scatter_plot_svg(&x, &y, None, &rotulos());
    assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
    let largura = atributos(&svg, "svg", "width")[0];
    let altura = atributos(&svg, "svg", "height")[0];
    for (cx, cy) in atributos(&svg, "circle", "cx")
        .into_iter()
        .zip(atributos(&svg, "circle", "cy"))
    {
        assert!(
            cx > 0.0 && cx < largura && cy > 0.0 && cy < altura,
            "({cx}, {cy}) fora"
        );
    }
}

#[test]
fn test_labels_are_escaped() {
    let r = PlotLabels {
        title: "a < b & c",
        x_label: "\"x\"",
        y_label: "y>0",
    };
    let svg = scatter_plot_svg(&[1.0, 2.0, 3.0], &[1.0, 3.0, 2.0], None, &r);
    assert!(svg.contains("a &lt; b &amp; c"));
    assert!(svg.contains("&quot;x&quot;"));
    assert!(svg.contains("y&gt;0"));
}

#[test]
fn test_many_points_are_sampled_and_the_drawing_says_so() {
    let n = 100_000;
    let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let y: Vec<f64> = (0..n).map(|i| ((i * 7919) % 1000) as f64).collect();
    let svg = scatter_plot_svg(&x, &y, None, &rotulos());
    assert_eq!(contar(&svg, "<circle "), MAX_POINTS);
    assert!(
        svg.contains("5.000 de 100.000"),
        "deveria avisar a amostragem"
    );
}

#[test]
fn test_residual_plot_has_zero_line_and_one_circle_per_point() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0, 4.0, 5.0, 7.0, 8.0];
    let modelo = simple_linear_regression(&x, &y, 0.05)
        .unwrap()
        .model
        .unwrap();
    let svg = residual_plot_svg(&x, &y, &modelo, &rotulos());
    assert_eq!(contar(&svg, "<circle "), 5);
    assert_eq!(contar(&svg, "class=\"zero\""), 1);
}

#[test]
fn test_residuals_of_a_perfect_line_sit_on_the_zero_line() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let y = [3.0, 5.0, 7.0, 9.0];
    let modelo = simple_linear_regression(&x, &y, 0.05)
        .unwrap()
        .model
        .unwrap();
    let svg = residual_plot_svg(&x, &y, &modelo, &rotulos());
    let zero = svg.split("class=\"zero\"").next().unwrap();
    let linha = &zero[zero.rfind("<line ").unwrap()..];
    let y_zero = atributos(&format!("{linha}>"), "line", "y1")[0];
    for cy in atributos(&svg, "circle", "cy") {
        assert!(
            (cy - y_zero).abs() < 0.5,
            "resíduo desenhado fora do zero: {cy} × {y_zero}"
        );
    }
}

#[test]
fn test_nice_ticks() {
    assert_eq!(nice_ticks(0.0, 10.0), vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    assert_eq!(nice_ticks(-1.0, 1.0), vec![-1.0, -0.5, 0.0, 0.5, 1.0]);
    // faixa 0,66 → um quinto = 0,132 → passo redondo mais próximo = 0,1
    let t = nice_ticks(0.31, 0.97);
    assert_eq!(t.len(), 6, "{t:?}");
    assert!(
        (t[0] - 0.4).abs() < 1e-12 && (t[5] - 0.9).abs() < 1e-12,
        "{t:?}"
    );
    // faixa 6·10²⁰⁰ → um quinto = 1,2·10²⁰⁰ → passo 10²⁰⁰ → 2, 3, …, 8 (× 10²⁰⁰)
    let t = nice_ticks(2e200, 8e200);
    assert_eq!(t.len(), 7, "{t:?}");
}
