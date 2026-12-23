//! **Versão ingênua (redução clássica) do algoritmo de Shor** para fatorar `n`.
//!
//! O algoritmo quântico de Shor reduz a fatoração de um inteiro `n` a dois
//! passos: um clássico e um quântico. A redução clássica (veja a seção
//! *Classical reduction* da Wikipedia) funciona assim:
//!
//! 1. Escolhe um inteiro aleatório `a` em `[2, n - 1]`.
//! 2. Calcula `g = gcd(a, n)`. Se `1 < g < n`, já encontrou um fator.
//! 3. Caso contrário, `a` e `n` são coprimos: encontra a **ordem** `r` de `a`
//!    módulo `n`, isto é, o menor `r > 0` tal que `a^r ≡ 1 (mod n)`.
//!    É nesse passo que a versão quântica usa a transformada quântica de
//!    Fourier; aqui ele é feito de forma **ingênua**, multiplicando `a`
//!    repetidamente até voltar a `1`.
//! 4. Se `r` é ímpar ou `a^(r/2) ≡ -1 (mod n)`, a tentativa falha e sorteia-se
//!    outro `a`.
//! 5. Caso contrário, `a^(r/2)` é uma raiz quadrada não trivial de `1` módulo
//!    `n`, então `gcd(a^(r/2) ± 1, n)` fornece um fator não trivial de `n`.
//!
//! Sem a aceleração quântica, encontrar `r` por força bruta custa `O(r)` (até
//! `O(n)` no pior caso), o que torna o método impraticável para números grandes:
//! ele serve para demonstrar a redução matemática, não como fatorador eficiente.

use std::fmt;

use super::utils::{gcd, is_prime, mod_pow};
use super::xorshift::Xorshift;

/// Limite de multiplicações na busca ingênua pela ordem de `a` módulo `n`.
const MAX_ORDER_STEPS: u64 = 1_000_000;
/// Número máximo de bases `a` sorteadas antes de desistir.
const MAX_ATTEMPTS: u32 = 64;

/// Motivo pelo qual a fatoração não pôde ser concluída.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShorError {
    /// `n < 2` não tem fatoração não trivial.
    InvalidInput,
    /// `n` é primo, logo não possui dois fatores próprios.
    PrimeNumber,
    /// A ordem multiplicativa excedeu [`MAX_ORDER_STEPS`] em todas as tentativas.
    OrderNotFound,
    /// Nenhuma base sorteada produziu uma raiz quadrada não trivial de `1`.
    NoFactorFound,
}

impl fmt::Display for ShorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => write!(f, "o número deve ser pelo menos 2"),
            Self::PrimeNumber => write!(f, "o número é primo e não possui fatores próprios"),
            Self::OrderNotFound => write!(
                f,
                "a ordem multiplicativa ultrapassou {MAX_ORDER_STEPS} passos (limite da versão ingênua)"
            ),
            Self::NoFactorFound => write!(
                f,
                "não foi encontrado um fator não trivial após {MAX_ATTEMPTS} tentativas"
            ),
        }
    }
}

impl std::error::Error for ShorError {}

/// Ordem multiplicativa de `a` módulo `n`, calculada por força bruta.
///
/// Requer `gcd(a, n) == 1` e `n > 1`. Devolve `None` se a ordem não aparecer
/// dentro de [`MAX_ORDER_STEPS`] multiplicações.
pub fn multiplicative_order(a: u64, n: u64) -> Option<u64> {
    if n <= 1 || gcd(a, n) != 1 {
        return None;
    }
    let fator = (a % n) as u128;
    let mut x = a % n;

    // x começa em a^1; a cada passo multiplica por a, até x == a^r == 1.
    for r in 1..=MAX_ORDER_STEPS {
        if x == 1 {
            return Some(r);
        }
        x = (x as u128 * fator % n as u128) as u64;
    }
    None
}

/// Fatora `n` e devolve seus dois fatores não triviais `[p, q]` ordenados,
/// usando a redução clássica (ingênua) do algoritmo de Shor.
///
/// A semente do Xorshift é tirada do relógio do sistema. Para reproduzir uma
/// execução, use [`shor_with_rng`].
pub fn shor(big_n: u64) -> Result<[u64; 2], ShorError> {
    shor_with_rng(big_n, &mut Xorshift::from_time())
}

/// Versão determinística de [`shor`], com gerador Xorshift fornecido pelo chamador.
pub fn shor_with_rng(big_n: u64, rng: &mut Xorshift) -> Result<[u64; 2], ShorError> {
    shor_trace(big_n, rng).0
}

/// Executa a redução clássica de Shor e devolve o resultado junto com um
/// registro passo a passo de cada tentativa (base `a`, `gcd`, ordem `r`,
/// raiz `a^(r/2)` e fatores candidatos).
pub fn shor_trace(big_n: u64, rng: &mut Xorshift) -> (Result<[u64; 2], ShorError>, Vec<String>) {
    let n = big_n;
    let mut log = Vec::new();

    if n < 2 {
        log.push(format!("n = {n}: inválido (deve ser >= 2)"));
        return (Err(ShorError::InvalidInput), log);
    }
    if is_prime(n) {
        log.push(format!("n = {n}: primo, sem fatoração não trivial"));
        return (Err(ShorError::PrimeNumber), log);
    }
    log.push(format!(
        "n = {n}: composto, iniciando redução clássica de Shor"
    ));

    if n.is_multiple_of(2) {
        log.push(format!("n é par: fator direto [2, {}]", n / 2));
        return (Ok(par_ordenado(2, n / 2)), log);
    }

    let mut ordem_excedida = false;
    let mut resultado = Err(ShorError::NoFactorFound);

    'tentativas: for tentativa in 1..=MAX_ATTEMPTS {
        // Passo 1: escolhe a em [2, n - 1] e testa se já é um fator (passo 2).
        let a = rng.gen_range(2, n - 1);
        let g = gcd(a, n);
        log.push(format!(
            "tentativa {tentativa}: a = {a}, gcd({a}, {n}) = {g}"
        ));
        if g > 1 {
            resultado = Ok(par_ordenado(g, n / g));
            log.push(format!("=> fator direto: {:?}", resultado));
            break 'tentativas;
        }

        // Passo 3: ordem de a módulo n, obtida por força bruta.
        let Some(r) = multiplicative_order(a, n) else {
            ordem_excedida = true;
            log.push(format!(
                "  ordem de {a} mod {n} não encontrada em {MAX_ORDER_STEPS} passos"
            ));
            continue;
        };
        log.push(format!("  ordem: {a}^{r} ≡ 1 (mod {n})"));

        // Passo 4: r precisa ser par e a^(r/2) não pode ser -1 mod n.
        if r.is_multiple_of(2) {
            let metade = mod_pow(a, r / 2, n);
            log.push(format!("  r é par; x = {a}^({r}/2) mod {n} = {metade}"));
            if metade == 1 || metade == n - 1 {
                log.push("  x ≡ ±1 (mod n): raiz trivial, sorteando outro a".into());
                continue;
            }

            // Passo 5: x² ≡ 1 (mod n) com x ≠ ±1, portanto n divide
            // (x - 1)(x + 1) sem dividir nenhum dos dois fatores.
            let g_menos = gcd(metade.saturating_sub(1), n);
            let g_mais = gcd(metade.saturating_add(1), n);
            log.push(format!(
                "  gcd(x - 1, {n}) = {g_menos}, gcd(x + 1, {n}) = {g_mais}"
            ));
            for g in [g_menos, g_mais] {
                if g > 1 && g < n {
                    resultado = Ok(par_ordenado(g, n / g));
                    log.push(format!("=> fator não trivial: {:?}", resultado));
                    break 'tentativas;
                }
            }
        } else {
            log.push("  r é ímpar: tentativa falhou, sorteando outro a".into());
        }
    }

    if ordem_excedida && resultado.is_err() {
        resultado = Err(ShorError::OrderNotFound);
    }
    if resultado.is_err() {
        log.push(format!("sem fator após {MAX_ATTEMPTS} tentativas"));
    }
    (resultado, log)
}

#[inline]
fn par_ordenado(p: u64, q: u64) -> [u64; 2] {
    if p <= q { [p, q] } else { [q, p] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fatora_semiprimos_e_quadrados() {
        let mut rng = Xorshift::new(0xDEAD_BEEF_CAFE_BABE);
        for &(n, esperado) in &[
            (15_u64, [3_u64, 5_u64]),
            (21, [3, 7]),
            (35, [5, 7]),
            (91, [7, 13]),
            (1003, [17, 59]),
            (8051, [83, 97]),
            (3233, [53, 61]),
            (49, [7, 7]),
        ] {
            let (resultado, log) = shor_trace(n, &mut rng);
            println!("\n--- Shor ingênuo: n = {n} ---");
            for linha in &log {
                println!("{linha}");
            }
            assert_eq!(resultado, Ok(esperado), "falhou em {n}");
            println!("=> {n} = {} × {}", esperado[0], esperado[1]);
        }
    }

    #[test]
    fn funciona_para_numeros_pares() {
        for &n in &[4_u64, 100] {
            let (resultado, log) = shor_trace(n, &mut Xorshift::new(1));
            println!("\n--- Shor ingênuo: n = {n} ---");
            for linha in &log {
                println!("{linha}");
            }
            assert_eq!(resultado, Ok([2, n / 2]));
        }
    }

    #[test]
    fn rejeita_entradas_invalidas_e_primos() {
        for &(n, esperado) in &[
            (0_u64, ShorError::InvalidInput),
            (1, ShorError::InvalidInput),
            (2, ShorError::PrimeNumber),
            (17, ShorError::PrimeNumber),
        ] {
            let (resultado, log) = shor_trace(n, &mut Xorshift::new(1));
            println!("\n--- Shor ingênuo: n = {n} (erro esperado) ---");
            for linha in &log {
                println!("{linha}");
            }
            assert_eq!(resultado, Err(esperado));
        }
    }

    #[test]
    fn ordem_multiplicativa_esta_correta() {
        for &(a, n, esperado) in &[
            (2_u64, 7_u64, Some(3_u64)),
            (3, 7, Some(6)),
            (4, 15, Some(2)),
            (1, 15, Some(1)),
            (5, 15, None), // não é coprimo
        ] {
            let ordem = multiplicative_order(a, n);
            println!("ordem de {a} mod {n} = {ordem:?}");
            assert_eq!(ordem, esperado);
        }
    }
}
