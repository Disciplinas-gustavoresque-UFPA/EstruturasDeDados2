use super::{DEFAULT_PRECISION, HyperLogLog, MAX_PRECISION, MIN_PRECISION, MergeError};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;

fn verifica_invariante(hll: &HyperLogLog) {
    let esperado_len = 1usize << hll.precision();
    assert_eq!(hll.registers.len(), esperado_len);
    assert_eq!(hll.register_count(), esperado_len);

    let zeros = hll.registers.iter().filter(|&&r| r == 0).count();
    assert_eq!(hll.zero_registers, zeros);
    assert_eq!(hll.is_empty(), zeros == esperado_len);

    let max_rho = (64 - hll.precision()) + 1;
    assert!(hll.registers.iter().all(|&r| r <= max_rho));
}

#[test]
fn estimador_novo_e_default_estao_vazios() {
    let hll = HyperLogLog::new(10);
    assert_eq!(hll.precision(), 10);
    assert_eq!(hll.register_count(), 1024);
    assert!(hll.is_empty());
    assert_eq!(hll.estimate(), 0.0);
    verifica_invariante(&hll);

    let padrao = HyperLogLog::default();
    assert_eq!(padrao.precision(), DEFAULT_PRECISION);
    assert_eq!(padrao.register_count(), 1usize << DEFAULT_PRECISION);
    assert!(padrao.is_empty());
    assert_eq!(padrao.estimate(), 0.0);
    verifica_invariante(&padrao);
}

#[test]
#[should_panic(expected = "precision")]
fn new_rejeita_precisao_abaixo_do_minimo() {
    let _ = HyperLogLog::new(MIN_PRECISION - 1);
}

#[test]
#[should_panic(expected = "precision")]
fn new_rejeita_precisao_acima_do_maximo() {
    let _ = HyperLogLog::new(MAX_PRECISION + 1);
}

#[test]
fn precisoes_limites_min_e_max_funcionam() {
    let mut min_hll = HyperLogLog::new(MIN_PRECISION);
    assert_eq!(min_hll.register_count(), 16);
    for i in 0..200u32 {
        min_hll.insert(&i);
    }
    assert!(!min_hll.is_empty());
    assert!(min_hll.estimate() > 0.0);
    verifica_invariante(&min_hll);

    let mut max_hll = HyperLogLog::new(MAX_PRECISION);
    assert_eq!(max_hll.register_count(), 1usize << MAX_PRECISION);
    max_hll.insert("unico");
    assert!((max_hll.estimate() - 1.0).abs() < 0.01);
    verifica_invariante(&max_hll);
}

#[test]
fn insercao_de_duplicatas_e_idempotente() {
    let mut hll = HyperLogLog::new(12);
    hll.insert("rust");
    let apos_primeira = hll.clone();

    for _ in 0..10_000 {
        hll.insert("rust");
        hll.insert(&String::from("rust"));
    }

    assert_eq!(hll, apos_primeira);
    assert!(!hll.is_empty());
    assert!((hll.estimate() - 1.0).abs() < 0.05);
    verifica_invariante(&hll);
}

#[test]
fn clear_reinicia_registradores_e_mantem_configuracao() {
    let mut hll = HyperLogLog::with_seed(10, 12_345);
    for i in 0..500u32 {
        hll.insert(&i);
    }
    assert!(!hll.is_empty());
    assert!(hll.estimate() > 100.0);

    hll.clear();
    assert!(hll.is_empty());
    assert_eq!(hll.estimate(), 0.0);
    assert_eq!(hll.precision(), 10);
    assert_eq!(hll.register_count(), 1024);
    assert_eq!(hll.seed(), 12_345);
    verifica_invariante(&hll);
}

#[test]
fn extend_e_tipos_customizados() {
    #[derive(Hash)]
    struct Evento {
        id: u32,
        origem: &'static str,
    }

    let mut hll = HyperLogLog::new(12);
    hll.extend(["a", "b", "c", "a", "b"]);
    assert!(!hll.is_empty());
    assert!((hll.estimate() - 3.0).abs() < 0.5);

    for id in 0..50u32 {
        hll.insert(&Evento { id, origem: "web" });
    }
    assert!((hll.estimate() - 53.0).abs() < 5.0);
    verifica_invariante(&hll);
}

#[test]
fn merge_compativel_equivale_a_uniao_em_fluxo_unico() {
    let mut a = HyperLogLog::new(12);
    let mut b = HyperLogLog::new(12);
    let mut combinado = HyperLogLog::new(12);

    for i in 0..3_000u32 {
        a.insert(&i);
        combinado.insert(&i);
    }
    // Faixa parcialmente sobreposta com `a` (2_000..3_000) e novos itens (3_000..6_000).
    for i in 2_000..6_000u32 {
        b.insert(&i);
        combinado.insert(&i);
    }

    let mut b_copia = b.clone();
    assert_eq!(b_copia.merge(&HyperLogLog::new(12)), Ok(()));
    assert_eq!(b_copia, b);

    assert_eq!(a.merge(&b), Ok(()));
    assert_eq!(a, combinado);
    verifica_invariante(&a);

    let erro_relativo = (a.estimate() - 6_000.0).abs() / 6_000.0;
    assert!(
        erro_relativo < 0.05,
        "erro relativo acima do esperado após merge: {erro_relativo:.4}"
    );
}

#[test]
fn merge_incompativel_retorna_erro_sem_modificar() {
    let mut base = HyperLogLog::with_seed(10, 42);
    base.insert("item");
    let snapshot = base.clone();

    let outra_precisao = HyperLogLog::with_seed(12, 42);
    let err_prec = base.merge(&outra_precisao).unwrap_err();
    assert_eq!(
        err_prec,
        MergeError::PrecisionMismatch {
            expected: 10,
            found: 12,
        }
    );
    assert!(err_prec.to_string().contains("10"));
    assert_eq!(base, snapshot);

    let outra_seed = HyperLogLog::with_seed(10, 99);
    let err_seed = base.merge(&outra_seed).unwrap_err();
    assert_eq!(
        err_seed,
        MergeError::SeedMismatch {
            expected: 42,
            found: 99,
        }
    );
    assert!(err_seed.to_string().contains("seeds"));
    assert_eq!(base, snapshot);
}

#[test]
fn baixa_cardinalidade_usa_linear_counting_com_boa_precisao() {
    for &n in &[1usize, 10, 100, 1_000] {
        let mut hll = HyperLogLog::new(14);
        for i in 0..n {
            hll.insert(&i);
        }
        verifica_invariante(&hll);

        let est = hll.estimate();
        let erro_relativo = (est - n as f64).abs() / n as f64;
        assert!(
            erro_relativo < 0.05,
            "n={n}: estimado={est:.2}, erro_relativo={erro_relativo:.4}"
        );
    }
}

#[test]
fn precisao_em_multiplas_escalas_com_precisao_padrao() {
    let mut hll = HyperLogLog::default();

    for &(alvo, tolerancia) in &[(5_000u64, 0.04), (25_000, 0.04), (100_000, 0.04)] {
        let inicio = match alvo {
            5_000 => 0,
            25_000 => 5_000,
            _ => 25_000,
        };
        for i in inicio..alvo {
            hll.insert(&i);
        }
        verifica_invariante(&hll);

        let est = hll.estimate();
        let erro_relativo = (est - alvo as f64).abs() / alvo as f64;
        assert!(
            erro_relativo < tolerancia,
            "alvo={alvo}: estimado={est:.2}, erro_relativo={erro_relativo:.4}"
        );
    }
}

#[test]
fn maior_precisao_reduz_erro_medio() {
    let n = 20_000u64;
    let seeds = [1u64, 2, 3, 4, 5, 6, 7, 8];

    let erro_medio = |precision: u8| -> f64 {
        let soma: f64 = seeds
            .iter()
            .map(|&seed| {
                let mut hll = HyperLogLog::with_seed(precision, seed);
                for i in 0..n {
                    hll.insert(&i);
                }
                (hll.estimate() - n as f64).abs() / n as f64
            })
            .sum();
        soma / seeds.len() as f64
    };

    let erro_p6 = erro_medio(6);
    let erro_p12 = erro_medio(12);
    assert!(
        erro_p12 < erro_p6,
        "esperado erro menor para p=12 ({erro_p12:.4}) do que p=6 ({erro_p6:.4})"
    );
    assert!(
        erro_p12 < 0.03,
        "erro médio para p=12 acima do esperado: {erro_p12:.4}"
    );
}

#[test]
fn estresse_fluxo_com_repeticoes_e_merge_de_particoes() {
    let mut rng = StdRng::seed_from_u64(0x2026_4110);
    let mut unico = HyperLogLog::new(14);
    let mut particoes = [
        HyperLogLog::new(14),
        HyperLogLog::new(14),
        HyperLogLog::new(14),
        HyperLogLog::new(14),
    ];
    let mut exato: HashSet<u32> = HashSet::new();

    for idx in 0..50_000usize {
        let valor = rng.gen_range(0..15_000u32);
        unico.insert(&valor);
        particoes[idx % particoes.len()].insert(&valor);
        exato.insert(valor);
    }

    let mut mesclado = HyperLogLog::new(14);
    for particao in &particoes {
        assert_eq!(mesclado.merge(particao), Ok(()));
    }

    assert_eq!(mesclado, unico);
    verifica_invariante(&mesclado);

    let real = exato.len() as f64;
    let erro_relativo = (mesclado.estimate() - real).abs() / real;
    assert!(
        erro_relativo < 0.03,
        "real={real}, estimado={:.2}, erro_relativo={erro_relativo:.4}",
        mesclado.estimate()
    );
}
