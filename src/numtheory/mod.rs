//! Algoritmos de teoria dos números: gerador pseudoaleatório Xorshift,
//! fatoração rho de Pollard e redução clássica (ingênua) do algoritmo de Shor.
//!
//! | Módulo | Conteúdo |
//! | --- | --- |
//! | [`xorshift`] | PRNG Xorshift64 sem dependências externas |
//! | [`pollard_rho`] | busca de fatores com ciclo de Floyd e fatoração completa |
//! | [`shor`] | redução clássica de Shor com busca de ordem por força bruta |
//!
//! Todos os cálculos modulares usam `u128` nas multiplicações intermediárias,
//! o que permite trabalhar com números próximos de `u64::MAX` sem estouro.

pub mod pollard_rho;
pub mod shor;
mod utils;
pub mod xorshift;

pub use pollard_rho::{factorize, pollard_rho};
pub use shor::{ShorError, shor};
pub use xorshift::{Xorshift, rng_xorshift};

#[cfg(test)]
mod testes_interativos {
    use super::*;
    use std::io::{self, BufRead, Write};

    /// Lê uma linha do teclado; se não houver entrada (EOF, como no CI),
    /// usa o valor padrão para não travar a suíte de testes.
    fn perguntar(reader: &mut impl BufRead, pergunta: &str, padrao: &str) -> String {
        print!("{pergunta} [padrão: {padrao}]: ");
        io::stdout().flush().expect("falha ao exibir o prompt");
        let mut linha = String::new();
        match reader.read_line(&mut linha) {
            Ok(0) => {
                println!("(sem entrada; usando {padrao})");
                padrao.to_string()
            }
            Ok(_) => {
                let resposta = linha.trim().to_string();
                if resposta.is_empty() {
                    println!("(linha vazia; usando {padrao})");
                    padrao.to_string()
                } else {
                    resposta
                }
            }
            Err(erro) => {
                println!("(erro ao ler: {erro}; usando {padrao})");
                padrao.to_string()
            }
        }
    }

    fn parse_ou_padrao<T: std::str::FromStr>(texto: &str, padrao: T) -> T {
        match texto.parse::<T>() {
            Ok(valor) => valor,
            Err(_) => {
                println!("  entrada '{texto}' inválida; usando o valor padrão");
                padrao
            }
        }
    }

    /// Um único teste lê o stdin sequencialmente, evitando que testes paralelos
    /// disputem a mesma entrada. Execute com `cargo test numtheory -- --nocapture`
    /// para responder às perguntas e ver o passo a passo de cada algoritmo.
    #[test]
    fn casos_com_entrada_pelo_teclado() {
        let stdin = io::stdin();
        let mut reader = stdin.lock();

        println!("\n=== Teste interativo: Xorshift64 ===");
        let seed = parse_ou_padrao(&perguntar(&mut reader, "Semente (u64)", "42"), 42_u64);
        let quantidade = parse_ou_padrao(
            &perguntar(&mut reader, "Quantidade de números (1..=20)", "8"),
            8_usize,
        )
        .clamp(1, 20);
        let mut rng = Xorshift::new(seed);
        println!("Gerando {quantidade} números com semente {seed}:");
        let mut sequencia = Vec::new();
        for i in 1..=quantidade {
            let valor = rng.next_u64();
            println!("  {i:2}: {valor}");
            sequencia.push(valor);
        }
        assert_eq!(sequencia.len(), quantidade);
        let mut repeticao = Xorshift::new(seed);
        assert!(sequencia.iter().all(|&v| v == repeticao.next_u64()));

        println!("\n=== Teste interativo: Pollard Rho ===");
        let texto_rho = perguntar(&mut reader, "Inteiro composto para fatorar", "8051");
        let n_rho = parse_ou_padrao(&texto_rho, 8051_u64);
        let (fator, log) = pollard_rho::pollard_rho_trace(n_rho, &mut Xorshift::from_time());
        for linha in &log {
            println!("{linha}");
        }
        if let Some(d) = fator {
            assert!(d > 1 && d < n_rho && n_rho.is_multiple_of(d));
            println!("=> {n_rho} = {d} × {}", n_rho / d);
            let fatores = pollard_rho::factorize(n_rho);
            println!("Fatoração prima completa: {fatores:?}");
            let produto: u128 = fatores.iter().map(|&f| f as u128).product();
            assert_eq!(produto, n_rho as u128);
        } else {
            println!("=> nenhum fator encontrado (número primo ou limite atingido)");
            assert!(n_rho < 4 || utils::is_prime(n_rho));
        }

        println!("\n=== Teste interativo: Shor ingênuo ===");
        let texto_shor = perguntar(&mut reader, "Inteiro ímpar composto (ex.: 3233)", "3233");
        let n_shor = parse_ou_padrao(&texto_shor, 3233_u64);
        let (resultado, log) = shor::shor_trace(n_shor, &mut Xorshift::from_time());
        for linha in &log {
            println!("{linha}");
        }
        match resultado {
            Ok([p, q]) => {
                assert!(p > 1 && q > 1 && p * q == n_shor);
                println!("=> {n_shor} = {p} × {q}");
            }
            Err(erro) => println!("=> não foi possível fatorar: {erro}"),
        }
    }
}
