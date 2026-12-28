use lzw_compressao::lzw::{compress, decompress};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Uso: {} <caminho_do_arquivo>", args[0]);
        std::process::exit(1);
    }

    let path = &args[1];
    let data = fs::read(path).expect("Erro ao ler o arquivo");

    let t0 = Instant::now();
    let compressed = compress(&data);
    let comp_time = t0.elapsed();

    let t1 = Instant::now();
    let decompressed = decompress(&compressed).expect("Erro ao descomprimir");
    let decomp_time = t1.elapsed();

    assert_eq!(data, decompressed, "Falha: dados descomprimidos diferem do original!");

    let original_bytes = data.len();
    let compressed_bytes = compressed.len() * 2;
    let ratio = if original_bytes > 0 {
        compressed_bytes as f64 / original_bytes as f64
    } else {
        0.0
    };

    println!("Arquivo: {}", path);
    println!("Original: {} bytes", original_bytes);
    println!("Comprimido: {} bytes ({} códigos)", compressed_bytes, compressed.len());
    println!("Taxa: {:.2}%", ratio * 100.0);
    println!("Tempo compressão: {:?}", comp_time);
    println!("Tempo descompressão: {:?}", decomp_time);

    // Salva métricas em benchmarks/resultados.csv
    let csv_path = "benchmarks/resultados.csv";
    if let Some(parent) = Path::new(csv_path).parent() {
        fs::create_dir_all(parent).ok();
    }

    let file_exists = Path::new(csv_path).exists();
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(csv_path)
        .expect("Erro ao abrir CSV");

    if !file_exists {
        writeln!(
            file,
            "arquivo,original_bytes,comprimido_bytes,codigos,taxa_pct,tempo_comp_us,tempo_decomp_us"
        )
        .expect("Erro ao escrever cabeçalho no CSV");
    }

    writeln!(
        file,
        "{},{},{},{},{:.2},{},{}",
        path,
        original_bytes,
        compressed_bytes,
        compressed.len(),
        ratio * 100.0,
        comp_time.as_micros(),
        decomp_time.as_micros()
    )
    .expect("Erro ao escrever linha no CSV");
}