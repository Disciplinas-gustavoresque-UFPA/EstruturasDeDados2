// Testes do bootstrap, num arquivo separado para o código principal ficar
// curto. Os nomes dos testes estão em português, para ficarem fáceis de ler
// na saída do `cargo test`.
//
// Seções:
// 1. Erros e configuração
// 2. Sorteios
// 3. A função bootstrap: resultados
// 4. A função bootstrap: situações especiais (erros)
// 5. Comparação com referências: o bootstrap ideal e o exemplo do guia
// 6. Faixas do histograma das réplicas
// 7. O relatório em texto
// 8. O histograma em SVG
// 9. O guia mostra o que o código produz

use std::cell::{Cell, RefCell};

use super::histogram::{Bin, histogram};
use super::plot::{BOTTOM, HEIGHT, LEFT, RIGHT, TOP, WIDTH};
use super::random::{SplitMix64, uniform_index};
use super::report::{number, percent};
use super::{
    BootstrapConfig, BootstrapError, BootstrapResult, ConfidenceInterval, bootstrap, histogram_svg,
};
use crate::statistics::helpers::assert_close;
use crate::statistics::{mean, median};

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

// ---------------------------------------------------------------------------
// 2. Sorteios
// ---------------------------------------------------------------------------

/// Os `k` primeiros números do gerador com a semente dada.
fn primeiros(seed: u64, k: usize) -> Vec<u64> {
    let mut gerador = SplitMix64::new(seed);
    (0..k).map(|_| gerador.next_u64()).collect()
}

/// Uma "fonte de números" escolhidos a dedo, para testar o sorteio sem
/// depender da sorte. Devolve os números da lista, um por vez, e conta
/// quantos foram usados.
fn fonte_fixa(numeros: &[u64], usados: &mut usize) -> impl FnMut() -> u64 {
    move || {
        let x = numeros[*usados];
        *usados += 1;
        x
    }
}

#[test]
fn splitmix64_bate_com_o_algoritmo_publicado() {
    // Valores calculados por uma implementação independente (em outra
    // linguagem) do algoritmo publicado (Steele, Lea e Flood, 2014).
    assert_eq!(
        primeiros(0, 5),
        [
            0xe220_a839_7b1d_cdaf,
            0x6e78_9e6a_a1b9_65f4,
            0x06c4_5d18_8009_454f,
            0xf88b_b8a8_724c_81ec,
            0x1b39_896a_51a8_749b,
        ]
    );
    assert_eq!(
        primeiros(2026, 5),
        [
            0xdb9c_5598_9194_8d23,
            0x78bc_927d_ed35_455d,
            0xaad7_1e75_cde2_b88e,
            0x6280_938a_d5a1_04f2,
            0xcaa6_9c1e_0798_ff49,
        ]
    );
}

#[test]
fn sementes_extremas_funcionam_e_diferem() {
    // A menor e a maior semente possíveis: o gerador não trava nem repete.
    let menor = primeiros(0, 5);
    let maior = primeiros(u64::MAX, 5);
    assert_eq!(
        maior,
        [
            0xe4d9_7177_1b65_2c20,
            0xe99f_f867_dbf6_82c9,
            0x382f_f84c_b272_81e9,
            0x6d1d_b36c_cba9_82d2,
            0xb4a0_472e_5780_69ae,
        ]
    );
    assert_ne!(menor, maior);
}

#[test]
fn sorteio_descarta_a_sobra_do_fim() {
    // Com n = 3: 2⁶⁴ dividido por 3 deixa resto 1. Então o último número
    // possível, u64::MAX, é a "sobra" e tem de ser descartado; o sorteio
    // pede outro número (5) e devolve 5 mod 3 = 2.
    let mut usados = 0;
    let posicao = uniform_index(3, &mut fonte_fixa(&[u64::MAX, 5], &mut usados));
    assert_eq!(posicao, 2);
    assert_eq!(usados, 2);
}

#[test]
fn sorteio_sem_sobra_nao_descarta() {
    // Com n = 4, 2⁶⁴ é múltiplo de 4: não há sobra, nada é descartado.
    // u64::MAX mod 4 = 3.
    let mut usados = 0;
    let posicao = uniform_index(4, &mut fonte_fixa(&[u64::MAX], &mut usados));
    assert_eq!(posicao, 3);
    assert_eq!(usados, 1);
}

#[test]
fn sorteio_com_n_igual_a_1_devolve_0() {
    // Com uma posição só, a resposta é sempre 0, qualquer que seja o número.
    for numero in [0, 12_345, u64::MAX] {
        let mut usados = 0;
        assert_eq!(uniform_index(1, &mut fonte_fixa(&[numero], &mut usados)), 0);
        assert_eq!(usados, 1);
    }
}

#[test]
fn sorteios_sao_uniformes() {
    // 100.000 sorteios entre 10 posições: cada uma deveria sair cerca de
    // 10.000 vezes. O teste qui-quadrado mede a distância entre o contado e o
    // esperado. Com 9 graus de liberdade, um sorteio honesto passa de 27,88
    // só 1 vez em 1000 (nível 0,001). A semente é fixa, então o resultado não
    // muda de uma execução para outra.
    let n = 10;
    let total = 100_000;
    let mut gerador = SplitMix64::new(2026);
    let mut contagem = vec![0_u32; n];
    for _ in 0..total {
        contagem[uniform_index(n, &mut || gerador.next_u64())] += 1;
    }
    let esperado = total as f64 / n as f64;
    let qui_quadrado: f64 = contagem
        .iter()
        .map(|&c| (c as f64 - esperado).powi(2) / esperado)
        .sum();
    assert!(contagem.iter().all(|&c| c > 0), "contagem: {contagem:?}");
    assert!(qui_quadrado < 27.88, "qui-quadrado = {qui_quadrado}");
}

// ---------------------------------------------------------------------------
// 3. A função bootstrap: resultados
// ---------------------------------------------------------------------------

/// Uma configuração com B reamostras e o resto como no padrão.
fn com_reamostras(resamples: usize) -> BootstrapConfig {
    BootstrapConfig {
        resamples,
        ..Default::default()
    }
}

/// Roda o bootstrap e para o teste se ele der erro.
fn rodar(
    data: &[f64],
    statistic: impl Fn(&[f64]) -> Option<f64>,
    config: &BootstrapConfig,
) -> BootstrapResult {
    bootstrap(data, statistic, config).expect("o bootstrap deveria rodar")
}

#[test]
fn exemplo_da_documentacao() {
    // O mesmo exemplo da documentação de `bootstrap`: as notas de 6 alunos.
    let notas = [7.5, 8.0, 6.0, 9.5, 7.0, 8.5];
    let r = rodar(&notas, mean, &BootstrapConfig::default());
    assert_eq!(r.estimate, 7.75); // 46,5 ÷ 6
    assert_eq!(r.replicates.len(), 2000);
    assert!(r.standard_error > 0.0);
    assert!(r.interval.lower < 7.75 && 7.75 < r.interval.upper);
    assert_eq!(r.interval.confidence, 0.95);
}

#[test]
fn dados_iguais_tem_erro_padrao_zero() {
    // Todos os valores iguais: toda reamostra é igual à amostra. Não é erro:
    // os dados simplesmente não variam.
    let r = rodar(&[3.0; 5], mean, &BootstrapConfig::default());
    assert_eq!(r.estimate, 3.0);
    assert_eq!(r.standard_error, 0.0);
    assert_eq!(r.bias, 0.0);
    assert_eq!((r.interval.lower, r.interval.upper), (3.0, 3.0));
}

#[test]
fn menor_caso_valido_dois_valores_e_duas_reamostras() {
    // O menor caso que roda (o "melhor caso" do custo): n = 2 e B = 2.
    // As reamostras de [1, 2] são [1, 1], [1, 2], [2, 1] e [2, 2], então
    // cada média só pode ser 1; 1,5 ou 2.
    let r = rodar(&[1.0, 2.0], mean, &com_reamostras(2));
    assert_eq!(r.replicates.len(), 2);
    for replica in &r.replicates {
        assert!([1.0, 1.5, 2.0].contains(replica), "réplica {replica}");
    }
    assert!(r.interval.lower <= r.interval.upper);
}

#[test]
fn caso_grande_dez_mil_valores() {
    // Um caso grande dos testes: n = 10.000 e B = 200 (2 milhões de
    // sorteios). Os dados são 0, 1, 2, ..., 9.999, com média 4.999,5.
    let dados: Vec<f64> = (0..10_000).map(|i| i as f64).collect();
    let r = rodar(&dados, mean, &com_reamostras(200));
    assert_eq!(r.estimate, 4999.5);
    assert_eq!(r.replicates.len(), 200);
    assert!(r.interval.lower < 4999.5 && 4999.5 < r.interval.upper);
}

#[test]
fn conta_as_chamadas_da_estatistica() {
    // A complexidade na prática: a estatística é chamada B + 1 vezes (uma nos
    // dados originais e uma em cada reamostra) e recebe n valores em cada
    // chamada, B·n + n no total. Os valores dos dados não mudam essas contas.
    let chamadas = Cell::new(0_usize);
    let valores = Cell::new(0_usize);
    let contadora = |reamostra: &[f64]| {
        chamadas.set(chamadas.get() + 1);
        valores.set(valores.get() + reamostra.len());
        mean(reamostra)
    };
    let dados = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    rodar(&dados, contadora, &com_reamostras(50));
    assert_eq!(chamadas.get(), 50 + 1);
    assert_eq!(valores.get(), 50 * 7 + 7);
}

#[test]
fn reamostras_so_tem_valores_dos_dados() {
    // Cada reamostra tem o mesmo tamanho da amostra e só valores dela.
    let dados = [2.0, 4.0, 9.0];
    let conferida = |reamostra: &[f64]| {
        assert_eq!(reamostra.len(), dados.len());
        assert!(reamostra.iter().all(|v| dados.contains(v)), "{reamostra:?}");
        mean(reamostra)
    };
    rodar(&dados, conferida, &com_reamostras(500));
}

#[test]
fn a_lista_original_nao_muda() {
    let dados = vec![5.0, 1.0, 4.0, 2.0, 3.0];
    let copia = dados.clone();
    rodar(&dados, mean, &BootstrapConfig::default());
    assert_eq!(dados, copia);
}

#[test]
fn mesma_semente_mesmas_replicas() {
    let dados = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let config = BootstrapConfig::default();
    assert_eq!(rodar(&dados, mean, &config), rodar(&dados, mean, &config));
}

#[test]
fn semente_diferente_replicas_diferentes() {
    let dados = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let outra = BootstrapConfig {
        seed: 7,
        ..Default::default()
    };
    let a = rodar(&dados, mean, &BootstrapConfig::default());
    let b = rodar(&dados, mean, &outra);
    assert_ne!(a.replicates, b.replicates);
    // A estimativa vem dos dados originais: não depende da semente.
    assert_eq!(a.estimate, b.estimate);
}

#[test]
fn intervalo_fica_entre_a_menor_e_a_maior_replica() {
    let dados = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let r = rodar(&dados, mean, &BootstrapConfig::default());
    let menor = r.replicates.iter().copied().fold(f64::INFINITY, f64::min);
    let maior = r
        .replicates
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(menor <= r.interval.lower);
    assert!(r.interval.lower <= r.interval.upper);
    assert!(r.interval.upper <= maior);
}

#[test]
fn intervalo_guarda_a_confianca_pedida() {
    let config = BootstrapConfig {
        confidence: 0.90,
        ..Default::default()
    };
    let r = rodar(&[1.0, 2.0, 3.0, 4.0], mean, &config);
    assert_eq!(r.interval.confidence, 0.90);
}

#[test]
fn valores_grandes_mas_validos_funcionam() {
    // Perto do maior f64 (cerca de 1,8 × 10³⁰⁸), mas sem estourar: a média de
    // [1e308, 1e308, 1e308] é 1e308, mesmo que a soma não caiba no f64.
    let r = rodar(&[1e308; 3], mean, &BootstrapConfig::default());
    assert_eq!(r.estimate, 1e308);
    assert_eq!(r.standard_error, 0.0);
    assert_eq!(r.bias, 0.0);
}

#[test]
fn confianca_quase_extrema_funciona() {
    // Confianças válidas bem perto de 0 e de 1, com o mínimo de reamostras.
    for confidence in [0.001, 0.999] {
        let config = BootstrapConfig {
            resamples: 2,
            confidence,
            seed: 2026,
        };
        let r = rodar(&[1.0, 5.0, 9.0], mean, &config);
        assert!(
            r.interval.lower <= r.interval.upper,
            "confiança {confidence}"
        );
    }
}

// ---------------------------------------------------------------------------
// 4. A função bootstrap: situações especiais (erros)
// ---------------------------------------------------------------------------

/// Roda o bootstrap esperando um erro, e devolve o erro.
fn erro(
    data: &[f64],
    statistic: impl Fn(&[f64]) -> Option<f64>,
    config: &BootstrapConfig,
) -> BootstrapError {
    bootstrap(data, statistic, config).expect_err("o bootstrap deveria recusar")
}

#[test]
fn lista_vazia_vira_erro() {
    assert_eq!(
        erro(&[], mean, &BootstrapConfig::default()),
        BootstrapError::TooFewValues { n: 0 }
    );
}

#[test]
fn um_valor_so_vira_erro() {
    assert_eq!(
        erro(&[42.0], mean, &BootstrapConfig::default()),
        BootstrapError::TooFewValues { n: 1 }
    );
}

#[test]
fn nan_vira_erro_com_a_posicao() {
    assert_eq!(
        erro(
            &[1.0, 2.0, f64::NAN, 4.0],
            mean,
            &BootstrapConfig::default()
        ),
        BootstrapError::NotFinite { index: 2 }
    );
}

#[test]
fn infinito_vira_erro() {
    // Com dois valores ruins, a posição relatada é a do primeiro.
    assert_eq!(
        erro(
            &[1.0, f64::NEG_INFINITY, f64::INFINITY],
            mean,
            &BootstrapConfig::default()
        ),
        BootstrapError::NotFinite { index: 1 }
    );
}

#[test]
fn zero_reamostras_vira_erro() {
    assert_eq!(
        erro(&[1.0, 2.0], mean, &com_reamostras(0)),
        BootstrapError::TooFewResamples { resamples: 0 }
    );
}

#[test]
fn uma_reamostra_vira_erro() {
    assert_eq!(
        erro(&[1.0, 2.0], mean, &com_reamostras(1)),
        BootstrapError::TooFewResamples { resamples: 1 }
    );
}

#[test]
fn confianca_invalida_vira_erro() {
    for confidence in [0.0, 1.0, -0.1, 1.5, f64::INFINITY] {
        let config = BootstrapConfig {
            confidence,
            ..Default::default()
        };
        assert_eq!(
            erro(&[1.0, 2.0], mean, &config),
            BootstrapError::InvalidConfidence { confidence }
        );
    }
    // NaN não é igual a nada (nem a ele mesmo), então o `assert_eq!` acima
    // não serve: confere-se só o tipo do erro e que a confiança guardada é NaN.
    let config = BootstrapConfig {
        confidence: f64::NAN,
        ..Default::default()
    };
    match erro(&[1.0, 2.0], mean, &config) {
        BootstrapError::InvalidConfidence { confidence } => assert!(confidence.is_nan()),
        outro => panic!("esperado InvalidConfidence, veio {outro:?}"),
    }
}

#[test]
fn estatistica_indefinida_nos_dados_vira_erro() {
    let config = BootstrapConfig::default();
    let dados = [1.0, 2.0, 3.0];
    assert_eq!(
        erro(&dados, |_| None, &config),
        BootstrapError::StatisticUndefined
    );
    assert_eq!(
        erro(&dados, |_| Some(f64::NAN), &config),
        BootstrapError::StatisticUndefined
    );
    assert_eq!(
        erro(&dados, |_| Some(f64::INFINITY), &config),
        BootstrapError::StatisticUndefined
    );
}

#[test]
fn estatistica_falha_numa_reamostra_vira_erro() {
    // A 1ª chamada é nos dados originais; a 38ª é na reamostra 37.
    // Primeiro, uma estatística que devolve None na 38ª chamada.
    let chamadas = Cell::new(0_usize);
    let falha_na_38 = |reamostra: &[f64]| {
        chamadas.set(chamadas.get() + 1);
        if chamadas.get() == 38 {
            None
        } else {
            mean(reamostra)
        }
    };
    assert_eq!(
        erro(&[1.0, 2.0, 3.0], falha_na_38, &BootstrapConfig::default()),
        BootstrapError::StatisticFailedOnResample {
            resample: 37,
            resamples: 2000,
        }
    );
    // O bootstrap para na falha: não chama a estatística de novo.
    assert_eq!(chamadas.get(), 38);

    // Agora uma que devolve infinito (e não None) na 6ª chamada.
    let chamadas = Cell::new(0_usize);
    let infinita_na_6 = |reamostra: &[f64]| {
        chamadas.set(chamadas.get() + 1);
        if chamadas.get() == 6 {
            Some(f64::INFINITY)
        } else {
            mean(reamostra)
        }
    };
    assert_eq!(
        erro(&[1.0, 2.0, 3.0], infinita_na_6, &com_reamostras(10)),
        BootstrapError::StatisticFailedOnResample {
            resample: 5,
            resamples: 10,
        }
    );
}

#[test]
fn reamostras_demais_vira_erro_sem_derrubar() {
    // Pedir usize::MAX réplicas não pode derrubar o programa: o pedido de
    // memória é recusado e vira um erro comum.
    assert_eq!(
        erro(&[1.0, 2.0], mean, &com_reamostras(usize::MAX)),
        BootstrapError::TooManyResamples {
            resamples: usize::MAX,
        }
    );
}

#[test]
fn valores_enormes_viram_erro_de_escala() {
    // A média de [−1,7e308; 1,7e308] é 0, mas as réplicas vão de −1,7e308 a
    // 1,7e308: o erro padrão não cabe no f64.
    assert_eq!(
        erro(&[-1.7e308, 1.7e308], mean, &BootstrapConfig::default()),
        BootstrapError::OutOfRange
    );
}

#[test]
fn a_primeira_conferencia_que_falha_e_a_relatada() {
    // Vários problemas ao mesmo tempo: só o primeiro da ordem é relatado
    // (tamanho → valores → reamostras → confiança → estatística → memória).
    let config = |resamples, confidence| BootstrapConfig {
        resamples,
        confidence,
        seed: 2026,
    };
    let nenhuma = |_: &[f64]| None;
    assert_eq!(
        erro(&[], nenhuma, &config(0, f64::NAN)),
        BootstrapError::TooFewValues { n: 0 }
    );
    assert_eq!(
        erro(&[f64::NAN, 1.0], nenhuma, &config(0, 2.0)),
        BootstrapError::NotFinite { index: 0 }
    );
    assert_eq!(
        erro(&[1.0, 2.0], nenhuma, &config(0, 2.0)),
        BootstrapError::TooFewResamples { resamples: 0 }
    );
    assert_eq!(
        erro(&[1.0, 2.0], nenhuma, &config(10, 2.0)),
        BootstrapError::InvalidConfidence { confidence: 2.0 }
    );
    assert_eq!(
        erro(&[1.0, 2.0], nenhuma, &config(usize::MAX, 0.95)),
        BootstrapError::StatisticUndefined
    );
}

// ---------------------------------------------------------------------------
// 5. Comparação com referências: o bootstrap ideal e o exemplo do guia
// ---------------------------------------------------------------------------
//
// O "bootstrap ideal" usa **todas** as nⁿ reamostras possíveis, cada uma com a
// mesma chance, em vez de B sorteadas. Ele dá o erro padrão, o viés e os
// quantis **exatos** que o bootstrap sorteado tenta aproximar. Com B grande,
// o resultado sorteado tem de chegar perto, dentro da variação natural do
// sorteio (a "variação de Monte Carlo"):
//
// - o erro padrão sorteado varia em torno do ideal σ com desvio de cerca de
//   σ·√((κ − 1) ÷ (4B)), em que κ é a curtose das réplicas ideais (para a
//   distribuição normal, κ = 3 e o desvio fica σ ÷ √(2B));
// - a média das réplicas varia com desvio σ ÷ √B, e o viés junto com ela.
//
// Os testes aceitam até 4 desvios: um bootstrap correto passa disso menos de
// 1 vez em 10.000, e a semente fixa deixa o resultado igual em toda execução.

/// Média, desvio padrão (dividindo pelo total) e curtose κ de uma lista.
fn momentos(valores: &[f64]) -> (f64, f64, f64) {
    let total = valores.len() as f64;
    let media = valores.iter().sum::<f64>() / total;
    let m2 = valores.iter().map(|x| (x - media).powi(2)).sum::<f64>() / total;
    let m4 = valores.iter().map(|x| (x - media).powi(4)).sum::<f64>() / total;
    (media, m2.sqrt(), m4 / (m2 * m2))
}

/// As réplicas do bootstrap ideal: a estatística em cada uma das nⁿ
/// reamostras, em ordem crescente.
fn replicas_ideais(dados: &[f64], estatistica: impl Fn(&[f64]) -> Option<f64>) -> Vec<f64> {
    let n = dados.len();
    let mut reamostra = vec![0.0; n];
    let mut replicas = Vec::new();
    // Cada número de 0 a nⁿ − 1, escrito na base n, é uma reamostra: os
    // algarismos são as posições sorteadas (como um odômetro de n rodas).
    for codigo in 0..n.pow(n as u32) {
        let mut resto = codigo;
        for valor in reamostra.iter_mut() {
            *valor = dados[resto % n];
            resto /= n;
        }
        replicas.push(estatistica(&reamostra).expect("estatística definida"));
    }
    replicas.sort_by(f64::total_cmp);
    replicas
}

/// Confere o bootstrap sorteado (B reamostras) contra o ideal: erro padrão e
/// viés dentro de 4 desvios de Monte Carlo, e cada limite do intervalo entre
/// os quantis exatos de p − 0,01 e p + 0,01.
fn confere_com_o_ideal(dados: &[f64], estatistica: impl Fn(&[f64]) -> Option<f64>, b: usize) {
    let ideal = replicas_ideais(dados, &estatistica);
    let (media_ideal, ep_ideal, curtose) = momentos(&ideal);
    let vies_ideal = media_ideal - estatistica(dados).unwrap();

    let r = rodar(dados, &estatistica, &com_reamostras(b));

    let b = b as f64;
    let folga_ep = 4.0 * ep_ideal * ((curtose - 1.0) / (4.0 * b)).sqrt();
    assert!(
        (r.standard_error - ep_ideal).abs() < folga_ep,
        "erro padrão {} longe do ideal {ep_ideal} (folga {folga_ep})",
        r.standard_error
    );
    let folga_vies = 4.0 * ep_ideal / b.sqrt();
    assert!(
        (r.bias - vies_ideal).abs() < folga_vies,
        "viés {} longe do ideal {vies_ideal} (folga {folga_vies})",
        r.bias
    );
    // O quantil exato de p: o menor valor com pelo menos p das réplicas
    // ideais até ele.
    let quantil_exato = |p: f64| ideal[(p * ideal.len() as f64).ceil() as usize - 1];
    let limites = (r.interval.lower, r.interval.upper);
    assert!(
        quantil_exato(0.015) <= limites.0 && limites.0 <= quantil_exato(0.035),
        "limite de baixo {} fora de [{}, {}]",
        limites.0,
        quantil_exato(0.015),
        quantil_exato(0.035)
    );
    assert!(
        quantil_exato(0.965) <= limites.1 && limites.1 <= quantil_exato(0.985),
        "limite de cima {} fora de [{}, {}]",
        limites.1,
        quantil_exato(0.965),
        quantil_exato(0.985)
    );
}

#[test]
fn media_bate_com_o_bootstrap_ideal_dos_ratos() {
    // Tempos de sobrevivência dos 7 ratos do grupo tratado (Efron e
    // Tibshirani, 1993, cap. 2). Para a média há fórmula fechada do ideal:
    // erro padrão = √(Σ(xᵢ − x̄)²) ÷ n = 23,36 e viés = 0. (A fórmula de
    // livro, s ÷ √n, dá 25,24: ela divide por n − 1, o ideal divide por n.)
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let n = ratos.len() as f64;
    let (_, desvio, curtose_dados) = momentos(&ratos);
    let ep_ideal = desvio * n.sqrt() / n; // = √(Σ(xᵢ − x̄)²) ÷ n
    assert!((ep_ideal - 23.36).abs() < 0.005);
    // A curtose da média de n sorteios: κ = 3 + (κ_dados − 3) ÷ n.
    let curtose = 3.0 + (curtose_dados - 3.0) / n;

    let b = 100_000;
    let r = rodar(&ratos, mean, &com_reamostras(b));
    let b = b as f64;
    let folga_ep = 4.0 * ep_ideal * ((curtose - 1.0) / (4.0 * b)).sqrt();
    assert!(
        (r.standard_error - ep_ideal).abs() < folga_ep,
        "erro padrão {} longe de {ep_ideal} (folga {folga_ep})",
        r.standard_error
    );
    assert!(r.bias.abs() < 4.0 * ep_ideal / b.sqrt(), "viés {}", r.bias);
}

#[test]
fn mediana_bate_com_a_enumeracao_de_todas_as_reamostras() {
    // 5 valores: 5⁵ = 3.125 reamostras no bootstrap ideal.
    confere_com_o_ideal(&[1.0, 3.0, 4.0, 8.0, 15.0], median, 100_000);
}

#[test]
fn media_bate_com_a_enumeracao_de_todas_as_reamostras() {
    // A média tem muitas réplicas diferentes, então os quantis exatos de
    // 1,5% e 3,5% ficam longe um do outro: o teste confere de verdade de que
    // ponta saem os limites do intervalo.
    confere_com_o_ideal(&[1.0, 3.0, 4.0, 8.0, 15.0], mean, 100_000);
}

#[test]
fn exemplo_resolvido_do_guia() {
    // O exemplo feito à mão no guia: [2, 4, 9], B = 5, semente padrão (2026).
    // A estatística anota cada lista que recebe, para conferir as reamostras.
    let vistas = RefCell::new(Vec::new());
    let anotadora = |lista: &[f64]| {
        vistas.borrow_mut().push(lista.to_vec());
        mean(lista)
    };
    let config = BootstrapConfig {
        resamples: 5,
        ..Default::default()
    };
    let r = rodar(&[2.0, 4.0, 9.0], anotadora, &config);

    // A 1ª chamada é nos dados originais; depois vêm as 5 reamostras.
    let vistas = vistas.into_inner();
    assert_eq!(vistas[0], [2.0, 4.0, 9.0]);
    assert_eq!(
        vistas[1..],
        [
            [4.0, 9.0, 9.0],
            [2.0, 2.0, 2.0],
            [2.0, 4.0, 9.0],
            [9.0, 4.0, 4.0],
            [9.0, 4.0, 9.0],
        ]
    );
    // Réplicas: 22/3, 2, 5, 17/3 e 22/3.
    let esperadas = [22.0 / 3.0, 2.0, 5.0, 17.0 / 3.0, 22.0 / 3.0];
    for (obtida, esperada) in r.replicates.iter().zip(esperadas) {
        assert_close(Some(*obtida), esperada);
    }
    assert_close(Some(r.estimate), 5.0);
    // Média das réplicas = 82/15; viés = 82/15 − 5 = 7/15.
    assert_close(Some(r.bias), 7.0 / 15.0);
    // Desvios das réplicas em quinze avos: 28, −52, −7, 3, 28; quadrados
    // somados = 4330/225; ÷ (5 − 1) e raiz: √4330 ÷ 30 ≈ 2,193.
    assert_close(Some(r.standard_error), 4330.0_f64.sqrt() / 30.0);
    // Réplicas em ordem: 2, 5, 17/3, 22/3, 22/3. Quantil 2,5%: posição
    // h = 4 × 0,025 = 0,1 → 2 + 0,1 × (5 − 2) = 2,3. Quantil 97,5%:
    // h = 3,9 → 22/3 + 0,9 × (22/3 − 22/3) = 22/3.
    assert_close(Some(r.interval.lower), 2.3);
    assert_close(Some(r.interval.upper), 22.0 / 3.0);
}

// ---------------------------------------------------------------------------
// 6. Faixas do histograma das réplicas
// ---------------------------------------------------------------------------

/// As réplicas do exemplo dos ratos com o padrão (B = 2000, semente 2026).
fn replicas_dos_ratos() -> Vec<f64> {
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    rodar(&ratos, mean, &BootstrapConfig::default()).replicates
}

/// Confere o que vale para qualquer histograma: as contagens somam o total,
/// as faixas são vizinhas (o fim de uma é o início da próxima), tudo é finito
/// e cada valor está dentro do histograma.
fn confere_faixas(valores: &[f64], faixas: &[Bin]) {
    assert!(!faixas.is_empty());
    let soma: usize = faixas.iter().map(|f| f.count).sum();
    assert_eq!(soma, valores.len());
    for f in faixas {
        assert!(f.start.is_finite() && f.end.is_finite() && f.start <= f.end);
    }
    for par in faixas.windows(2) {
        assert_eq!(par[0].end, par[1].start);
    }
    for &v in valores {
        assert!(
            faixas[0].start <= v && v <= faixas[faixas.len() - 1].end,
            "{v}"
        );
    }
}

#[test]
fn faixas_somam_todas_as_replicas() {
    // Os ratos: réplicas de cerca de 23 a 175. Um décimo disso é 15, e a
    // largura redonda mais perto é 20: faixas de 20 a 180.
    let replicas = replicas_dos_ratos();
    let faixas = histogram(&replicas);
    confere_faixas(&replicas, &faixas);
    let inicios: Vec<f64> = faixas.iter().map(|f| f.start).collect();
    assert_eq!(
        inicios,
        [20.0, 40.0, 60.0, 80.0, 100.0, 120.0, 140.0, 160.0]
    );
    assert_eq!(faixas[7].end, 180.0);
    let contagens: Vec<usize> = faixas.iter().map(|f| f.count).collect();
    assert_eq!(contagens, [31, 236, 527, 633, 409, 131, 29, 4]);
}

#[test]
fn faixas_tem_largura_redonda() {
    // A largura é 1, 2 ou 5 × 10ᵏ, e sobram entre 7 e 16 faixas.
    let conjuntos: Vec<Vec<f64>> = vec![
        replicas_dos_ratos(),
        vec![0.0, 1.0],
        vec![0.013, 0.0171, 0.02],
        vec![-350.0, 1234.5, 999.0, 17.0],
        (0..1000).map(|i| (i as f64).sqrt()).collect(),
    ];
    for valores in conjuntos {
        let faixas = histogram(&valores);
        confere_faixas(&valores, &faixas);
        let largura = faixas[0].end - faixas[0].start;
        let potencia = 10f64.powf(largura.log10().floor());
        let base = (largura / potencia * 1e9).round() / 1e9;
        assert!([1.0, 2.0, 5.0].contains(&base), "largura {largura}");
        assert!((7..=16).contains(&faixas.len()), "{} faixas", faixas.len());
    }
}

#[test]
fn valores_iguais_dao_uma_faixa() {
    // Sem variação não há largura para escolher: uma faixa só, de 3 a 3.
    let faixas = histogram(&[3.0; 5]);
    assert_eq!(faixas.len(), 1);
    assert_eq!(
        (faixas[0].start, faixas[0].end, faixas[0].count),
        (3.0, 3.0, 5)
    );
}

#[test]
fn o_maior_valor_cai_na_ultima_faixa() {
    // O 10 fica exatamente no início de uma faixa nova (10 a 11), e o 0,3 cai
    // perto da borda de 0,3 por causa do arredondamento do f64.
    for valores in [vec![0.0, 10.0], vec![0.0, 0.1, 0.2, 0.3]] {
        let faixas = histogram(&valores);
        confere_faixas(&valores, &faixas);
        assert!(faixas[faixas.len() - 1].count >= 1);
    }
}

#[test]
fn faixas_com_valores_negativos() {
    // De −7,5 a 2: um décimo da distância é 0,95, e a largura redonda é 1.
    // As faixas começam num múltiplo de 1: a primeira é de −8 a −7.
    let valores = [-7.5, -1.0, 2.0];
    let faixas = histogram(&valores);
    confere_faixas(&valores, &faixas);
    assert_eq!(
        (faixas[0].start, faixas[0].end, faixas[0].count),
        (-8.0, -7.0, 1)
    );
}

#[test]
fn faixas_com_valores_enormes_e_minusculos() {
    // Perto do limite do f64 e perto de zero: nada estoura, nada vira NaN.
    for valores in [
        vec![1.0e300, 1.1e300, 1.2e300],
        vec![-1.7e308, 1.7e308],
        vec![0.0, 5e-324],
        vec![1e-310, 3e-310, 2e-310],
    ] {
        confere_faixas(&valores, &histogram(&valores));
    }
}

// ---------------------------------------------------------------------------
// 7. O relatório em texto
// ---------------------------------------------------------------------------
//
// Os textos esperados foram gerados por uma implementação independente das
// regras de formatação (em outra linguagem), e não copiados da saída deste
// código.

/// O relatório de um bootstrap da média, linha por linha.
fn relatorio(dados: &[f64], config: &BootstrapConfig) -> Vec<String> {
    rodar(dados, mean, config)
        .to_string()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn relatorio_dos_ratos_letra_por_letra() {
    let esperado = [
        "Bootstrap com 2.000 reamostras",
        "Estimativa ............. 86,8571",
        "Erro padrão ............ 23,5137",
        "Viés ................... −0,1440",
        "Intervalo de 95% ....... [43,4214; 135,5714]",
        "",
        "Réplicas por faixa",
        "   20 a  40 │█▊                                    31",
        "   40 a  60 │█████████████▍                       236",
        "   60 a  80 │██████████████████████████████       527",
        "   80 a 100 │████████████████████████████████████ 633",
        "  100 a 120 │███████████████████████▎             409",
        "  120 a 140 │███████▌                             131",
        "  140 a 160 │█▋                                    29",
        "  160 a 180 │▎                                      4",
    ];
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    assert_eq!(relatorio(&ratos, &BootstrapConfig::default()), esperado);
}

#[test]
fn relatorio_do_exemplo_pequeno() {
    // [2, 4, 9] com B = 5, o exemplo feito à mão no guia. As faixas vazias
    // também aparecem, com a contagem 0.
    let esperado = [
        "Bootstrap com 5 reamostras",
        "Estimativa ............. 5,0000",
        "Erro padrão ............ 2,1934",
        "Viés ................... 0,4667",
        "Intervalo de 95% ....... [2,3000; 7,3333]",
        "",
        "Réplicas por faixa",
        "  2,0 a 2,5 │██████████████████                   1",
        "  2,5 a 3,0 │                                     0",
        "  3,0 a 3,5 │                                     0",
        "  3,5 a 4,0 │                                     0",
        "  4,0 a 4,5 │                                     0",
        "  4,5 a 5,0 │                                     0",
        "  5,0 a 5,5 │██████████████████                   1",
        "  5,5 a 6,0 │██████████████████                   1",
        "  6,0 a 6,5 │                                     0",
        "  6,5 a 7,0 │                                     0",
        "  7,0 a 7,5 │████████████████████████████████████ 2",
    ];
    assert_eq!(relatorio(&[2.0, 4.0, 9.0], &com_reamostras(5)), esperado);
}

#[test]
fn relatorio_de_dados_iguais() {
    // Sem variação: erro padrão 0 e uma faixa só, com as 2000 réplicas.
    let esperado = [
        "Bootstrap com 2.000 reamostras",
        "Estimativa ............. 3,0000",
        "Erro padrão ............ 0,0000",
        "Viés ................... 0,0000",
        "Intervalo de 95% ....... [3,0000; 3,0000]",
        "",
        "Réplicas por faixa",
        "  3,0000 │████████████████████████████████████ 2000",
    ];
    assert_eq!(relatorio(&[3.0; 5], &BootstrapConfig::default()), esperado);
}

#[test]
fn relatorio_com_duas_reamostras() {
    // O menor B possível: "2 reamostras" (sem ponto de milhar) e as
    // contagens somam 2.
    let esperado = [
        "Bootstrap com 2 reamostras",
        "Estimativa ............. 3,0000",
        "Erro padrão ............ 2,8284",
        "Viés ................... 0,0000",
        "Intervalo de 95% ....... [1,1000; 4,9000]",
        "",
        "Réplicas por faixa",
        "  1,0 a 1,5 │████████████████████████████████████ 1",
        "  1,5 a 2,0 │                                     0",
        "  2,0 a 2,5 │                                     0",
        "  2,5 a 3,0 │                                     0",
        "  3,0 a 3,5 │                                     0",
        "  3,5 a 4,0 │                                     0",
        "  4,0 a 4,5 │                                     0",
        "  4,5 a 5,0 │                                     0",
        "  5,0 a 5,5 │████████████████████████████████████ 1",
    ];
    assert_eq!(relatorio(&[1.0, 5.0], &com_reamostras(2)), esperado);
}

#[test]
fn numeros_com_virgula_e_sinal_de_menos() {
    assert_eq!(number(-0.144), "−0,1440");
    assert_eq!(number(12500.5), "12.500,5000");
    assert_eq!(number(0.0), "0,0000");
    assert_eq!(number(-0.0), "0,0000");
    assert_eq!(number(-0.00001), "−1,0000e−5");
}

#[test]
fn numeros_extremos_em_notacao_cientifica() {
    // De 10⁹ para cima e abaixo de 10⁻⁴ (fora o zero): notação científica,
    // para não escrever 300 dígitos.
    assert_eq!(number(1e308), "1,0000e308");
    assert_eq!(number(-2.5e-5), "−2,5000e−5");
    assert_eq!(number(1e9), "1,0000e9");
    assert_eq!(number(999_999_999.0), "999.999.999,0000");
    assert_eq!(number(0.0001), "0,0001");
}

#[test]
fn porcentagens() {
    assert_eq!(percent(0.95), "95%");
    assert_eq!(percent(0.9), "90%");
    assert_eq!(percent(0.999), "99,9%");
    assert_eq!(percent(0.5), "50%");
    assert_eq!(percent(0.001), "0,1%");
}

#[test]
fn faixa_com_poucas_replicas_ainda_mostra_um_traco() {
    // 1000 réplicas numa faixa e 1 noutra: pela proporção, a barra da faixa
    // de 1 teria 0 oitavos de bloco. Ela ganha o menor traço (▏), para não
    // parecer vazia.
    let mut replicates = vec![1.0; 1000];
    replicates.push(2.0);
    let r = BootstrapResult {
        estimate: 1.0,
        standard_error: 0.0,
        bias: 0.0,
        interval: ConfidenceInterval {
            lower: 1.0,
            upper: 1.0,
            confidence: 0.95,
        },
        replicates,
    };
    let texto = r.to_string();
    let ultima = texto.lines().last().unwrap();
    assert!(ultima.contains("│▏ ") && ultima.ends_with(" 1"), "{ultima}");
}

#[test]
fn faixas_de_valores_minusculos_em_notacao_cientifica() {
    // Réplicas perto de 10⁻⁶: os rótulos das faixas saem em notação
    // científica ("1,0e−6 a 1,5e−6"), e não "0,0000010 a 0,0000015".
    let r = rodar(&[1e-6, 2e-6, 5e-6], mean, &BootstrapConfig::default());
    let texto = r.to_string();
    let faixas: Vec<&str> = texto
        .lines()
        .skip_while(|linha| *linha != "Réplicas por faixa")
        .skip(1)
        .collect();
    assert!(
        faixas[0].starts_with("  1,0e−6 a 1,5e−6 │"),
        "{}",
        faixas[0]
    );
    for linha in faixas {
        assert!(
            linha.contains("e−6 │") && !linha.contains("0,000"),
            "{linha}"
        );
    }
}

#[test]
fn relatorio_de_resultado_montado_a_mao_nao_derruba() {
    // Os campos do resultado são públicos: alguém pode montar um à mão, sem
    // réplicas ou com NaN. Imprimir não pode derrubar o programa.
    let montado = |replicates: Vec<f64>, valor: f64| BootstrapResult {
        estimate: valor,
        standard_error: valor,
        bias: valor,
        interval: ConfidenceInterval {
            lower: valor,
            upper: valor,
            confidence: 0.95,
        },
        replicates,
    };
    let vazio = montado(Vec::new(), 1.0).to_string();
    assert!(vazio.contains("Bootstrap com 0 reamostras"));
    assert!(vazio.ends_with("Réplicas por faixa: nenhuma réplica"));
    let com_nan = montado(vec![f64::NAN, 1.0, f64::INFINITY], f64::NAN).to_string();
    assert!(com_nan.contains("Réplicas por faixa"));
}

// ---------------------------------------------------------------------------
// 8. O histograma em SVG
// ---------------------------------------------------------------------------

/// O SVG de um bootstrap da média.
fn svg_da_media(dados: &[f64], config: &BootstrapConfig) -> String {
    histogram_svg(
        &rodar(dados, mean, config),
        "Título",
        "média das reamostras",
    )
}

/// O valor numérico do atributo `nome="..."` dentro de uma tag.
fn atributo(tag: &str, nome: &str) -> f64 {
    // Um espaço na frente, para o primeiro atributo da tag também ter um.
    let tag = format!(" {tag}");
    let chave = format!(" {nome}=\"");
    let inicio = tag.find(&chave).expect("atributo existe") + chave.len();
    let resto = &tag[inicio..];
    resto[..resto.find('"').unwrap()].parse().expect("número")
}

/// As tags `<tag ...>` do SVG que têm `class="classe"`.
fn tags<'a>(svg: &'a str, tag: &str, classe: &str) -> Vec<&'a str> {
    let marca = format!("class=\"{classe}\"");
    svg.split(&format!("<{tag} "))
        .skip(1)
        .map(|pedaco| &pedaco[..pedaco.find('>').unwrap()])
        .filter(|t| t.contains(&marca))
        .collect()
}

/// Os retângulos (x, y, largura, altura) de uma classe.
fn retangulos(svg: &str, classe: &str) -> Vec<(f64, f64, f64, f64)> {
    tags(svg, "rect", classe)
        .iter()
        .map(|t| {
            let (x, y) = (atributo(t, "x"), atributo(t, "y"));
            (x, y, atributo(t, "width"), atributo(t, "height"))
        })
        .collect()
}

#[test]
fn svg_tem_uma_barra_por_faixa_com_valores() {
    // Os ratos: 8 faixas, todas com réplicas.
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let svg = svg_da_media(&ratos, &BootstrapConfig::default());
    assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
    assert_eq!(retangulos(&svg, "barra").len(), 8);
    // No exemplo pequeno, as faixas vazias não ganham barra: 4 de 11.
    let svg = svg_da_media(&[2.0, 4.0, 9.0], &com_reamostras(5));
    assert_eq!(retangulos(&svg, "barra").len(), 4);
}

#[test]
fn alturas_proporcionais_as_contagens() {
    // A faixa mais cheia (633 réplicas) e a de 31: a razão das alturas é a
    // razão das contagens.
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let barras = retangulos(&svg_da_media(&ratos, &BootstrapConfig::default()), "barra");
    let razao = barras[3].3 / barras[0].3;
    assert!((razao - 633.0 / 31.0).abs() < 0.01, "razão {razao}");
}

#[test]
fn svg_marca_a_estimativa_dentro_do_intervalo() {
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let svg = svg_da_media(&ratos, &BootstrapConfig::default());
    let faixa = retangulos(&svg, "intervalo");
    assert_eq!(faixa.len(), 1);
    let linha = tags(&svg, "line", "estimativa");
    assert_eq!(linha.len(), 1);
    let x = atributo(linha[0], "x1");
    assert!(faixa[0].0 < x && x < faixa[0].0 + faixa[0].2);
    // A legenda traz os números, no mesmo formato do relatório em texto.
    assert!(svg.contains("86,8571") && svg.contains("23,5137"));
    assert!(svg.contains("[43,4214; 135,5714]"));
}

#[test]
fn bordas_do_intervalo_e_estimativa_ficam_na_frente_das_barras() {
    // No SVG, o que vem depois no texto é pintado por cima. A faixa laranja
    // vem antes das barras (fica atrás); as bordas tracejadas e a linha da
    // estimativa vêm depois (ficam visíveis mesmo dentro de uma barra).
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    let svg = svg_da_media(&ratos, &BootstrapConfig::default());
    let primeira_barra = svg.find("class=\"barra\"").unwrap();
    let ultima_barra = svg.rfind("class=\"barra\"").unwrap();
    assert_eq!(tags(&svg, "line", "borda").len(), 2);
    assert!(svg.find("class=\"intervalo\"").unwrap() < primeira_barra);
    assert!(svg.find("class=\"borda\"").unwrap() > ultima_barra);
    assert!(svg.find("class=\"estimativa\"").unwrap() > ultima_barra);
}

#[test]
fn barras_ficam_dentro_da_area_do_desenho() {
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    for svg in [
        svg_da_media(&ratos, &BootstrapConfig::default()),
        svg_da_media(&[2.0, 4.0, 9.0], &com_reamostras(5)),
        svg_da_media(&[-7.5, -1.0, 2.0], &BootstrapConfig::default()),
        svg_da_media(&[1.0, 5.0], &com_reamostras(2)),
        // Dados iguais: a barra única tem largura própria (a faixa não tem).
        svg_da_media(&[3.0; 5], &BootstrapConfig::default()),
        svg_da_media(&[1e308; 3], &BootstrapConfig::default()),
    ] {
        for (x, y, largura, altura) in retangulos(&svg, "barra") {
            assert!(largura > 0.0 && altura > 0.0);
            assert!(
                LEFT - 0.01 <= x && x + largura <= WIDTH - RIGHT + 0.01,
                "x {x}"
            );
            assert!(
                TOP - 0.01 <= y && y + altura <= HEIGHT - BOTTOM + 0.01,
                "y {y}"
            );
        }
    }
}

#[test]
fn svg_de_dados_iguais_nao_tem_nan() {
    // Sem variação (e até perto do limite do f64): uma barra, nada de NaN.
    for dados in [vec![3.0; 5], vec![1e308; 3]] {
        let svg = svg_da_media(&dados, &BootstrapConfig::default());
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
        assert_eq!(retangulos(&svg, "barra").len(), 1);
    }
}

#[test]
fn titulo_e_rotulo_sao_protegidos() {
    // Caracteres especiais do SVG viram códigos, para não estragar o desenho.
    let r = rodar(&[1.0, 2.0, 3.0], mean, &BootstrapConfig::default());
    let svg = histogram_svg(&r, "a < b & \"c\"", "x > 'y'");
    assert!(svg.contains("a &lt; b &amp; &quot;c&quot;"));
    assert!(svg.contains("x &gt; &#39;y&#39;"));
    assert!(!svg.contains("a < b"));
}

#[test]
fn svg_sem_replicas_nao_derruba() {
    // Um resultado montado à mão, sem réplicas: o desenho sai, sem barras.
    let r = BootstrapResult {
        estimate: 1.0,
        standard_error: 0.0,
        bias: 0.0,
        interval: ConfidenceInterval {
            lower: 1.0,
            upper: 1.0,
            confidence: 0.95,
        },
        replicates: Vec::new(),
    };
    let svg = histogram_svg(&r, "vazio", "x");
    assert!(retangulos(&svg, "barra").is_empty());
    assert!(!svg.contains("NaN"));
    // Montado à mão com NaN e infinito (a função `bootstrap` nunca devolve
    // isso): o desenho sai inteiro, sem derrubar o programa.
    let estranho = BootstrapResult {
        estimate: f64::NAN,
        interval: ConfidenceInterval {
            lower: f64::NEG_INFINITY,
            upper: f64::NAN,
            confidence: 0.95,
        },
        replicates: vec![f64::NAN, 1.0, f64::INFINITY],
        ..r
    };
    let svg = histogram_svg(&estranho, "estranho", "x");
    assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
}

// ---------------------------------------------------------------------------
// 9. O guia mostra o que o código produz
// ---------------------------------------------------------------------------

/// O exemplo dos ratos, como no guia.
fn ratos_do_guia() -> BootstrapResult {
    let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
    rodar(&ratos, mean, &BootstrapConfig::default())
}

#[test]
fn imagem_do_guia_esta_atualizada() {
    // A imagem do guia é a saída de `histogram_svg`, byte por byte. Se o
    // desenho mudar, este teste lembra de gerar a imagem de novo.
    let svg = histogram_svg(
        &ratos_do_guia(),
        "Bootstrap da média: 7 ratos tratados",
        "média das reamostras (dias)",
    );
    assert_eq!(
        include_str!("../../../docs/estatistica/bootstrap_ratos.svg").replace("\r\n", "\n"),
        svg
    );
}

#[test]
fn relatorio_do_guia_esta_atualizado() {
    // O relatório em texto que aparece no guia é o que `println!("{r}")`
    // imprime de verdade.
    // O checkout pode usar CRLF no Windows; compare o conteúdo com LF.
    let guia = include_str!("../../../docs/estatistica/bootstrap.md").replace("\r\n", "\n");
    let relatorio = ratos_do_guia().to_string();
    assert!(guia.contains(&format!("```text\n{relatorio}\n```")));
}
