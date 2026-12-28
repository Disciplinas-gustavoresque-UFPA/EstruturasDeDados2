//! O relatório em texto do bootstrap: o que aparece com `println!("{r}")`.
//!
//! ```text
//! Bootstrap com 2.000 reamostras
//! Estimativa ............. 86,8571
//! Erro padrão ............ 23,5137
//! Viés ................... −0,1440
//! Intervalo de 95% ....... [43,4214; 135,5714]
//!
//! Réplicas por faixa
//!    20 a  40 │█▊                                    31
//!    40 a  60 │█████████████▍                       236
//!    60 a  80 │██████████████████████████████       527
//!    80 a 100 │████████████████████████████████████ 633
//!   100 a 120 │███████████████████████▎             409
//!   120 a 140 │███████▌                             131
//!   140 a 160 │█▋                                    29
//!   160 a 180 │▎                                      4
//! ```
//!
//! As linhas de cima seguem o estilo do resumo do módulo (`summary`): o nome,
//! pontinhos e o valor. Os números usam vírgula decimal, ponto nos milhares e
//! o sinal de menos tipográfico (−), como os gráficos da regressão.

use std::fmt;

use super::BootstrapResult;
use super::histogram::{Bin, histogram};
use crate::statistics::regression::{format_decimal, group_thousands};

/// Quantos blocos (█) tem a barra da faixa mais cheia.
const BAR_WIDTH: usize = 36;
/// A coluna em que os pontinhos terminam (contando o nome).
const LABEL_COLUMN: usize = 23;
/// Os pedaços de bloco, de 1/8 a 7/8, para a ponta da barra.
const EIGHTHS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];

// Como ler: `impl fmt::Display for BootstrapResult` cumpre o contrato
// `Display`, que é o que permite escrever `println!("{r}")` ou
// `r.to_string()`. Cada `writeln!` escreve uma linha; o `?` interrompe tudo
// se a escrita falhar.
impl fmt::Display for BootstrapResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Parte 1: os números.
        writeln!(
            f,
            "Bootstrap com {} reamostras",
            group_thousands(self.replicates.len())
        )?;
        writeln!(f, "{}", line("Estimativa", &number(self.estimate)))?;
        writeln!(f, "{}", line("Erro padrão", &number(self.standard_error)))?;
        writeln!(f, "{}", line("Viés", &number(self.bias)))?;
        let interval = format!(
            "[{}; {}]",
            number(self.interval.lower),
            number(self.interval.upper)
        );
        let name = format!("Intervalo de {}", percent(self.interval.confidence));
        writeln!(f, "{}", line(&name, &interval))?;
        writeln!(f)?;

        // Parte 2: o histograma das réplicas, uma linha por faixa.
        if self.replicates.is_empty() {
            // Só acontece com um resultado montado à mão.
            return write!(f, "Réplicas por faixa: nenhuma réplica");
        }
        write!(f, "Réplicas por faixa")?;
        let bins = histogram(&self.replicates);
        let largest = bins.iter().map(|bin| bin.count).max().unwrap_or(0);
        let count_width = largest.to_string().len();
        let labels = bin_labels(&bins);
        // As larguras das colunas: o maior rótulo de cada lado (contando
        // letras, e não bytes, por causa do "−").
        let start_width = labels.iter().map(|(s, _)| s.chars().count()).max();
        let end_width = labels.iter().map(|(_, e)| e.chars().count()).max();
        let (start_width, end_width) = (start_width.unwrap_or(0), end_width.unwrap_or(0));
        for (bin, (start, end)) in bins.iter().zip(&labels) {
            let bar = bar(bin.count, largest);
            // `{:>w$}` alinha à direita numa coluna de largura w; `{:<w$}`,
            // à esquerda.
            if end.is_empty() {
                write!(
                    f,
                    "\n  {start} │{bar:<BAR_WIDTH$} {:>count_width$}",
                    bin.count
                )?;
            } else {
                write!(
                    f,
                    "\n  {start:>start_width$} a {end:>end_width$} │{bar:<BAR_WIDTH$} {:>count_width$}",
                    bin.count
                )?;
            }
        }
        Ok(())
    }
}

/// Escreve um número com 4 casas decimais, vírgula decimal, ponto nos
/// milhares e o sinal −. Exemplos: `-0.144` → `−0,1440`; `12500.5` →
/// `12.500,5000`.
///
/// De 10⁹ para cima e abaixo de 10⁻⁴ (fora o zero), usa notação científica,
/// para não escrever centenas de dígitos: `1e308` → `1,0000e308`;
/// `-2.5e-5` → `−2,5000e−5`.
pub(super) fn number(value: f64) -> String {
    let size = value.abs();
    if value != 0.0 && (size >= 1e9 || size < 1e-4) {
        scientific(value, 4)
    } else {
        format_decimal(value, 4)
    }
}

/// Escreve a confiança como porcentagem, sem zeros inúteis: `0.95` → `95%`;
/// `0.999` → `99,9%`.
pub(super) fn percent(confidence: f64) -> String {
    // Arredonda a 4 casas (0.95 × 100 pode dar 95,00000000000001) e tira os
    // zeros do fim e a vírgula que sobrar.
    let rounded = (confidence * 100.0 * 10_000.0).round() / 10_000.0;
    let text = format_decimal(rounded, 4);
    format!("{}%", text.trim_end_matches('0').trim_end_matches(','))
}

/// Notação científica com `decimals` casas: `1.0000e308` vira `1,0000e308`, e
/// os sinais de menos viram −.
fn scientific(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$e}")
        .replace('.', ",")
        .replace('-', "−")
}

/// Uma linha do tipo `Estimativa ............. 86,8571`: o nome, pontinhos até
/// a coluna 23, e o valor.
fn line(label: &str, value: &str) -> String {
    // Conta letras, e não bytes: "Viés" tem 4 letras (o "é" ocupa 2 bytes).
    let dots = ".".repeat(LABEL_COLUMN.saturating_sub(label.chars().count()));
    format!("{label} {dots} {value}")
}

/// A barra de uma faixa: proporcional à contagem, com a faixa mais cheia
/// ocupando [`BAR_WIDTH`] blocos. A ponta usa pedaços de bloco (de 1/8 a
/// 7/8), e uma faixa com pelo menos uma réplica nunca fica sem barra.
fn bar(count: usize, largest: usize) -> String {
    if largest == 0 {
        return String::new();
    }
    // A barra medida em oitavos de bloco, arredondada para o mais perto
    // (somar metade do divisor antes de dividir arredonda a divisão inteira).
    let total = (BAR_WIDTH * 8) as u128;
    let (count, largest) = (count as u128, largest as u128);
    let mut eighths = ((count * total + largest / 2) / largest) as usize;
    if count > 0 && eighths == 0 {
        eighths = 1;
    }
    format!("{}{}", "█".repeat(eighths / 8), EIGHTHS[eighths % 8])
}

/// Os rótulos "início" e "fim" de cada faixa.
///
/// - Uma faixa só, de v a v (réplicas todas iguais): só o valor, no formato
///   de [`number`], e o fim vazio.
/// - Faixas de largura w ≥ 1: sem casas decimais (`20 a 40`). Com w < 1, as
///   casas que w precisa (w = 0,5 → 1 casa: `2,5 a 3,0`).
/// - Valores de 10⁹ para cima ou abaixo de 10⁻⁴: notação científica, com as
///   casas que separam uma faixa da outra.
fn bin_labels(bins: &[Bin]) -> Vec<(String, String)> {
    let first = &bins[0];
    let last = &bins[bins.len() - 1];
    if bins.len() == 1 && first.start == first.end {
        return vec![(number(first.start), String::new())];
    }
    let width = first.end - first.start;
    let size = first.start.abs().max(last.end.abs());
    let use_scientific = size >= 1e9 || (size > 0.0 && size < 1e-4);
    let decimals = if use_scientific {
        // Na notação científica, as casas que separam uma faixa da outra:
        // valores perto de 10³⁰⁰ com faixas de 10²⁹⁸ pedem 2 casas.
        (size.log10().floor() - width.log10().floor()).clamp(0.0, 15.0) as usize
    } else if width >= 1.0 {
        0
    } else {
        // As casas que a largura precisa (0,5 → 1; 0,02 → 2). A tolerância de
        // 10⁻⁹ evita pedir uma casa a mais quando a largura saiu um fio menor
        // que 0,1 (ou 0,01...) por arredondamento.
        (-width.log10() - 1e-9).ceil().max(0.0) as usize
    };
    let label = |value: f64| {
        if use_scientific {
            scientific(value, decimals)
        } else {
            format_decimal(value, decimals)
        }
    };
    bins.iter()
        .map(|bin| (label(bin.start), label(bin.end)))
        .collect()
}
