//! Benchmark empírico comparando os algoritmos Naive e KMP usando `std::time::Instant`.
//!
//! Executa cenários controlados (pior caso repetitivo, ocorrências sobrepostas e
//! texto pseudoaleatório em alfabeto de DNA) e exporta os resultados em CSV e
//! gráficos vetoriais SVG utilizando apenas a biblioteca padrão (`std`).

use std::fs::{self, File};
use std::hint::black_box;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{kmp_search, naive_search};

/// Diretório padrão onde os arquivos CSV e SVG do benchmark são salvos.
pub const DEFAULT_OUTPUT_DIR: &str = "src/searching/string_matching/benchmarking";

/// Resultado consolidado de um algoritmo em um cenário específico.
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub scenario: String,
    pub algorithm: String,
    pub text_len: usize,
    pub pattern_len: usize,
    pub matches: usize,
    pub runs: usize,
    pub mean_us: f64,
    pub median_us: f64,
    pub min_us: f64,
}

/// Gerador pseudoaleatório determinístico (Xorshift64) para evitar dependências externas.
struct Xorshift64(u64);

impl Xorshift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Gera texto de pior caso para o algoritmo Ingênuo: `"AAA...A"` com padrão `"AAA...AB"`.
pub fn generate_worst_case_repetitive(n: usize, m: usize) -> (String, String) {
    let text = "A".repeat(n);
    let mut pattern = "A".repeat(m.saturating_sub(1));
    if m > 0 {
        pattern.push('B');
    }
    (text, pattern)
}

/// Gera texto com alta densidade de ocorrências sobrepostas: `"ABAB..."` e padrão `"ABAB..."`.
pub fn generate_overlapping_case(n: usize, m: usize) -> (String, String) {
    let text: String = "AB".chars().cycle().take(n).collect();
    let pattern: String = "AB".chars().cycle().take(m).collect();
    (text, pattern)
}

/// Gera texto e padrão pseudoaleatórios em alfabeto reduzido (DNA: A, C, G, T).
pub fn generate_random_dna(n: usize, m: usize, seed: u64) -> (String, String) {
    const ALPHABET: [u8; 4] = [b'A', b'C', b'G', b'T'];
    let mut rng = Xorshift64(seed);

    let mut text = String::with_capacity(n);
    for _ in 0..n {
        text.push(ALPHABET[(rng.next() % 4) as usize] as char);
    }

    let mut pattern = String::with_capacity(m);
    for _ in 0..m {
        pattern.push(ALPHABET[(rng.next() % 4) as usize] as char);
    }

    (text, pattern)
}

/// Mede o tempo de execução de uma função de busca com aquecimento (warm-up)
/// e `runs` repetições, retornando estatísticas em microssegundos.
pub fn measure_algorithm<F>(
    scenario: &str,
    algorithm: &str,
    text: &str,
    pattern: &str,
    runs: usize,
    search_fn: F,
) -> BenchmarkResult
where
    F: Fn(&str, &str) -> Vec<usize>,
{
    assert!(runs > 0, "runs deve ser maior que zero");

    // Warm-up para aquecer caches antes da medição
    let warmup_res = search_fn(black_box(text), black_box(pattern));
    let matches = black_box(warmup_res).len();

    let mut durations_us = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let res = search_fn(black_box(text), black_box(pattern));
        let elapsed = start.elapsed();
        black_box(res);
        durations_us.push(elapsed.as_secs_f64() * 1_000_000.0);
    }

    durations_us.sort_by(|a, b| a.total_cmp(b));

    let sum: f64 = durations_us.iter().sum();
    let mean_us = sum / runs as f64;
    let min_us = durations_us[0];
    let median_us = if runs % 2 == 1 {
        durations_us[runs / 2]
    } else {
        (durations_us[runs / 2 - 1] + durations_us[runs / 2]) / 2.0
    };

    BenchmarkResult {
        scenario: scenario.to_string(),
        algorithm: algorithm.to_string(),
        text_len: text.len(),
        pattern_len: pattern.len(),
        matches,
        runs,
        mean_us,
        median_us,
        min_us,
    }
}

/// Executa a bateria padrão comparando Naive e KMP nos 3 cenários.
pub fn run_default_benchmarks(sizes: &[usize], runs: usize) -> Vec<BenchmarkResult> {
    let mut results = Vec::new();

    for &n in sizes {
        // 1. Pior caso repetitivo (m = 500 ou n/4 para entradas pequenas)
        let m_worst = 500.min((n / 4).max(2));
        let (text, pattern) = generate_worst_case_repetitive(n, m_worst);
        let r_naive = measure_algorithm(
            "worst_case_repetitive",
            "naive",
            &text,
            &pattern,
            runs,
            naive_search,
        );
        let r_kmp = measure_algorithm(
            "worst_case_repetitive",
            "kmp",
            &text,
            &pattern,
            runs,
            kmp_search,
        );
        assert_eq!(
            r_naive.matches, r_kmp.matches,
            "Divergência em worst_case_repetitive"
        );
        results.push(r_naive);
        results.push(r_kmp);

        // 2. Ocorrências sobrepostas (m = 50 ou n/4)
        let m_overlap = 50.min((n / 4).max(2));
        let (text, pattern) = generate_overlapping_case(n, m_overlap);
        let r_naive =
            measure_algorithm("overlapping", "naive", &text, &pattern, runs, naive_search);
        let r_kmp = measure_algorithm("overlapping", "kmp", &text, &pattern, runs, kmp_search);
        assert_eq!(r_naive.matches, r_kmp.matches, "Divergência em overlapping");
        results.push(r_naive);
        results.push(r_kmp);

        // 3. Texto pseudoaleatório em alfabeto de DNA (m = 16 ou n/4)
        let m_dna = 16.min((n / 4).max(2));
        let (text, pattern) = generate_random_dna(n, m_dna, 0x2545_F491_4F6C_DD1D ^ n as u64);
        let r_naive = measure_algorithm("random_dna", "naive", &text, &pattern, runs, naive_search);
        let r_kmp = measure_algorithm("random_dna", "kmp", &text, &pattern, runs, kmp_search);
        assert_eq!(r_naive.matches, r_kmp.matches, "Divergência em random_dna");
        results.push(r_naive);
        results.push(r_kmp);
    }

    results
}

/// Formata os resultados em texto CSV com cabeçalho.
pub fn results_to_csv_string(results: &[BenchmarkResult]) -> String {
    let mut csv = String::from("scenario,algorithm,n,m,matches,runs,mean_us,median_us,min_us\n");
    for r in results {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{:.3},{:.3},{:.3}\n",
            r.scenario,
            r.algorithm,
            r.text_len,
            r.pattern_len,
            r.matches,
            r.runs,
            r.mean_us,
            r.median_us,
            r.min_us
        ));
    }
    csv
}

fn ensure_parent_dir(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// Exporta os resultados do benchmark para um arquivo CSV, criando diretórios se necessário.
pub fn export_csv<P: AsRef<Path>>(results: &[BenchmarkResult], path: P) -> io::Result<()> {
    let path_ref = path.as_ref();
    ensure_parent_dir(path_ref)?;
    let file = File::create(path_ref)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(results_to_csv_string(results).as_bytes())?;
    writer.flush()
}

fn scenario_title(scenario: &str) -> &str {
    match scenario {
        "worst_case_repetitive" => "Pior Caso Repetitivo (A...A vs A...AB)",
        "overlapping" => "Ocorrencias Sobrepostas (ABAB...)",
        "random_dna" => "Texto Pseudoaleatorio (Alfabeto DNA)",
        other => other,
    }
}

fn format_n(n: usize) -> String {
    if n >= 1_000 && n % 1_000 == 0 {
        format!("{}k", n / 1_000)
    } else {
        n.to_string()
    }
}

fn format_us(us: f64) -> String {
    if us >= 100.0 {
        format!("{us:.0}")
    } else if us >= 10.0 {
        format!("{us:.1}")
    } else {
        format!("{us:.2}")
    }
}

/// Gera um gráfico vetorial SVG nativo (XML) comparando Naive e KMP em um cenário.
pub fn scenario_to_svg_string(results: &[BenchmarkResult], scenario: &str) -> String {
    let width = 820.0_f64;
    let height = 480.0_f64;
    let left = 88.0_f64;
    let right = 42.0_f64;
    let top = 74.0_f64;
    let bottom = 72.0_f64;
    let plot_w = width - left - right;
    let plot_h = height - top - bottom;

    let mut naive_pts: Vec<&BenchmarkResult> = results
        .iter()
        .filter(|r| r.scenario == scenario && r.algorithm == "naive")
        .collect();
    naive_pts.sort_by_key(|r| r.text_len);

    let mut kmp_pts: Vec<&BenchmarkResult> = results
        .iter()
        .filter(|r| r.scenario == scenario && r.algorithm == "kmp")
        .collect();
    kmp_pts.sort_by_key(|r| r.text_len);

    let all_pts: Vec<&BenchmarkResult> = naive_pts.iter().chain(kmp_pts.iter()).copied().collect();

    let min_n = all_pts.iter().map(|r| r.text_len).min().unwrap_or(0);
    let max_n = all_pts.iter().map(|r| r.text_len).max().unwrap_or(1);
    let raw_max_y = all_pts.iter().map(|r| r.median_us).fold(0.0_f64, f64::max);
    let max_y = if raw_max_y > 0.0 {
        raw_max_y * 1.12
    } else {
        1.0
    };

    let map_x = |n: usize| -> f64 {
        if max_n == min_n {
            left + plot_w / 2.0
        } else {
            left + ((n - min_n) as f64 / (max_n - min_n) as f64) * plot_w
        }
    };
    let map_y = |us: f64| -> f64 { top + plot_h - (us / max_y) * plot_h };

    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"##
    ));
    svg.push('\n');

    // Fundo branco
    svg.push_str(&format!(
        r##"  <rect x="0" y="0" width="{width}" height="{height}" fill="#ffffff" />"##
    ));
    svg.push('\n');

    // Título e subtítulo com atributos explícitos para renderização universal
    svg.push_str(&format!(
        r##"  <text x="{left}" y="28" font-family="sans-serif" font-size="16" font-weight="bold" fill="#111827">String Matching: Naive vs KMP — {}</text>"##,
        scenario_title(scenario)
    ));
    svg.push('\n');
    svg.push_str(&format!(
        r##"  <text x="{left}" y="50" font-family="sans-serif" font-size="12" fill="#4b5563">Tempo mediano de execucao (&#181;s) por tamanho do texto (n)</text>"##
    ));
    svg.push('\n');

    // Legenda alinhada à direita na linha do subtítulo
    let leg_x = width - right - 175.0;
    svg.push_str(&format!(
        r##"  <line x1="{leg_x}" y1="46" x2="{}" y2="46" stroke="#dc2626" stroke-width="3" />"##,
        leg_x + 22.0
    ));
    svg.push_str(&format!(
        r##"  <circle cx="{}" cy="46" r="4" fill="#dc2626" />"##,
        leg_x + 11.0
    ));
    svg.push_str(&format!(
        r##"  <text x="{}" y="50" font-family="sans-serif" font-size="12" font-weight="bold" fill="#1f2937">Naive</text>"##,
        leg_x + 28.0
    ));

    let leg_kmp_x = leg_x + 90.0;
    svg.push_str(&format!(
        r##"  <line x1="{leg_kmp_x}" y1="46" x2="{}" y2="46" stroke="#2563eb" stroke-width="3" />"##,
        leg_kmp_x + 22.0
    ));
    svg.push_str(&format!(
        r##"  <circle cx="{}" cy="46" r="4" fill="#2563eb" />"##,
        leg_kmp_x + 11.0
    ));
    svg.push_str(&format!(
        r##"  <text x="{}" y="50" font-family="sans-serif" font-size="12" font-weight="bold" fill="#1f2937">KMP</text>"##,
        leg_kmp_x + 28.0
    ));
    svg.push('\n');

    // Grade horizontal e ticks do eixo Y (5 divisões)
    let y_steps = 5;
    for i in 0..=y_steps {
        let frac = i as f64 / y_steps as f64;
        let val = max_y * frac;
        let y = top + plot_h - frac * plot_h;
        svg.push_str(&format!(
            r##"  <line x1="{left}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="#e5e7eb" stroke-width="1" />"##,
            left + plot_w
        ));
        svg.push_str(&format!(
            r##"  <text x="{:.1}" y="{:.1}" text-anchor="end" font-family="monospace" font-size="11" fill="#4b5563">{}</text>"##,
            left - 8.0,
            y + 4.0,
            format_us(val)
        ));
        svg.push('\n');
    }

    // Eixos principais X e Y
    let axis_bottom = top + plot_h;
    let axis_right = left + plot_w;
    svg.push_str(&format!(
        r##"  <line x1="{left}" y1="{top}" x2="{left}" y2="{axis_bottom}" stroke="#374151" stroke-width="1.5" />"##
    ));
    svg.push_str(&format!(
        r##"  <line x1="{left}" y1="{axis_bottom}" x2="{axis_right}" y2="{axis_bottom}" stroke="#374151" stroke-width="1.5" />"##
    ));
    svg.push('\n');

    // Ticks do eixo X (tamanhos n únicos)
    let mut unique_ns: Vec<usize> = all_pts.iter().map(|r| r.text_len).collect();
    unique_ns.sort_unstable();
    unique_ns.dedup();

    for n in unique_ns {
        let x = map_x(n);
        svg.push_str(&format!(
            r##"  <line x1="{x:.1}" y1="{axis_bottom}" x2="{x:.1}" y2="{:.1}" stroke="#374151" stroke-width="1" />"##,
            axis_bottom + 5.0
        ));
        svg.push_str(&format!(
            r##"  <text x="{x:.1}" y="{:.1}" text-anchor="middle" font-family="monospace" font-size="11" fill="#4b5563">{}</text>"##,
            axis_bottom + 20.0,
            format_n(n)
        ));
        svg.push('\n');
    }

    // Rótulos dos eixos
    svg.push_str(&format!(
        r##"  <text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="sans-serif" font-size="12" font-weight="bold" fill="#374151">Tamanho do texto (n)</text>"##,
        left + plot_w / 2.0,
        height - 16.0
    ));
    let y_label_x = 22.0;
    let y_label_y = top + plot_h / 2.0;
    svg.push_str(&format!(
        r##"  <text x="{y_label_x}" y="{y_label_y:.1}" text-anchor="middle" transform="rotate(-90 {y_label_x} {y_label_y:.1})" font-family="sans-serif" font-size="12" font-weight="bold" fill="#374151">Tempo mediano (&#181;s)</text>"##
    ));
    svg.push('\n');

    // Função auxiliar para desenhar polyline e pontos de cada série
    let draw_series = |svg: &mut String, pts: &[&BenchmarkResult], color: &str, label: &str| {
        if pts.is_empty() {
            return;
        }
        let coords: Vec<String> = pts
            .iter()
            .map(|r| format!("{:.1},{:.1}", map_x(r.text_len), map_y(r.median_us)))
            .collect();

        svg.push_str(&format!(
            r##"  <polyline fill="none" stroke="{color}" stroke-width="2.5" points="{}" />"##,
            coords.join(" ")
        ));
        svg.push('\n');

        for r in pts {
            let cx = map_x(r.text_len);
            let cy = map_y(r.median_us);
            svg.push_str(&format!(
                r##"  <circle cx="{cx:.1}" cy="{cy:.1}" r="4.5" fill="{color}"><title>{label}: n={}, m={}, mediana={:.3} us</title></circle>"##,
                r.text_len, r.pattern_len, r.median_us
            ));
            svg.push('\n');
        }
    };

    draw_series(&mut svg, &naive_pts, "#dc2626", "Naive");
    draw_series(&mut svg, &kmp_pts, "#2563eb", "KMP");

    svg.push_str("</svg>\n");
    svg
}

/// Exporta o gráfico SVG de um cenário específico, criando diretórios se necessário.
pub fn export_svg<P: AsRef<Path>>(
    results: &[BenchmarkResult],
    scenario: &str,
    path: P,
) -> io::Result<()> {
    let path_ref = path.as_ref();
    ensure_parent_dir(path_ref)?;
    let file = File::create(path_ref)?;
    let mut writer = BufWriter::new(file);
    writer.write_all(scenario_to_svg_string(results, scenario).as_bytes())?;
    writer.flush()
}

/// Exporta um arquivo SVG (`benchmark_<scenario>.svg`) para cada cenário presente em `results`.
pub fn export_all_svgs<P: AsRef<Path>>(
    results: &[BenchmarkResult],
    output_dir: P,
) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(output_dir.as_ref())?;

    let mut scenarios: Vec<&str> = results.iter().map(|r| r.scenario.as_str()).collect();
    scenarios.sort_unstable();
    scenarios.dedup();

    let mut generated = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        let filename = format!("benchmark_{scenario}.svg");
        let full_path = output_dir.as_ref().join(filename);
        export_svg(results, scenario, &full_path)?;
        generated.push(full_path);
    }

    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_benchmark_smoke_and_csv_format() {
        let results = run_default_benchmarks(&[100], 2);
        // 3 cenários x 2 algoritmos = 6 linhas de dados
        assert_eq!(results.len(), 6);

        let csv = results_to_csv_string(&results);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "scenario,algorithm,n,m,matches,runs,mean_us,median_us,min_us"
        );
        assert_eq!(lines.len(), 7);
    }

    #[test]
    fn test_export_csv_to_temp_file() {
        let results = run_default_benchmarks(&[64], 2);
        let path = std::env::temp_dir().join("string_matching_benchmark_test.csv");

        export_csv(&results, &path).expect("Falha ao exportar CSV temporário");
        let content = std::fs::read_to_string(&path).expect("Falha ao ler CSV temporário");
        let _ = std::fs::remove_file(&path);

        assert!(
            content.starts_with("scenario,algorithm,n,m,matches,runs,mean_us,median_us,min_us\n")
        );
        assert_eq!(content.lines().count(), 7);
    }

    #[test]
    fn test_svg_generation_and_export() {
        let results = run_default_benchmarks(&[64, 128], 2);
        let svg = scenario_to_svg_string(&results, "worst_case_repetitive");

        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>\n"));
        assert!(svg.contains("<polyline"));
        assert!(svg.contains("<text "));
        assert!(svg.contains("Naive"));
        assert!(svg.contains("KMP"));

        let tmp_dir = std::env::temp_dir().join("string_matching_svg_test");
        let files = export_all_svgs(&results, &tmp_dir).expect("Falha ao exportar SVGs");
        assert_eq!(files.len(), 3);

        for f in &files {
            let content = std::fs::read_to_string(f).expect("Falha ao ler SVG gerado");
            assert!(content.contains("</svg>"));
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_dir(&tmp_dir);
    }

    /// Executa a bateria completa em modo `--release` e salva o CSV e os 3 SVGs
    /// dentro de `src/searching/string_matching/benchmarking/`.
    ///
    /// Comando para executar:
    /// `cargo test --release run_full_benchmark -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn run_full_benchmark() {
        let sizes = [1_000, 5_000, 10_000, 25_000, 50_000];
        let runs = 10;
        let output_dir = Path::new(DEFAULT_OUTPUT_DIR);
        let csv_path = output_dir.join("string_matching_benchmark.csv");

        let results = run_default_benchmarks(&sizes, runs);
        export_csv(&results, &csv_path).expect("Falha ao salvar string_matching_benchmark.csv");
        let svg_paths =
            export_all_svgs(&results, output_dir).expect("Falha ao salvar gráficos SVG");

        println!("\nBenchmark concluído!");
        println!("- CSV: {}", csv_path.display());
        for p in &svg_paths {
            println!("- SVG: {}", p.display());
        }
        println!("\n{}", results_to_csv_string(&results));
    }
}
