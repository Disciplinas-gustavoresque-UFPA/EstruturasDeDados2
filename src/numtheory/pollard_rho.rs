//! Fatoração de inteiros pelo **algoritmo rho de Pollard** (1975).
//!
//! A ideia é gerar uma sequência `x_{i+1} = (x_i^2 + c) mod n` a partir de uma
//! semente aleatória. Como o conjunto de restos módulo `n` é finito, a sequência
//! acaba entrando em um ciclo. Se o ciclo é visto módulo um fator primo `p | n`,
//! ele fecha muito antes do que módulo `n` (paradoxo do aniversário), e a
//! diferença entre dois elementos da sequência que coincidem módulo `p` revela
//! `p` através de `gcd(|x_i - x_j|, n)`.
//!
//! Para detectar o ciclo sem armazenar a sequência inteira usamos o algoritmo
//! de ciclo de Floyd: a "tartaruga" avança um passo e a "lebre" avança dois.
//!
//! O tempo esperado para encontrar um fator de um número composto ímpar `n` é
//! `O(sqrt(p))`, em que `p` é o menor fator primo de `n`, com espaço `O(1)`.

use super::utils::{gcd, is_prime};
use super::xorshift::Xorshift;

/// Máximo de passos de Floyd por curva `(x0, c)` antes de tentar outra.
const MAX_STEPS_PER_CURVE: u64 = 200_000;
/// Máximo de curvas diferentes testadas antes de desistir.
const MAX_ATTEMPTS: u32 = 32;
/// Quantos passos iniciais de cada curva aparecem no registro detalhado.
const LOG_FIRST_STEPS: u64 = 4;

/// Passo da função polinomial `f(x) = x² + c (mod n)`.
///
/// O quadrado é calculado em `u128` para não estourar quando `n` é grande.
#[inline]
fn f(x: u64, c: u64, n: u64) -> u64 {
    ((x as u128 * x as u128 + c as u128) % n as u128) as u64
}

/// Encontra um fator não trivial de `n` (ou `None` se `n` é primo / não fatorou).
///
/// Sementeia o gerador Xorshift a partir do relógio do sistema. Para repetir um
/// experimento com a mesma semente, use [`pollard_rho_with_rng`].
pub fn pollard_rho(n: u64) -> Option<u64> {
    pollard_rho_with_rng(n, &mut Xorshift::from_time())
}

/// Versão determinística de [`pollard_rho`], com gerador fornecido pelo chamador.
pub fn pollard_rho_with_rng(n: u64, rng: &mut Xorshift) -> Option<u64> {
    pollard_rho_trace(n, rng).0
}

/// Executa o rho de Pollard e devolve o fator junto com um registro passo a passo
/// das curvas `(x0, c)`, dos passos de Floyd e dos `gcd` calculados.
///
/// O registro serve para inspecionar a execução nos testes e em demonstrações.
pub fn pollard_rho_trace(n: u64, rng: &mut Xorshift) -> (Option<u64>, Vec<String>) {
    let mut log = Vec::new();

    if n < 4 {
        log.push(format!("n = {n}: menor que 4, não há fator não trivial"));
        return (None, log);
    }
    if n.is_multiple_of(2) {
        log.push(format!("n = {n}: par, fator imediato 2"));
        return (Some(2), log);
    }
    if n.is_multiple_of(3) {
        log.push(format!("n = {n}: múltiplo de 3, fator imediato 3"));
        return (Some(3), log);
    }
    if is_prime(n) {
        log.push(format!(
            "n = {n}: primo (Miller–Rabin), sem fator não trivial"
        ));
        return (None, log);
    }
    log.push(format!("n = {n}: composto ímpar, iniciando rho de Pollard"));

    for tentativa in 1..=MAX_ATTEMPTS {
        let c = rng.gen_range(1, n - 1);
        let x0 = rng.gen_range(0, n);
        log.push(format!(
            "curva {tentativa}: f(x) = (x² + {c}) mod {n}, x0 = y0 = {x0}"
        ));

        let mut tartaruga = x0;
        let mut lebre = x0;

        for passo in 1..=MAX_STEPS_PER_CURVE {
            tartaruga = f(tartaruga, c, n);
            lebre = f(f(lebre, c, n), c, n);
            let diff = tartaruga.abs_diff(lebre);
            let d = gcd(diff, n);

            if passo <= LOG_FIRST_STEPS || d > 1 {
                log.push(format!(
                    "  passo {passo}: tartaruga = {tartaruga}, lebre = {lebre}, \
                     gcd(|x - y|, {n}) = gcd({diff}, {n}) = {d}"
                ));
            }

            if d == n {
                log.push("  ciclo fechou antes de separar os fatores; tentando outra curva".into());
                break;
            }
            if d > 1 {
                log.push(format!("fator encontrado: {d} (cofator {})", n / d));
                return (Some(d), log);
            }
        }
    }

    log.push(format!(
        "não foi encontrado fator após {MAX_ATTEMPTS} curvas"
    ));
    (None, log)
}

/// Decompõe `n` em todos os seus fatores primos (com repetição), ordenados.
///
/// Usa [`pollard_rho_with_rng`] recursivamente até restarem apenas primos.
/// Para `n <= 1` devolve uma lista vazia.
pub fn factorize(n: u64) -> Vec<u64> {
    let mut fatores = Vec::new();
    fatorar_em(n, &mut Xorshift::from_time(), &mut fatores);
    fatores.sort_unstable();
    fatores
}

fn fatorar_em(n: u64, rng: &mut Xorshift, fatores: &mut Vec<u64>) {
    if n <= 1 {
        return;
    }
    if is_prime(n) {
        fatores.push(n);
        return;
    }
    if let Some(d) = pollard_rho_with_rng(n, rng) {
        fatorar_em(d, rng, fatores);
        fatorar_em(n / d, rng, fatores);
        return;
    }

    // Último recurso se alguma curva atingiu o limite de passos: divisão
    // direta, que garante a correção da fatoração para qualquer u64.
    let mut divisor = 2_u64;
    while (divisor as u128) * (divisor as u128) <= n as u128 {
        if n.is_multiple_of(divisor) {
            fatorar_em(divisor, rng, fatores);
            fatorar_em(n / divisor, rng, fatores);
            return;
        }
        divisor += 1;
    }
    fatores.push(n);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encontra_fator_nao_trivial() {
        let mut rng = Xorshift::new(0x1234_5678_9ABC_DEF0);
        for &n in &[
            15_u64,
            21,
            35,
            91,
            8051,
            10_003 * 10_019,
            1_000_003 * 1_000_033,
        ] {
            let (fator, log) = pollard_rho_trace(n, &mut rng);
            println!("\n--- Pollard Rho: n = {n} ---");
            for linha in &log {
                println!("{linha}");
            }
            let d = fator.unwrap_or_else(|| panic!("falhou em {n}"));
            assert!(
                d > 1 && d < n && n.is_multiple_of(d),
                "{d} não é fator de {n}"
            );
            println!("=> {n} = {d} × {}", n / d);
        }
    }

    #[test]
    fn numeros_primos_e_pequenos_nao_tem_fator() {
        for &n in &[1_u64, 2, 3, 97, 9_007_199_254_740_881] {
            let (fator, log) = pollard_rho_trace(n, &mut Xorshift::new(n.max(1)));
            println!("\n--- Pollard Rho: n = {n} (sem fator esperado) ---");
            for linha in &log {
                println!("{linha}");
            }
            assert_eq!(fator, None, "{n} não tem fator não trivial");
        }
    }

    #[test]
    fn fatoracao_completa() {
        for &n in &[1_u64, 12, 360, 9_699_690, 2_147_483_647 * 3] {
            let fatores = factorize(n);
            println!(
                "\n--- Fatoração completa: {n} = {} ---",
                fatores
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(" × ")
            );
            let produto: u128 = fatores.iter().map(|&f| f as u128).product();
            assert_eq!(produto, n as u128);
            assert!(fatores.iter().all(|&f| is_prime(f)));
        }
        assert_eq!(factorize(12), vec![2, 2, 3]);
        assert_eq!(factorize(360), vec![2, 2, 2, 3, 3, 5]);
        assert_eq!(factorize(9_699_690), vec![2, 3, 5, 7, 11, 13, 17, 19]);
        assert_eq!(factorize(2_147_483_647 * 3), vec![3, 2_147_483_647]);
    }
}
