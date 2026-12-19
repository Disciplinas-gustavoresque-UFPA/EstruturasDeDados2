// Testes do bootstrap, num arquivo separado para o código principal ficar
// curto. Os nomes dos testes estão em português, para ficarem fáceis de ler
// na saída do `cargo test`.
//
// Seções:
// 1. Erros e configuração
// 2. Sorteios

use super::random::{SplitMix64, uniform_index};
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
    // Valores calculados por uma implementação independente do algoritmo
    // publicado (Steele, Lea e Flood, 2014). O primeiro número da semente 0,
    // 0xe220a8397b1dcdaf, é o valor de referência mais citado do SplitMix64.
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
