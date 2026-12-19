//! As faixas do histograma das réplicas: em quantos pedaços dividir a reta e
//! quantas réplicas caem em cada pedaço. Usado pelo relatório em texto
//! (`report.rs`) e pelo gráfico em SVG (`plot.rs`), para os dois mostrarem
//! exatamente as mesmas barras.

use crate::statistics::regression::nice_step;

/// Uma faixa do histograma: os valores de `start` (incluído) até `end`
/// (excluído; na última faixa, incluído), e quantos valores caíram nela.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Bin {
    /// Onde a faixa começa.
    pub(super) start: f64,
    /// Onde a faixa termina (e a próxima começa).
    pub(super) end: f64,
    /// Quantos valores caíram na faixa.
    pub(super) count: usize,
}

/// Divide os valores em faixas de largura "redonda" e conta quantos caem em
/// cada uma.
///
/// # Como as faixas são escolhidas
///
/// 1. A largura w é 1, 2 ou 5 × 10ᵏ, a mais perto de um décimo da distância
///    entre o menor e o maior valor (a mesma regra das marcas dos eixos dos
///    gráficos da regressão). Assim os rótulos ficam redondos: 20 a 40, 40
///    a 60...
/// 2. A primeira faixa começa no múltiplo de w logo abaixo do menor valor
///    (⌊mínimo ÷ w⌋ × w), e as faixas seguem, uma ao lado da outra, até
///    cobrir o maior valor. Dá entre 7 e 16 faixas, porque w cabe
///    entre 6 e 15 vezes na distância entre o menor e o maior valor.
/// 3. Cada valor v vai para a faixa ⌊v ÷ w⌋ − ⌊mínimo ÷ w⌋ (contando a partir
///    de 0), conferida com as bordas da faixa.
///
/// Exemplo: valores de 23 a 175. Um décimo da distância é 15,2; a largura
/// redonda mais perto é 20; as faixas são 20 a 40, 40 a 60, ..., 160 a 180.
///
/// Se todos os valores forem iguais, não há largura para escolher: o
/// resultado é uma faixa só, de v a v.
///
/// Exige uma lista não vazia, só com números finitos (as réplicas de um
/// bootstrap que deu certo sempre são assim).
///
/// # Complexidade
///
/// Tempo O(n): duas passadas para achar o menor e o maior valor e uma para
/// contar. Espaço O(k), com k ≤ 16 faixas.
pub(super) fn histogram(values: &[f64]) -> Vec<Bin> {
    // Passo 0: o menor e o maior valor.
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    // Passo 1: a largura. A distância é calculada como high/2 − low/2 (a
    // metade da distância), que nunca estoura o f64, mesmo com valores perto
    // de ±1,8 × 10³⁰⁸. O `nice_step` divide por 5 a distância que recebe; com
    // a metade, o resultado é a largura redonda mais perto de um décimo.
    let width = nice_step(0.0, high / 2.0 - low / 2.0);
    // Valores todos iguais (ou tão próximos que a distância some no f64):
    // uma faixa só, com tudo dentro.
    if high == low || !(width > 0.0 && width.is_finite()) {
        return vec![Bin {
            start: low,
            end: high,
            count: values.len(),
        }];
    }

    // Passo 2: as faixas, numeradas a partir de `first` = ⌊mínimo ÷ w⌋.
    let first = (low / width).floor();
    let last = (high / width).floor();
    let total = (last - first) as usize + 1;
    let mut bins: Vec<Bin> = (0..total)
        .map(|i| {
            let k = first + i as f64;
            Bin {
                start: edge(k * width),
                end: edge((k + 1.0) * width),
                count: 0,
            }
        })
        .collect();

    // O arredondamento do f64 pode pôr a primeira borda um fio acima do
    // menor valor (ex.: 13 × 0,001 = 0,013000000000000001 > 0,013), ou a
    // última um fio abaixo do maior. As duas pontas são esticadas até eles.
    bins[0].start = bins[0].start.min(low);
    bins[total - 1].end = bins[total - 1].end.max(high);

    // Passo 3: conta. A conta ⌊v ÷ w⌋ − first dá a faixa certa ou a vizinha
    // (de novo, arredondamento); os dois `while` conferem com as bordas de
    // verdade e corrigem. A conversão `as usize` transforma um eventual
    // número negativo em 0, e o `min` segura o valor na última faixa.
    for &value in values {
        let mut index = (((value / width).floor() - first) as usize).min(total - 1);
        while index > 0 && value < bins[index].start {
            index -= 1;
        }
        while index + 1 < total && value >= bins[index + 1].start {
            index += 1;
        }
        bins[index].count += 1;
    }
    bins
}

/// Uma borda de faixa, sem passar do maior número que o f64 guarda: perto de
/// ±1,8 × 10³⁰⁸, a borda da última faixa poderia virar "infinito".
fn edge(value: f64) -> f64 {
    value.clamp(f64::MIN, f64::MAX)
}
