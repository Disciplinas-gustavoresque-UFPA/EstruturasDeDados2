use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use estruturas_de_dados_2::searching::kd_tree::{KdTree, Point};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::hint::black_box;
use std::time::Duration;

const SEED_POINTS: u64 = 20260919;
const SEED_QUERIES: u64 = 20261218;
const NUM_QUERIES: usize = 100;

fn generate_random_points_3d(n: usize, seed: u64, upper: f64) -> Vec<Point> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| Point {
            coordinates: vec![
                rng.gen_range(0.0..upper),
                rng.gen_range(0.0..upper),
                rng.gen_range(0.0..upper),
            ],
        })
        .collect()
}

/// Gera pontos estritamente crescentes nos 3 eixos (com pequeno ruído < 0.4),
/// forçando uma árvore completamente degenerada de altura `n` sem manter os pontos colineares.
fn generate_degenerate_points_3d(n: usize, seed: u64) -> Vec<Point> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|i| {
            let base = i as f64;
            Point {
                coordinates: vec![
                    base + rng.gen_range(0.0..0.4),
                    base + rng.gen_range(0.0..0.4),
                    base + rng.gen_range(0.0..0.4),
                ],
            }
        })
        .collect()
}

fn linear_nearest<'a>(points: &'a [Point], target: &Point) -> Option<&'a Point> {
    let mut best: Option<&Point> = None;
    let mut best_dist = f64::INFINITY;
    for p in points {
        let dist = target.squared_distance(p);
        if dist < best_dist {
            best_dist = dist;
            best = Some(p);
        }
    }
    best
}

fn bench_random_scale_vs_linear(c: &mut Criterion) {
    let mut group = c.benchmark_group("kdtree_vs_linear_3d_random");
    group.sample_size(30);
    group.measurement_time(Duration::from_secs(5));
    group.throughput(Throughput::Elements(NUM_QUERIES as u64));

    for &n in &[1_000usize, 10_000, 100_000] {
        let points = generate_random_points_3d(n, SEED_POINTS + n as u64, 1000.0);
        let queries = generate_random_points_3d(NUM_QUERIES, SEED_QUERIES + n as u64, 1000.0);

        let mut tree = KdTree::new(3);
        for p in &points {
            tree.insert(p.clone());
        }

        let avg_visited: f64 = queries
            .iter()
            .map(|q| tree.nearest_with_stats(q).unwrap().1 as f64)
            .sum::<f64>()
            / queries.len() as f64;
        eprintln!(
            "[stats][random][n={n}] média de nós visitados na KD-Tree: {avg_visited:.1} ({:.2}% de n)",
            (avg_visited / n as f64) * 100.0
        );

        group.bench_with_input(BenchmarkId::new("kd_tree_ref", n), &n, |b, _| {
            b.iter(|| {
                for target in &queries {
                    black_box(tree.nearest_ref(black_box(target)));
                }
            });
        });

        group.bench_with_input(BenchmarkId::new("linear_scan_ref", n), &n, |b, _| {
            b.iter(|| {
                for target in &queries {
                    black_box(linear_nearest(black_box(&points), black_box(target)));
                }
            });
        });
    }

    group.finish();
}

fn bench_degenerate_sorted_worst_case(c: &mut Criterion) {
    let mut group = c.benchmark_group("kdtree_vs_linear_3d_degenerate");
    group.sample_size(20);
    group.measurement_time(Duration::from_secs(5));
    group.throughput(Throughput::Elements(NUM_QUERIES as u64));

    for &n in &[1_000usize, 10_000] {
        let points = generate_degenerate_points_3d(n, SEED_POINTS + n as u64);
        // Consultas 3D aleatórias fora da diagonal
        let queries = generate_random_points_3d(NUM_QUERIES, SEED_QUERIES + n as u64, n as f64);

        let mut tree = KdTree::new(3);
        for p in &points {
            tree.insert(p.clone());
        }

        let avg_visited: f64 = queries
            .iter()
            .map(|q| tree.nearest_with_stats(q).unwrap().1 as f64)
            .sum::<f64>()
            / queries.len() as f64;
        eprintln!(
            "[stats][degenerate][n={n}] média de nós visitados na KD-Tree: {avg_visited:.1} ({:.2}% de n)",
            (avg_visited / n as f64) * 100.0
        );

        group.bench_with_input(BenchmarkId::new("kd_tree_degenerate", n), &n, |b, _| {
            b.iter(|| {
                for target in &queries {
                    black_box(tree.nearest_ref(black_box(target)));
                }
            });
        });

        group.bench_with_input(BenchmarkId::new("linear_scan_degenerate", n), &n, |b, _| {
            b.iter(|| {
                for target in &queries {
                    black_box(linear_nearest(black_box(&points), black_box(target)));
                }
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_random_scale_vs_linear,
    bench_degenerate_sorted_worst_case
);
criterion_main!(benches);
