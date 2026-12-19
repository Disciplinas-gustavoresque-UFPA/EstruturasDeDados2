// Testes do bootstrap, num arquivo separado para o código principal ficar
// curto. Os nomes dos testes estão em português, para ficarem fáceis de ler
// na saída do `cargo test`.
//
// Seções:
// 1. Erros e configuração

use super::{BootstrapConfig, BootstrapError};

// ---------------------------------------------------------------------------
// 1. Erros e configuração
// ---------------------------------------------------------------------------

#[test]
fn configuracao_padrao_tem_2000_reamostras_95_por_cento_e_semente_2026() {
    assert_eq!(
        BootstrapConfig::default(),
        BootstrapConfig {
            resamples: 2000,
            confidence: 0.95,
            seed: 2026,
        }
    );
}

#[test]
fn mensagens_de_erro_em_portugues() {
    // Cada erro, com o texto exato que a pessoa vai ler.
    let casos = [
        (
            BootstrapError::TooFewValues { n: 0 },
            "A lista está vazia. O bootstrap precisa de pelo menos 2 valores.",
        ),
        (
            BootstrapError::TooFewValues { n: 1 },
            "A lista tem só 1 valor. Com um valor só, toda reamostra seria igual e não \
             haveria variação para medir: o bootstrap precisa de pelo menos 2 valores.",
        ),
        (
            // O campo `index` conta a partir de 0; a mensagem conta como uma
            // pessoa conta (a posição 3 é o 4º valor).
            BootstrapError::NotFinite { index: 3 },
            "O 4º valor da lista não é um número finito: é NaN ou infinito. \
             Retire ou corrija esse valor.",
        ),
        (
            BootstrapError::TooFewResamples { resamples: 1 },
            "Foram pedidas 1 reamostra(s). São necessárias pelo menos 2, porque o erro \
             padrão divide por B − 1. Para um intervalo confiável, use 1000 ou mais.",
        ),
        (
            BootstrapError::InvalidConfidence { confidence: 1.5 },
            "A confiança 1.5 não vale: ela precisa ficar entre 0 e 1, sem os extremos \
             (por exemplo, 0.95 para 95%).",
        ),
        (
            BootstrapError::StatisticUndefined,
            "A estatística não tem resultado nos dados originais: devolveu None, NaN ou \
             infinito. Confira se ela serve para estes dados.",
        ),
        (
            BootstrapError::StatisticFailedOnResample {
                resample: 37,
                resamples: 2000,
            },
            "A estatística não teve resultado na reamostra 37 de 2000: devolveu None, NaN \
             ou infinito. A reamostra não foi descartada, para não enviesar o resultado; \
             escolha uma estatística que funcione em qualquer reamostra destes dados.",
        ),
        (
            BootstrapError::TooManyResamples { resamples: 7 },
            "Não há memória para guardar 7 réplicas. Use menos reamostras.",
        ),
        (
            BootstrapError::OutOfRange,
            "Os valores são grandes demais: o erro padrão, o viés ou o intervalo não \
             cabem num número do computador (f64). Mude a escala dos dados, por exemplo \
             dividindo todos por 1000.",
        ),
    ];
    for (erro, esperado) in casos {
        assert_eq!(erro.to_string(), esperado, "mensagem de {erro:?}");
    }
}

#[test]
fn erro_implementa_std_error() {
    // Quem usa a biblioteca pode guardar o erro junto com erros de outras
    // bibliotecas, no tipo comum `Box<dyn std::error::Error>`.
    let erro: Box<dyn std::error::Error> = Box::new(BootstrapError::OutOfRange);
    assert!(!erro.to_string().is_empty());
}
