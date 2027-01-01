//! Gráficos da regressão em **SVG**, feitos só com a biblioteca padrão.
//!
//! SVG ("gráficos vetoriais escaláveis") é um desenho escrito como texto: uma
//! lista de formas (`<circle>` para um círculo, `<line>` para uma linha,
//! `<text>` para um texto) com as suas coordenadas. O navegador abre um SVG
//! direto, e ele pode ser salvo num arquivo `.svg`. A técnica de montar o SVG
//! como texto, sem pacotes externos, é a mesma usada pela turma no PR #115
//! (gráficos do benchmark de busca em texto).
//!
//! Este arquivo desenha dois gráficos:
//!
//! - [`scatter_plot_svg`]: o **diagrama de dispersão** (um ponto por par
//!   (x, y)) com a **reta ajustada**;
//! - [`residual_plot_svg`]: o **gráfico de resíduos** (o erro de cada ponto
//!   contra o valor ajustado), só para olhar; esta versão não faz testes
//!   formais com os resíduos.
//!
//! Cada forma tem uma `class` (`ponto`, `reta`, `zero`, `grade`, `eixo`,
//! `rotulo`, `titulo`, `nota`), para uma página da web poder mudar as cores
//! com CSS (por exemplo, no modo escuro). Sem CSS, valem as cores padrão
//! escritas no próprio SVG.

use super::FittedModel;

/// Máximo de pontos desenhados. Acima disso, o gráfico mostra uma amostra
/// sistemática (um ponto a cada tantos), para o navegador não travar; os
/// eixos continuam calculados com **todos** os pontos, e o gráfico avisa.
pub const MAX_POINTS: usize = 5_000;

/// Os textos do gráfico.
pub struct PlotLabels<'a> {
    /// O título, no alto.
    pub title: &'a str,
    /// O nome do eixo horizontal (a variável explicativa).
    pub x_label: &'a str,
    /// O nome do eixo vertical (a variável resposta).
    pub y_label: &'a str,
}

// Tamanho do desenho e margens, em pixels.
const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 420.0;
const LEFT: f64 = 76.0;
const RIGHT: f64 = 24.0;
const TOP: f64 = 52.0;
const BOTTOM: f64 = 64.0;

/// Desenha o **diagrama de dispersão** de y contra x e, se houver modelo, a
/// reta ajustada `ŷ = β̂₀ + β̂₁·x`.
///
/// # Como os números viram posições na tela
///
/// Cada eixo vai do menor ao maior valor (com uma folga de 5% de cada lado).
/// Um valor v vira a posição
///
/// ```text
/// posição = início do eixo + (v − mínimo) ÷ (máximo − mínimo) × comprimento do eixo
/// ```
///
/// No eixo vertical, a conta é "de baixo para cima", porque no SVG o y cresce
/// para baixo. Para não estourar com valores enormes (10³⁰⁰), os valores são
/// antes divididos por uma potência de 10 (a mesma ideia da `correlation`).
///
/// # Complexidade
///
/// Tempo O(n) e texto de tamanho O(min(n, [`MAX_POINTS`])).
pub fn scatter_plot_svg(
    x: &[f64],
    y: &[f64],
    model: Option<&FittedModel>,
    labels: &PlotLabels,
) -> String {
    let n = x.len().min(y.len());
    let (x_min, x_max) = min_max(&x[..n]);
    let (mut y_min, mut y_max) = min_max(&y[..n]);
    // A reta precisa caber no desenho: inclui as pontas dela na faixa de y.
    if let Some(model) = model {
        for end in [model.predict(x_min), model.predict(x_max)] {
            if end.is_finite() {
                y_min = y_min.min(end);
                y_max = y_max.max(end);
            }
        }
    }
    let frame = Frame::new(x_min, x_max, y_min, y_max);
    let mut svg = String::new();
    frame.open(&mut svg, labels.title, labels.x_label, labels.y_label);
    draw_points(&mut svg, &frame, n, |i| (x[i], y[i]));
    if let Some(model) = model {
        let (x1, y1) = frame.position(x_min, model.predict(x_min));
        let (x2, y2) = frame.position(x_max, model.predict(x_max));
        svg.push_str(&format!(
            "<line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" class=\"reta\" \
             stroke=\"#ff3b30\" stroke-width=\"2.5\" stroke-linecap=\"round\"/>\n"
        ));
    }
    close(&mut svg, n);
    svg
}

/// Desenha o **gráfico de resíduos**: para cada ponto, o resíduo
/// `eᵢ = yᵢ − ŷᵢ` (vertical) contra o valor ajustado `ŷᵢ` (horizontal), com
/// uma linha no zero.
///
/// # Para que serve
///
/// Se a reta descreve bem os dados, os resíduos ficam espalhados ao acaso em
/// volta do zero, sem desenho nenhum. Uma curva, um funil (resíduos que
/// abrem) ou pontos muito afastados são sinais de que a reta não é o modelo
/// certo: é o que a **análise de resíduos** investiga, um passo que esta
/// versão deixa para o futuro. O gráfico serve para o olho, não é um teste.
///
/// No ajuste perfeito, os resíduos são só arredondamento (perto de 10⁻¹⁶);
/// por isso a faixa vertical nunca é menor que um milionésimo da faixa de y:
/// esses resíduos aparecem sobre o zero, como deveriam.
///
/// # Complexidade
///
/// Tempo O(n) e texto de tamanho O(min(n, [`MAX_POINTS`])).
pub fn residual_plot_svg(x: &[f64], y: &[f64], model: &FittedModel, labels: &PlotLabels) -> String {
    let n = x.len().min(y.len());
    let fitted = |i: usize| model.predict(x[i]);
    let residual = |i: usize| y[i] - model.predict(x[i]);
    let mut f_min = f64::INFINITY;
    let mut f_max = f64::NEG_INFINITY;
    let mut largest_residual: f64 = 0.0;
    for i in 0..n {
        f_min = f_min.min(fitted(i));
        f_max = f_max.max(fitted(i));
        largest_residual = largest_residual.max(residual(i).abs());
    }
    // Faixa vertical simétrica em volta do zero, nunca menor que um
    // milionésimo da faixa de y (veja a documentação).
    let (y_min, y_max) = min_max(&y[..n]);
    let floor = 1e-6 * (y_max / 2.0 - y_min / 2.0);
    let half = largest_residual.max(floor);
    let frame = Frame::new(f_min, f_max, -half, half);
    let x_label = format!("valor ajustado de {} (ŷ)", labels.y_label);
    let mut svg = String::new();
    frame.open(
        &mut svg,
        labels.title,
        &x_label,
        "resíduo (observado − ajustado)",
    );
    let (x1, y0) = frame.position(f_min, 0.0);
    let (x2, _) = frame.position(f_max, 0.0);
    svg.push_str(&format!(
        "<line x1=\"{:.2}\" y1=\"{y0:.2}\" x2=\"{:.2}\" y2=\"{y0:.2}\" class=\"zero\" \
         stroke=\"#ff3b30\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\"/>\n",
        x1.min(LEFT),
        x2.max(WIDTH - RIGHT)
    ));
    draw_points(&mut svg, &frame, n, |i| (fitted(i), residual(i)));
    close(&mut svg, n);
    svg
}

/// A janela do gráfico: as faixas dos dois eixos, já com folga, guardadas
/// divididas por uma potência de 10 (`x_scale`, `y_scale`).
struct Frame {
    x_scale: f64,
    x_low: f64,
    x_high: f64,
    y_scale: f64,
    y_low: f64,
    y_high: f64,
}

impl Frame {
    fn new(x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Frame {
        let (x_scale, x_low, x_high) = padded_range(x_min, x_max);
        let (y_scale, y_low, y_high) = padded_range(y_min, y_max);
        Frame {
            x_scale,
            x_low,
            x_high,
            y_scale,
            y_low,
            y_high,
        }
    }

    /// A posição (em pixels) do ponto (x, y).
    fn position(&self, x: f64, y: f64) -> (f64, f64) {
        let fx = (x / self.x_scale - self.x_low) / (self.x_high - self.x_low);
        let fy = (y / self.y_scale - self.y_low) / (self.y_high - self.y_low);
        (
            LEFT + fx * (WIDTH - LEFT - RIGHT),
            HEIGHT - BOTTOM - fy * (HEIGHT - TOP - BOTTOM),
        )
    }

    /// Abre o SVG: fundo, título, grade, marcas e nomes dos eixos.
    fn open(&self, svg: &mut String, title: &str, x_label: &str, y_label: &str) {
        svg.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{HEIGHT}\" \
             viewBox=\"0 0 {WIDTH} {HEIGHT}\" role=\"img\" aria-label=\"{}\" \
             font-family=\"-apple-system, BlinkMacSystemFont, 'Helvetica Neue', Arial, sans-serif\">\n",
            escape(title)
        ));
        svg.push_str(&format!(
            "<rect x=\"0\" y=\"0\" width=\"{WIDTH}\" height=\"{HEIGHT}\" class=\"fundo\" fill=\"#ffffff\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{LEFT}\" y=\"30\" class=\"titulo\" font-size=\"16\" font-weight=\"600\" \
             fill=\"#1d1d1f\">{}</text>\n",
            escape(title)
        ));
        let (left, right, top, bottom) = (LEFT, WIDTH - RIGHT, TOP, HEIGHT - BOTTOM);
        // Grade e marcas do eixo x.
        for tick in nice_ticks(self.x_low, self.x_high) {
            let (px, _) = self.position(tick * self.x_scale, self.y_low * self.y_scale);
            svg.push_str(&format!(
                "<line x1=\"{px:.2}\" y1=\"{top}\" x2=\"{px:.2}\" y2=\"{bottom}\" class=\"grade\" \
                 stroke=\"#e5e5ea\" stroke-width=\"1\"/>\n"
            ));
            svg.push_str(&format!(
                "<text x=\"{px:.2}\" y=\"{:.2}\" class=\"rotulo\" font-size=\"12\" fill=\"#6e6e73\" \
                 text-anchor=\"middle\">{}</text>\n",
                bottom + 18.0,
                tick_label(tick, self.x_low, self.x_high, self.x_scale)
            ));
        }
        // Grade e marcas do eixo y.
        for tick in nice_ticks(self.y_low, self.y_high) {
            let (_, py) = self.position(self.x_low * self.x_scale, tick * self.y_scale);
            svg.push_str(&format!(
                "<line x1=\"{left}\" y1=\"{py:.2}\" x2=\"{right}\" y2=\"{py:.2}\" class=\"grade\" \
                 stroke=\"#e5e5ea\" stroke-width=\"1\"/>\n"
            ));
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" class=\"rotulo\" font-size=\"12\" fill=\"#6e6e73\" \
                 text-anchor=\"end\">{}</text>\n",
                left - 8.0,
                py + 4.0,
                tick_label(tick, self.y_low, self.y_high, self.y_scale)
            ));
        }
        // Os dois eixos.
        svg.push_str(&format!(
            "<line x1=\"{left}\" y1=\"{bottom}\" x2=\"{right}\" y2=\"{bottom}\" class=\"eixo\" \
             stroke=\"#86868b\" stroke-width=\"1.2\"/>\n\
             <line x1=\"{left}\" y1=\"{top}\" x2=\"{left}\" y2=\"{bottom}\" class=\"eixo\" \
             stroke=\"#86868b\" stroke-width=\"1.2\"/>\n"
        ));
        // Os nomes dos eixos (o do y, girado).
        svg.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" class=\"rotulo\" font-size=\"13\" fill=\"#1d1d1f\" \
             text-anchor=\"middle\">{}</text>\n",
            (left + right) / 2.0,
            HEIGHT - 16.0,
            escape(x_label)
        ));
        let middle = (top + bottom) / 2.0;
        svg.push_str(&format!(
            "<text x=\"18\" y=\"{middle:.2}\" class=\"rotulo\" font-size=\"13\" fill=\"#1d1d1f\" \
             text-anchor=\"middle\" transform=\"rotate(-90 18 {middle:.2})\">{}</text>\n",
            escape(y_label)
        ));
    }
}

/// Desenha os pontos; se forem mais que [`MAX_POINTS`], desenha uma amostra
/// sistemática (um a cada `n ÷ MAX_POINTS`).
fn draw_points(svg: &mut String, frame: &Frame, n: usize, point: impl Fn(usize) -> (f64, f64)) {
    let shown = n.min(MAX_POINTS);
    for k in 0..shown {
        let i = if n > MAX_POINTS {
            k * n / MAX_POINTS
        } else {
            k
        };
        let (vx, vy) = point(i);
        let (px, py) = frame.position(vx, vy);
        svg.push_str(&format!(
            "<circle cx=\"{px:.2}\" cy=\"{py:.2}\" r=\"4\" class=\"ponto\" fill=\"#0071e3\" \
             fill-opacity=\"0.7\" stroke=\"#ffffff\" stroke-width=\"0.8\"/>\n"
        ));
    }
}

/// Fecha o SVG, com o aviso de amostragem quando for o caso.
fn close(svg: &mut String, n: usize) {
    if n > MAX_POINTS {
        svg.push_str(&format!(
            "<text x=\"{:.2}\" y=\"30\" class=\"nota\" font-size=\"12\" fill=\"#6e6e73\" \
             text-anchor=\"end\">mostrando {} de {} pontos (amostra sistemática)</text>\n",
            WIDTH - RIGHT,
            group_thousands(MAX_POINTS),
            group_thousands(n)
        ));
    }
    svg.push_str("</svg>\n");
}

/// O menor e o maior valor finito da lista.
fn min_max(data: &[f64]) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for &value in data {
        if value.is_finite() {
            low = low.min(value);
            high = high.max(value);
        }
    }
    if low > high { (0.0, 0.0) } else { (low, high) }
}

/// A faixa de um eixo, com 5% de folga de cada lado, dividida por uma
/// potência de 10 (a "escala"). Responde (escala, início, fim).
pub(in crate::statistics) fn padded_range(low: f64, high: f64) -> (f64, f64, f64) {
    let largest = low.abs().max(high.abs());
    let scale = if largest > 0.0 {
        10f64.powi(largest.log10().floor() as i32)
    } else {
        1.0
    };
    let (mut a, mut b) = (low / scale, high / scale);
    if b - a <= 0.0 {
        // Todos os valores iguais: uma faixa de 1 em volta deles.
        a -= 0.5;
        b += 0.5;
    }
    let pad = 0.05 * (b - a);
    (scale, a - pad, b + pad)
}

/// Marcas "redondas" para um eixo de `low` a `high`: múltiplos de um passo
/// 1, 2 ou 5 × 10ᵏ, o mais próximo de um quinto da faixa.
///
/// Exemplo: de 0 a 10, um quinto é 2, e as marcas são 0, 2, 4, 6, 8 e 10.
pub(in crate::statistics) fn nice_ticks(low: f64, high: f64) -> Vec<f64> {
    // Faixa vazia (ou com NaN): uma marca só.
    if high <= low || high.is_nan() || low.is_nan() {
        return vec![low];
    }
    let step = nice_step(low, high);
    // A tolerância de 10⁻⁹ evita perder uma marca que cai exatamente na
    // ponta da faixa só porque 10ᵏ não é exato no f64 (ex.: 10²⁰⁰).
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    let mut ticks = Vec::new();
    for k in first..=last {
        // k × passo, e não "somar o passo várias vezes", para não acumular
        // erro de arredondamento.
        ticks.push(k as f64 * step);
    }
    ticks
}

/// O passo das marcas (veja [`nice_ticks`]).
pub(in crate::statistics) fn nice_step(low: f64, high: f64) -> f64 {
    let raw = (high - low) / 5.0;
    let magnitude = 10f64.powi(raw.log10().floor() as i32);
    let ratio = raw / magnitude;
    let nice = if ratio < 1.5 {
        1.0
    } else if ratio < 3.0 {
        2.0
    } else if ratio < 7.0 {
        5.0
    } else {
        10.0
    };
    nice * magnitude
}

/// O texto de uma marca. `tick` está dividido pela escala do eixo; com
/// escalas muito grandes ou muito pequenas, usa a notação científica
/// (`2e200`), e no resto, vírgula decimal e ponto nos milhares (`12.500,5`).
pub(in crate::statistics) fn tick_label(tick: f64, low: f64, high: f64, scale: f64) -> String {
    let step = nice_step(low, high);
    let decimals = if step >= 1.0 {
        0
    } else {
        (-step.log10()).ceil() as usize
    };
    if !(1e-4..1e5).contains(&scale) {
        let exponent = scale.log10().round() as i32;
        format!("{}e{exponent}", format_decimal(tick, decimals))
    } else {
        let real_step = step * scale;
        let real_decimals = if real_step >= 1.0 {
            0
        } else {
            (-real_step.log10()).ceil() as usize
        };
        format_decimal(tick * scale, real_decimals)
    }
}

/// Um número com vírgula decimal, ponto nos milhares e o sinal de menos
/// tipográfico (−).
pub(in crate::statistics) fn format_decimal(value: f64, decimals: usize) -> String {
    let text = format!("{:.*}", decimals, value.abs());
    let (integer, fraction) = match text.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (text.as_str(), None),
    };
    let grouped = group_digits(integer);
    let is_zero = text.chars().all(|c| c == '0' || c == '.');
    let sign = if value < 0.0 && !is_zero { "−" } else { "" };
    match fraction {
        Some(f) => format!("{sign}{grouped},{f}"),
        None => format!("{sign}{grouped}"),
    }
}

/// Um número inteiro com ponto nos milhares (100000 → "100.000").
pub(in crate::statistics) fn group_thousands(n: usize) -> String {
    group_digits(&n.to_string())
}

/// Põe um ponto a cada três dígitos, da direita para a esquerda.
fn group_digits(digits: &str) -> String {
    let mut out = String::new();
    let count = digits.len();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (count - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Troca os caracteres especiais do SVG (`&`, `<`, `>`, `"`, `'`) pelos seus
/// códigos, para um nome de coluna como "a < b" não estragar o desenho.
pub(in crate::statistics) fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[path = "plot_tests.rs"]
mod tests;
