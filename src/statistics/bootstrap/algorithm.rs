//! A função `bootstrap`: a receita completa, das conferências ao resumo das
//! réplicas.

use super::random::{SplitMix64, uniform_index};
use super::{BootstrapConfig, BootstrapError, BootstrapResult, ConfidenceInterval};
use crate::statistics::quantile::quantile_pair;
use crate::statistics::{mean, std_dev};

/// Faz o **bootstrap** de uma estatística: estima o erro padrão, o viés e um
/// intervalo de confiança dela, sorteando reamostras da própria amostra.
///
/// - `data`: a amostra (pelo menos 2 valores, todos finitos). Não é alterada.
/// - `statistic`: a estatística, qualquer função que recebe uma lista e
///   devolve `Some(número)` ou `None` (por exemplo, [`mean`](mean()),
///   [`median`](crate::statistics::median()) ou uma função escrita por quem
///   usa).
/// - `config`: quantas reamostras (B), a confiança e a semente. Na dúvida,
///   use `&BootstrapConfig::default()`.
///
/// # A receita
///
/// ```text
/// 1. θ̂ = estatística(amostra)
/// 2. Repita B vezes (b = 1, ..., B):
///      sorteie n posições, com reposição (a mesma posição pode sair mais de
///      uma vez), e monte a reamostra com os valores dessas posições;
///      θ̂*_b = estatística(reamostra)
/// 3. Resuma as B réplicas:
///      θ̄*            = média das réplicas
///      erro padrão    = √( Σ (θ̂*_b − θ̄*)² ÷ (B − 1) )
///      viés           = θ̄* − θ̂
///      intervalo      = [quantil α/2 das réplicas ; quantil 1 − α/2],  α = 1 − confiança
/// ```
///
/// O resumo reaproveita as funções do próprio módulo: [`mean`](mean()), [`std_dev`](std_dev()) e
/// a regra do [`quantile`](crate::statistics::quantile()). Os dois limites do
/// intervalo saem de uma única cópia das réplicas.
///
/// # Qual intervalo
///
/// O intervalo é o **percentil**, o mais simples: os limites são os próprios
/// quantis das réplicas. Existem variantes mais elaboradas, como o **BCa**
/// (que corrige o viés e a assimetria das réplicas) e o **bootstrap-t**, que
/// costumam acertar melhor a confiança anunciada em amostras pequenas. Elas
/// não estão nesta versão (veja "Limitações" no guia
/// `docs/estatistica/bootstrap.md`).
///
/// # Exemplo
///
/// ```text
/// use crate::statistics::bootstrap::{BootstrapConfig, bootstrap};
/// use crate::statistics::mean;
///
/// let notas = [7.5, 8.0, 6.0, 9.5, 7.0, 8.5];
/// let r = bootstrap(&notas, mean, &BootstrapConfig::default())?;
/// // r.estimate = 7,75 (a média das notas)
/// // r.standard_error, r.bias e r.interval dizem quanto confiar nesse 7,75
/// ```
///
/// O mesmo exemplo está no teste `exemplo_da_documentacao`.
///
/// # Erros
///
/// Devolve um [`BootstrapError`], com mensagem em português, quando: a lista
/// tem menos de 2 valores; algum valor é `NaN` ou infinito; B < 2; a
/// confiança não está entre 0 e 1; a estatística não tem resultado nos dados
/// ou numa reamostra; falta memória para as réplicas; ou o resumo não cabe
/// num `f64`. Só o primeiro problema encontrado é relatado.
///
/// # Reprodutibilidade
///
/// Um único gerador, iniciado com a semente, faz todos os sorteios, sempre
/// na mesma ordem: as n posições da reamostra 1, depois as da reamostra 2, e
/// assim por diante. Mesma semente, mesmos dados e mesma estatística dão
/// exatamente as mesmas réplicas.
///
/// # Complexidade
///
/// Seja T(n) o custo da estatística numa lista de n valores.
///
/// - **Tempo:** O(B · (n + T(n))). Cada reamostra custa n sorteios de O(1) e
///   uma chamada da estatística. Para média, mediana e desvio padrão,
///   T(n) = O(n), e o total fica **O(B · n)**. O resumo final (média, desvio
///   padrão e dois quantis das réplicas) custa O(B).
/// - **Melhor e pior caso são iguais:** os valores dos dados não mudam o
///   trabalho. São sempre B · n sorteios e B + 1 chamadas da estatística (o
///   teste `conta_as_chamadas_da_estatistica` confere).
/// - **Espaço:** O(n + B): uma reamostra de n valores, reaproveitada em todas
///   as rodadas, e as B réplicas.
// Como ler a assinatura:
// - `<F: Fn(&[f64]) -> Option<f64>>` diz que `statistic` pode ser qualquer
//   função (ou "closure", uma função escrita na hora) que recebe uma lista de
//   números e devolve `Option<f64>`.
// - `Result<BootstrapResult, BootstrapError>` é a resposta: `Ok(resultado)`
//   ou `Err(erro)`.
pub fn bootstrap<F: Fn(&[f64]) -> Option<f64>>(
    data: &[f64],
    statistic: F,
    config: &BootstrapConfig,
) -> Result<BootstrapResult, BootstrapError> {
    // ----- Conferências, na ordem em que os problemas são relatados -----

    // 1. Tamanho da lista.
    let n = data.len();
    if n < 2 {
        return Err(BootstrapError::TooFewValues { n });
    }
    // 2. Valores finitos. `position` devolve a posição do primeiro valor que
    //    não é finito, ou `None` se todos forem.
    if let Some(index) = data.iter().position(|value| !value.is_finite()) {
        return Err(BootstrapError::NotFinite { index });
    }
    // 3. Número de reamostras.
    let resamples = config.resamples;
    if resamples < 2 {
        return Err(BootstrapError::TooFewResamples { resamples });
    }
    // 4. Confiança. Escrita assim (e não "c <= 0 || c >= 1") para que o NaN,
    //    que falha em qualquer comparação, também seja recusado.
    let confidence = config.confidence;
    if !(confidence > 0.0 && confidence < 1.0) {
        return Err(BootstrapError::InvalidConfidence { confidence });
    }
    // 5. A estatística nos dados originais: θ̂. O `?` quer dizer: se veio
    //    erro, a função para aqui e devolve esse erro.
    let estimate = finite(statistic(data)).ok_or(BootstrapError::StatisticUndefined)?;
    // 6. Memória para as B réplicas. `try_reserve_exact` pede a memória e
    //    devolve um erro, em vez de derrubar o programa, se ela for recusada.
    let mut replicates: Vec<f64> = Vec::new();
    if replicates.try_reserve_exact(resamples).is_err() {
        return Err(BootstrapError::TooManyResamples { resamples });
    }

    // ----- As reamostras -----

    let mut generator = SplitMix64::new(config.seed);
    // Uma única lista de n valores, reaproveitada em todas as rodadas.
    let mut resample = vec![0.0; n];
    for b in 1..=resamples {
        // Sorteia as n posições, em ordem, e copia os valores sorteados.
        // `|| generator.next_u64()` é a fonte de números do sorteio.
        for slot in resample.iter_mut() {
            *slot = data[uniform_index(n, &mut || generator.next_u64())];
        }
        // θ̂*_b. Se a estatística falhar, para tudo: descartar a reamostra
        // mudaria o resultado sem avisar.
        let replicate =
            finite(statistic(&resample)).ok_or(BootstrapError::StatisticFailedOnResample {
                resample: b,
                resamples,
            })?;
        replicates.push(replicate);
    }

    // ----- O resumo das réplicas -----

    // As réplicas são todas finitas e são pelo menos 2, então `mean`,
    // `std_dev` e `quantile_pair` só devolveriam `None` ou um não finito se as
    // contas estourassem o `f64`. Nesse caso, o erro é `OutOfRange`.
    let out_of_range = || BootstrapError::OutOfRange;
    let average = finite(mean(&replicates)).ok_or_else(out_of_range)?;
    let standard_error = finite(std_dev(&replicates)).ok_or_else(out_of_range)?;
    let bias = finite(Some(average - estimate)).ok_or_else(out_of_range)?;
    // Os dois limites saem de uma cópia só das réplicas (`quantile_pair`),
    // sem mudar a ordem delas.
    let alpha = 1.0 - confidence;
    let (lower, upper) = quantile_pair(&replicates, alpha / 2.0, 1.0 - alpha / 2.0)
        .filter(|(lower, upper)| lower.is_finite() && upper.is_finite())
        .ok_or_else(out_of_range)?;

    Ok(BootstrapResult {
        estimate,
        standard_error,
        bias,
        interval: ConfidenceInterval {
            lower,
            upper,
            confidence,
        },
        replicates,
    })
}

/// Mantém o número só se ele existir e for finito: `Some(NaN)` e
/// `Some(infinito)` viram `None`.
fn finite(value: Option<f64>) -> Option<f64> {
    // `filter` mantém o `Some` só se a condição valer.
    value.filter(|number| number.is_finite())
}
