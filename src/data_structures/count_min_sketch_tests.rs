use super::{CountMinSketch, MergeError};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;
use std::f64::consts::E;

fn verifica_invariante(sketch: &CountMinSketch) {
    assert_eq!(sketch.table.len(), sketch.width() * sketch.depth());
    for row in 0..sketch.depth() {
        let inicio = row * sketch.width();
        let soma_linha: u64 = sketch.table[inicio..inicio + sketch.width()]
            .iter()
            .copied()
            .fold(0u64, u64::saturating_add);
        assert_eq!(soma_linha, sketch.total_count());
    }
}

#[test]
fn sketch_novo_esta_vazio() {
    let cms = CountMinSketch::new(128, 4);
    assert_eq!(cms.width(), 128);
    assert_eq!(cms.depth(), 4);
    assert_eq!(cms.total_count(), 0);
    assert!(cms.is_empty());
    assert_eq!(cms.estimate("inexistente"), 0);
    assert_eq!(cms.estimate(&42), 0);
    verifica_invariante(&cms);
}

#[test]
fn with_error_bounds_calcula_dimensoes_esperadas() {
    let eps = 0.01;
    let delta = 0.001;
    let cms = CountMinSketch::with_error_bounds(eps, delta);

    let esperado_w = (E / eps).ceil() as usize;
    let esperado_d = (1.0 / delta).ln().ceil() as usize;
    assert_eq!(cms.width(), esperado_w);
    assert_eq!(cms.depth(), esperado_d);
    assert!(cms.is_empty());
    verifica_invariante(&cms);
}

#[test]
#[should_panic(expected = "width")]
fn new_rejeita_width_zero() {
    let _ = CountMinSketch::new(0, 4);
}

#[test]
#[should_panic(expected = "depth")]
fn new_rejeita_depth_zero() {
    let _ = CountMinSketch::new(16, 0);
}

#[test]
#[should_panic(expected = "epsilon")]
fn with_error_bounds_rejeita_epsilon_invalido() {
    let _ = CountMinSketch::with_error_bounds(0.0, 0.05);
}

#[test]
#[should_panic(expected = "epsilon")]
fn with_error_bounds_rejeita_epsilon_um() {
    let _ = CountMinSketch::with_error_bounds(1.0, 0.05);
}

#[test]
#[should_panic(expected = "epsilon")]
fn with_error_bounds_rejeita_epsilon_nan() {
    let _ = CountMinSketch::with_error_bounds(f64::NAN, 0.05);
}

#[test]
#[should_panic(expected = "delta")]
fn with_error_bounds_rejeita_delta_invalido() {
    let _ = CountMinSketch::with_error_bounds(0.05, 1.0);
}

#[test]
#[should_panic(expected = "delta")]
fn with_error_bounds_rejeita_delta_negativo() {
    let _ = CountMinSketch::with_error_bounds(0.05, -0.1);
}

#[test]
fn insert_add_e_estimate_basico() {
    let mut cms = CountMinSketch::new(512, 4);

    cms.insert("rust");
    cms.insert("rust");
    cms.add("cargo", 10);
    cms.add("clippy", 0);

    assert!(!cms.is_empty());
    assert_eq!(cms.total_count(), 12);
    assert!(cms.estimate("rust") >= 2);
    assert!(cms.estimate(&String::from("rust")) >= 2);
    assert_eq!(cms.estimate("rust"), cms.estimate(&String::from("rust")));
    assert!(cms.estimate("cargo") >= 10);
    assert_eq!(cms.estimate("clippy"), 0);
    verifica_invariante(&cms);
}

#[test]
fn clear_reinicia_contadores_e_mantem_configuracao() {
    let mut cms = CountMinSketch::with_seed(64, 5, 12345);
    cms.add("a", 50);
    cms.add("b", 25);
    assert_eq!(cms.total_count(), 75);

    cms.clear();
    assert!(cms.is_empty());
    assert_eq!(cms.total_count(), 0);
    assert_eq!(cms.width(), 64);
    assert_eq!(cms.depth(), 5);
    assert_eq!(cms.seed(), 12345);
    assert_eq!(cms.estimate("a"), 0);
    assert_eq!(cms.estimate("b"), 0);
    verifica_invariante(&cms);
}

#[test]
fn extend_e_tipos_customizados() {
    #[derive(Hash)]
    struct Evento {
        id: u32,
        tipo: &'static str,
    }

    let mut cms = CountMinSketch::new(256, 4);
    cms.extend(["a", "b", "a", "c", "a"]);
    assert_eq!(cms.total_count(), 5);
    assert!(cms.estimate(&"a") >= 3);

    let ev = Evento { id: 7, tipo: "ok" };
    cms.add(&ev, 4);
    assert_eq!(cms.total_count(), 9);
    assert!(cms.estimate(&ev) >= 4);
    verifica_invariante(&cms);
}

#[test]
fn merge_compativel_equivale_a_fluxo_unico() {
    let mut a = CountMinSketch::new(256, 5);
    let mut b = CountMinSketch::new(256, 5);
    let mut combinado = CountMinSketch::new(256, 5);

    let lote_a = [("x", 3), ("y", 7), ("z", 1)];
    let lote_b = [("x", 5), ("w", 9), ("y", 2)];

    for &(k, v) in &lote_a {
        a.add(k, v);
        combinado.add(k, v);
    }
    for &(k, v) in &lote_b {
        b.add(k, v);
        combinado.add(k, v);
    }

    let mut b_copia = b.clone();
    assert_eq!(a.merge(&b), Ok(()));
    assert_eq!(b_copia.merge(&CountMinSketch::new(256, 5)), Ok(()));
    assert_eq!(a, combinado);
    assert_eq!(a.total_count(), 27);
    assert!(a.estimate("x") >= 8);
    assert!(a.estimate("y") >= 9);
    assert!(a.estimate("w") >= 9);
    verifica_invariante(&a);
}

#[test]
fn merge_incompativel_retorna_erro_sem_modificar() {
    let mut base = CountMinSketch::with_seed(64, 4, 10);
    base.add("k", 5);
    let snapshot = base.clone();

    let outra_dim = CountMinSketch::with_seed(32, 4, 10);
    let err_dim = base.merge(&outra_dim).unwrap_err();
    assert_eq!(
        err_dim,
        MergeError::DimensionMismatch {
            expected: (64, 4),
            found: (32, 4),
        }
    );
    assert!(err_dim.to_string().contains("64x4"));
    assert_eq!(base, snapshot);

    let outra_seed = CountMinSketch::with_seed(64, 4, 99);
    let err_seed = base.merge(&outra_seed).unwrap_err();
    assert_eq!(
        err_seed,
        MergeError::SeedMismatch {
            expected: 10,
            found: 99,
        }
    );
    assert!(err_seed.to_string().contains("seeds"));
    assert_eq!(base, snapshot);
}

#[test]
fn saturacao_em_overflow_nao_entra_em_panico() {
    let mut a = CountMinSketch::new(32, 3);
    let mut b = CountMinSketch::new(32, 3);

    a.add("big", u64::MAX - 5);
    a.add("big", 10);
    assert_eq!(a.estimate("big"), u64::MAX);
    assert_eq!(a.total_count(), u64::MAX);

    b.add("big", 100);
    assert_eq!(a.merge(&b), Ok(()));
    assert_eq!(a.estimate("big"), u64::MAX);
    assert_eq!(a.total_count(), u64::MAX);
}

#[test]
fn pior_caso_largura_um_colide_tudo_sem_subestimar() {
    let mut cms = CountMinSketch::new(1, 3);
    cms.add("a", 4);
    cms.add("b", 6);
    cms.add("c", 10);

    assert_eq!(cms.total_count(), 20);
    assert_eq!(cms.estimate("a"), 20);
    assert_eq!(cms.estimate("b"), 20);
    assert_eq!(cms.estimate("nao_inserido"), 20);
    verifica_invariante(&cms);
}

#[test]
fn estresse_nunca_subestima_e_respeita_margem_de_erro() {
    let eps = 0.005;
    let delta = 0.001;
    let mut cms = CountMinSketch::with_error_bounds(eps, delta);
    let mut exato: HashMap<u32, u64> = HashMap::new();
    let mut rng = StdRng::seed_from_u64(0x2026_C0DE);

    let total_eventos = 50_000u64;
    for _ in 0..total_eventos {
        // Distribuição desbalanceada: poucos itens muito frequentes + cauda larga.
        let chave = if rng.gen_ratio(30, 100) {
            rng.gen_range(0..10)
        } else {
            rng.gen_range(10..5_000)
        };
        cms.insert(&chave);
        *exato.entry(chave).or_insert(0) += 1;
    }

    assert_eq!(cms.total_count(), total_eventos);
    verifica_invariante(&cms);

    let margem = (eps * total_eventos as f64).ceil() as u64;
    let mut acima_da_margem = 0usize;

    for (&chave, &freq_real) in &exato {
        let est = cms.estimate(&chave);
        assert!(
            est >= freq_real,
            "subestimou chave {chave}: estimado {est} < real {freq_real}"
        );
        if est > freq_real + margem {
            acima_da_margem += 1;
        }
    }

    let taxa_violacao = acima_da_margem as f64 / exato.len() as f64;
    assert!(
        taxa_violacao <= 0.02,
        "taxa de violação acima do esperado: {taxa_violacao:.4} ({acima_da_margem}/{})",
        exato.len()
    );
}

#[test]
fn construtores_com_seed_aleatoria_funcionam_e_variam() {
    let cms_a = CountMinSketch::with_random_seed(64, 4);
    let cms_b = CountMinSketch::with_random_seed(64, 4);
    assert_eq!(cms_a.width(), 64);
    assert_eq!(cms_a.depth(), 4);
    assert!(cms_a.is_empty());
    verifica_invariante(&cms_a);
    verifica_invariante(&cms_b);

    let cms_err = CountMinSketch::with_error_bounds_random_seed(0.01, 0.01);
    assert_eq!(cms_err.width(), (E / 0.01).ceil() as usize);
    assert_eq!(cms_err.depth(), (1.0f64 / 0.01).ln().ceil() as usize);
    verifica_invariante(&cms_err);

    // Múltiplas instâncias devem gerar seeds independentes.
    let mut seeds = std::collections::HashSet::new();
    for _ in 0..8 {
        seeds.insert(CountMinSketch::with_random_seed(16, 2).seed());
    }
    assert!(
        seeds.len() > 1,
        "seeds aleatórias não deveriam ser idênticas"
    );
}

#[test]
fn colisoes_adversariais_com_seed_fixa_e_mitigacao_com_seed_independente() {
    // Com a seed fixa conhecida, um adversário pode encontrar chaves que colidem
    // em todas as linhas com um alvo específico.
    let width = 16;
    let depth = 3;
    let mut cms_fixo = CountMinSketch::new(width, depth);
    let alvo = 0u64;

    let colunas_de = |sketch: &CountMinSketch, item: &u64| -> Vec<usize> {
        let (h1, h2) = sketch.base_hashes(item);
        (0..sketch.depth())
            .map(|row| sketch.column_index(h1, h2, row))
            .collect()
    };

    let colunas_alvo = colunas_de(&cms_fixo, &alvo);
    let mut colisoras = Vec::new();
    for candidato in 1u64..200_000 {
        if colunas_de(&cms_fixo, &candidato) == colunas_alvo {
            colisoras.push(candidato);
            if colisoras.len() == 10 {
                break;
            }
        }
    }
    assert_eq!(
        colisoras.len(),
        10,
        "deveria encontrar 10 chaves colisoras para seed fixa em matriz 16x3"
    );

    // Inserindo apenas as chaves adversariais, a estimativa do alvo ausente é totalmente inflada.
    let mut cms_outra_seed = CountMinSketch::with_seed(width, depth, 0xCAFE_BABE_1234_5678);
    for &chave in &colisoras {
        cms_fixo.add(&chave, 10);
        cms_outra_seed.add(&chave, 10);
    }

    assert_eq!(cms_fixo.estimate(&alvo), 100);
    assert!(
        cms_outra_seed.estimate(&alvo) < 100,
        "seed independente deve mitigar colisões forjadas para a seed padrão"
    );

    // Mesmo após colisões, inserir o alvo nunca provoca subestimativa.
    cms_fixo.add(&alvo, 5);
    cms_outra_seed.add(&alvo, 5);
    assert!(cms_fixo.estimate(&alvo) >= 5);
    assert!(cms_outra_seed.estimate(&alvo) >= 5);
    verifica_invariante(&cms_fixo);
    verifica_invariante(&cms_outra_seed);
}
