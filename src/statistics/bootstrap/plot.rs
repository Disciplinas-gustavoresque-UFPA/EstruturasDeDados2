//! O histograma das réplicas em **SVG**, feito só com a biblioteca padrão.
//!
//! SVG é um desenho escrito como texto: uma lista de formas (`<rect>` para
//! um retângulo, `<line>` para uma linha, `<text>` para um texto) com as suas
//! coordenadas. O navegador e o GitHub mostram um arquivo `.svg` direto.
//!
//! O desenho segue o dos gráficos da regressão (`src/statistics/regression/plot.rs`):
//! mesmo tamanho, fonte, cores e classes, e reaproveita de lá as marcas
//! "redondas" dos eixos, os rótulos com vírgula decimal e a proteção dos
//! textos. As barras são as mesmas faixas do relatório em texto (`report.rs`).

use super::BootstrapResult;
use super::histogram::{Bin, histogram};
use super::report::{number, percent};
use crate::statistics::regression::{
    escape, group_thousands, nice_ticks, padded_range, tick_label,
};

// Tamanho do desenho e margens, em pixels. A margem de cima é maior que a
// dos gráficos da regressão, para caber a legenda debaixo do título.
pub(super) const WIDTH: f64 = 640.0;
pub(super) const HEIGHT: f64 = 420.0;
pub(super) const LEFT: f64 = 76.0;
pub(super) const RIGHT: f64 = 24.0;
pub(super) const TOP: f64 = 84.0;
pub(super) const BOTTOM: f64 = 64.0;

/// Largura (em pixels) da barra única quando todas as réplicas são iguais
/// (a faixa vai de v a v e não teria largura nenhuma).
const SINGLE_BAR: f64 = 14.0;

/// Desenha o **histograma das réplicas** do bootstrap, com o **intervalo de
/// confiança** (faixa laranja, com as bordas tracejadas) e a **estimativa**
/// (linha escura). A legenda, debaixo do título, traz os números.
///
/// - `title`: o título, no alto (ex.: `"Bootstrap da média: 7 ratos tratados"`).
/// - `x_label`: o nome do eixo horizontal (ex.: `"média das reamostras (dias)"`).
///
/// O eixo vertical conta as réplicas de cada faixa e começa em 0, com as
/// barras apoiadas nele.
///
/// Cada forma tem uma `class` (`barra`, `intervalo`, `estimativa`, `grade`,
/// `eixo`, `rotulo`, `titulo`, `nota`), para uma página da web poder mudar
/// as cores com CSS, como nos gráficos da regressão.
///
/// # Exemplo
///
/// ```text
/// let r = bootstrap(&ratos, mean, &BootstrapConfig::default())?;
/// let svg = histogram_svg(&r, "Bootstrap da média: 7 ratos tratados", "média das reamostras (dias)");
/// std::fs::write("bootstrap.svg", svg)?; // abre no navegador
/// ```
///
/// # Complexidade
///
/// Tempo O(B) para contar as réplicas nas faixas; o texto do SVG tem tamanho
/// O(k), com k faixas (no máximo 16).
pub fn histogram_svg(result: &BootstrapResult, title: &str, x_label: &str) -> String {
    let bins = if result.replicates.is_empty() {
        Vec::new()
    } else {
        histogram(&result.replicates)
    };
    let frame = Frame::new(result, &bins);
    let mut svg = String::new();

    frame.open(&mut svg, title, x_label);
    // O que vem depois no texto é pintado por cima: a faixa do intervalo
    // fica atrás das barras; as bordas e a estimativa, na frente.
    draw_interval(&mut svg, &frame, result);
    draw_bars(&mut svg, &frame, &bins);
    draw_interval_edges(&mut svg, &frame, result);
    draw_estimate(&mut svg, &frame, result.estimate);
    draw_legend(&mut svg, result);
    svg.push_str("</svg>\n");
    svg
}

/// A janela do gráfico: a faixa do eixo x (com folga, dividida por uma
/// potência de 10, como na regressão) e a altura do eixo y (em réplicas).
struct Frame {
    x_scale: f64,
    x_low: f64,
    x_high: f64,
    y_top: f64,
}

impl Frame {
    fn new(result: &BootstrapResult, bins: &[Bin]) -> Frame {
        // O eixo x cobre as faixas, o intervalo e a estimativa.
        let mut low = result.estimate.min(result.interval.lower);
        let mut high = result.estimate.max(result.interval.upper);
        if let (Some(first), Some(last)) = (bins.first(), bins.last()) {
            low = low.min(first.start);
            high = high.max(last.end);
        }
        let (x_scale, x_low, x_high) = padded_range(low, high);
        // O eixo y vai de 0 até a faixa mais cheia, com 10% de folga.
        let largest = bins.iter().map(|bin| bin.count).max().unwrap_or(0);
        let y_top = (largest.max(1) as f64) * 1.1;
        Frame {
            x_scale,
            x_low,
            x_high,
            y_top,
        }
    }

    /// A posição horizontal (em pixels) do valor v.
    fn x(&self, v: f64) -> f64 {
        let fraction = (v / self.x_scale - self.x_low) / (self.x_high - self.x_low);
        LEFT + fraction * (WIDTH - LEFT - RIGHT)
    }

    /// A posição vertical (em pixels) de uma contagem. No SVG o y cresce para
    /// baixo, então a conta é "de baixo para cima".
    fn y(&self, count: f64) -> f64 {
        HEIGHT - BOTTOM - count / self.y_top * (HEIGHT - TOP - BOTTOM)
    }

    /// Abre o SVG: fundo, título, grade, marcas e nomes dos eixos.
    fn open(&self, svg: &mut String, title: &str, x_label: &str) {
        let (left, right, top, bottom) = (LEFT, WIDTH - RIGHT, TOP, HEIGHT - BOTTOM);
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
            "<text x=\"{left}\" y=\"28\" class=\"titulo\" font-size=\"16\" font-weight=\"600\" \
             fill=\"#1d1d1f\">{}</text>\n",
            escape(title)
        ));
        // Grade e marcas do eixo x.
        for tick in nice_ticks(self.x_low, self.x_high) {
            let px = self.x(tick * self.x_scale);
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
        // Grade e marcas do eixo y: só números inteiros (não existe meia
        // réplica).
        for tick in nice_ticks(0.0, self.y_top) {
            if tick.fract() != 0.0 || tick < 0.0 {
                continue;
            }
            let py = self.y(tick);
            svg.push_str(&format!(
                "<line x1=\"{left}\" y1=\"{py:.2}\" x2=\"{right}\" y2=\"{py:.2}\" class=\"grade\" \
                 stroke=\"#e5e5ea\" stroke-width=\"1\"/>\n"
            ));
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" class=\"rotulo\" font-size=\"12\" fill=\"#6e6e73\" \
                 text-anchor=\"end\">{}</text>\n",
                left - 8.0,
                py + 4.0,
                group_thousands(tick as usize)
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
             text-anchor=\"middle\" transform=\"rotate(-90 18 {middle:.2})\">réplicas</text>\n"
        ));
    }
}

/// A faixa do intervalo de confiança: um retângulo laranja claro, atrás das
/// barras.
fn draw_interval(svg: &mut String, frame: &Frame, result: &BootstrapResult) {
    let (x1, x2) = (
        frame.x(result.interval.lower),
        frame.x(result.interval.upper),
    );
    svg.push_str(&format!(
        "<rect x=\"{x1:.2}\" y=\"{TOP}\" width=\"{:.2}\" height=\"{:.2}\" class=\"intervalo\" \
         fill=\"#ff9f0a\" fill-opacity=\"0.14\"/>\n",
        x2 - x1,
        HEIGHT - BOTTOM - TOP
    ));
}

/// As duas bordas do intervalo, tracejadas, na frente das barras.
fn draw_interval_edges(svg: &mut String, frame: &Frame, result: &BootstrapResult) {
    let (top, bottom) = (TOP, HEIGHT - BOTTOM);
    for x in [
        frame.x(result.interval.lower),
        frame.x(result.interval.upper),
    ] {
        svg.push_str(&format!(
            "<line x1=\"{x:.2}\" y1=\"{top}\" x2=\"{x:.2}\" y2=\"{bottom}\" class=\"borda\" \
             stroke=\"#ff9f0a\" stroke-width=\"1.5\" stroke-dasharray=\"5 4\"/>\n"
        ));
    }
}

/// As barras: uma por faixa com pelo menos uma réplica, apoiadas no eixo.
fn draw_bars(svg: &mut String, frame: &Frame, bins: &[Bin]) {
    let base = frame.y(0.0);
    for bin in bins.iter().filter(|bin| bin.count > 0) {
        let (mut x1, mut x2) = (frame.x(bin.start), frame.x(bin.end));
        if bin.start == bin.end {
            // Réplicas todas iguais: uma barra estreita centrada no valor.
            x1 -= SINGLE_BAR / 2.0;
            x2 += SINGLE_BAR / 2.0;
        }
        let top = frame.y(bin.count as f64);
        svg.push_str(&format!(
            "<rect x=\"{x1:.2}\" y=\"{top:.2}\" width=\"{:.2}\" height=\"{:.2}\" class=\"barra\" \
             fill=\"#0071e3\" fill-opacity=\"0.85\" stroke=\"#ffffff\" stroke-width=\"1\"/>\n",
            x2 - x1,
            base - top
        ));
    }
}

/// A linha da estimativa θ̂, de cima a baixo da área do desenho.
fn draw_estimate(svg: &mut String, frame: &Frame, estimate: f64) {
    let x = frame.x(estimate);
    svg.push_str(&format!(
        "<line x1=\"{x:.2}\" y1=\"{TOP}\" x2=\"{x:.2}\" y2=\"{:.2}\" class=\"estimativa\" \
         stroke=\"#1d1d1f\" stroke-width=\"2\"/>\n",
        HEIGHT - BOTTOM
    ));
}

/// A legenda, debaixo do título: uma amostra de cada marca e os números, no
/// mesmo formato do relatório em texto.
fn draw_legend(svg: &mut String, result: &BootstrapResult) {
    let interval = format!(
        "intervalo de {}: [{}; {}]",
        percent(result.interval.confidence),
        number(result.interval.lower),
        number(result.interval.upper)
    );
    let estimate = format!(
        "estimativa {}, erro padrão {}, {} reamostras",
        number(result.estimate),
        number(result.standard_error),
        group_thousands(result.replicates.len())
    );
    svg.push_str(&format!(
        "<rect x=\"{LEFT}\" y=\"40\" width=\"14\" height=\"10\" class=\"legenda\" \
         fill=\"#ff9f0a\" fill-opacity=\"0.35\"/>\n\
         <text x=\"{:.2}\" y=\"49\" class=\"nota\" font-size=\"12\" fill=\"#6e6e73\">{}</text>\n",
        LEFT + 20.0,
        escape(&interval)
    ));
    svg.push_str(&format!(
        "<line x1=\"{LEFT}\" y1=\"63\" x2=\"{:.2}\" y2=\"63\" class=\"legenda\" \
         stroke=\"#1d1d1f\" stroke-width=\"2\"/>\n\
         <text x=\"{:.2}\" y=\"67\" class=\"nota\" font-size=\"12\" fill=\"#6e6e73\">{}</text>\n",
        LEFT + 14.0,
        LEFT + 20.0,
        escape(&estimate)
    ));
}
