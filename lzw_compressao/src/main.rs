use lzw_compressao::lzw::{compress, decompress};
use std::env;
use std::fs;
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
    let compressed_bytes = compressed.len() * 2; // cada u16 ocupa 2 bytes
    let ratio = compressed_bytes as f64 / original_bytes as f64;

    println!("Arquivo: {}", path);
    println!("Original: {} bytes", original_bytes);
    println!("Comprimido: {} bytes ({} códigos)", compressed_bytes, compressed.len());
    println!("Taxa: {:.2}%", ratio * 100.0);
    println!("Tempo compressão: {:?}", comp_time);
    println!("Tempo descompressão: {:?}", decomp_time);
}