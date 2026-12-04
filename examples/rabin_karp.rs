use estruturas_de_dados_2::searching::rabin_karp;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (text, pattern) = match args.as_slice() {
        [] => ("banana", "ana"),
        [text, pattern] => (text.as_str(), pattern.as_str()),
        _ => {
            eprintln!("Uso: cargo run --example rabin_karp -- \"texto\" \"padrao\"");
            std::process::exit(2);
        }
    };
    println!("Texto: {text:?}");
    println!("Padrao: {pattern:?}");
    println!("Posicoes em bytes: {:?}", rabin_karp(text, pattern));
}
