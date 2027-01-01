//! Compara BFPRT, seleção padrão e ordenação completa no mesmo conjunto de dados.
//! As cópias de entrada são preparadas fora da região cronometrada.
use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use estruturas_de_dados2::searching::quickselect;
use std::hint::black_box;
use std::time::Duration;

type Selection = fn(&mut [i64], usize) -> i64;
const SEED: u64 = 0x2026_1231;

fn bfprt(values: &mut [i64], k: usize) -> i64 {
    quickselect(values, k).expect("k válido")
}
fn standard_selection(values: &mut [i64], k: usize) -> i64 {
    *values.select_nth_unstable(k).1
}
fn full_sort(values: &mut [i64], k: usize) -> i64 {
    values.sort_unstable();
    values[k]
}

fn input(n: usize, shape: &str) -> Vec<i64> {
    let mut seed = SEED;
    (0..n)
        .map(|i| match shape {
            "crescente" => i as i64,
            "decrescente" => (n - i) as i64,
            "repetido" => (i % 8) as i64,
            _ => {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (seed >> 32) as i64
            }
        })
        .collect()
}

fn selection_benchmark(c: &mut Criterion) {
    let methods: [(&str, Selection); 3] = [
        ("bfprt", bfprt),
        ("std_select", standard_selection),
        ("std_sort", full_sort),
    ];
    let mut group = c.benchmark_group("selecao_k");
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(200));
    group.measurement_time(Duration::from_millis(500));
    for n in [1024, 16_384] {
        group.throughput(Throughput::Elements(n as u64));
        for shape in ["aleatorio", "crescente", "decrescente", "repetido"] {
            let original = input(n, shape);
            let mut sorted = original.clone();
            sorted.sort_unstable();
            for k in [0, n / 2, n - 1] {
                for &(name, select) in &methods {
                    // Confere valor e partição antes da medição.
                    let mut check = original.clone();
                    assert_eq!(select(&mut check, k), sorted[k]);
                    assert!(check[..k].iter().all(|&v| v <= check[k]));
                    assert!(check[k + 1..].iter().all(|&v| v >= check[k]));
                    group.bench_function(
                        BenchmarkId::new(format!("{name}/{shape}/k={k}"), n),
                        |b| {
                            b.iter_batched_ref(
                                || original.clone(),
                                |values| {
                                    black_box(select(
                                        black_box(values.as_mut_slice()),
                                        black_box(k),
                                    ))
                                },
                                BatchSize::LargeInput,
                            );
                        },
                    );
                }
            }
        }
    }
    group.finish();
}

criterion_group!(benches, selection_benchmark);
criterion_main!(benches);
