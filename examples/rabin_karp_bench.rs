use estruturas_de_dados_2::searching::rabin_karp;

fn main() {
    use std::hint::black_box;
    use std::time::Instant;

    fn reference(text: &str, pattern: &str) -> Vec<usize> {
        if pattern.is_empty() {
            return Vec::new();
        }
        text.as_bytes()
            .windows(pattern.len())
            .enumerate()
            .filter_map(|(index, window)| (window == pattern.as_bytes()).then_some(index))
            .collect()
    }

    fn elapsed_ns(search: fn(&str, &str) -> Vec<usize>, text: &str, pattern: &str) -> u128 {
        let start = Instant::now();
        black_box(search(black_box(text), black_box(pattern)));
        start.elapsed().as_nanos()
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let parse = |index: usize, default: usize| -> Result<usize, ()> {
        match args.get(index) {
            Some(value) => value.parse().ok().filter(|&n| n > 0).ok_or(()),
            None => Ok(default),
        }
    };
    let (n, repetitions) = match (parse(0, 100_000), parse(1, 5)) {
        (Ok(n), Ok(repetitions)) if args.len() <= 2 => (n, repetitions),
        _ => {
            eprintln!(
                "Uso: cargo run --release --example rabin_karp_bench -- [bytes > 0] [repeticoes > 0]"
            );
            std::process::exit(2);
        }
    };

    let cases = [
        (
            "prefixo_sem_ocorrencia",
            "a".repeat(n),
            format!("{}b", "a".repeat(127)),
        ),
        ("muitas_ocorrencias", "a".repeat(n), "a".repeat(128)),
        ("utf8", "🦀áab".repeat(n / 8), "áab🦀".to_string()),
    ];
    println!(
        "caso,bytes_texto,bytes_padrao,ocorrencias,repeticoes,rabin_karp_ns_medios,referencia_ns_medios"
    );
    for (name, text, pattern) in cases {
        let expected = reference(&text, &pattern);
        assert_eq!(rabin_karp(&text, &pattern), expected);
        // As entradas e a verificação de correção ficam fora da medição.
        let (mut rk, mut baseline) = (0, 0);
        // Alterna a ordem para reduzir o favorecimento sistemático da segunda busca.
        for repetition in 0..repetitions {
            if repetition.is_multiple_of(2) {
                rk += elapsed_ns(rabin_karp, &text, &pattern);
                baseline += elapsed_ns(reference, &text, &pattern);
            } else {
                baseline += elapsed_ns(reference, &text, &pattern);
                rk += elapsed_ns(rabin_karp, &text, &pattern);
            }
        }
        let rk = rk / repetitions as u128;
        let baseline = baseline / repetitions as u128;
        println!(
            "{name},{},{},{},{repetitions},{rk},{baseline}",
            text.len(),
            pattern.len(),
            expected.len()
        );
    }
}
