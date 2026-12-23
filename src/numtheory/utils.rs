//! Operações aritméticas usadas pelos algoritmos de fatoração deste módulo.
//!
//! Todos os cálculos modulares multiplicam em `u128` antes de reduzir módulo
//! `n`, para não estourar `u64` quando `n` é grande.

/// Máximo divisor comum de `a` e `b`, pelo algoritmo de Euclides.
pub(crate) fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let resto = a % b;
        a = b;
        b = resto;
    }
    a
}

/// Calcula `(base ^ exp) mod modulus` por exponenciação binária.
///
/// Requer `modulus > 0`. Como ambos os fatores são menores que `modulus`,
/// o produto intermediário cabe em `u128` (no máximo `(2^64 - 1)^2 < 2^128`).
pub(crate) fn mod_pow(base: u64, mut exp: u64, modulus: u64) -> u64 {
    assert!(modulus > 0, "o módulo deve ser positivo");

    let m = modulus as u128;
    let mut resultado: u128 = 1 % m;
    let mut b = (base % modulus) as u128;

    while exp > 0 {
        if exp & 1 == 1 {
            resultado = resultado * b % m;
        }
        b = b * b % m;
        exp >>= 1;
    }

    resultado as u64
}

/// Teste determinístico de primalidade para qualquer `u64`.
///
/// Faz uma checagem rápida pelos pequenos primos e, em seguida, o teste de
/// Miller–Rabin com o conjunto de bases que é completo para números de 64 bits
/// (`[2, 325, 9375, 28178, 450775, 9780504, 1795265022]`).
pub(crate) fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }

    for &p in &[2_u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }

    // Escreve n - 1 = d * 2^s, com d ímpar.
    let mut d = n - 1;
    let mut s = 0_u32;
    while !d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }

    for &a in &[2_u64, 325, 9375, 28178, 450775, 9780504, 1795265022] {
        if a % n == 0 {
            continue;
        }
        let mut x = mod_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }

        let mut composto = true;
        for _ in 1..s {
            x = (x as u128 * x as u128 % n as u128) as u64;
            if x == n - 1 {
                composto = false;
                break;
            }
        }
        if composto {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_de_exemplos_basicos() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(17, 13), 1);
        assert_eq!(gcd(0, 42), 42);
        assert_eq!(gcd(42, 0), 42);
    }

    #[test]
    fn mod_pow_evita_estouro() {
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 0, 7), 1);
        assert_eq!(mod_pow(u64::MAX - 1, 2, u64::MAX), 1);
    }

    #[test]
    fn is_prime_classifica_corretamente() {
        for &p in &[2, 3, 5, 7, 97, 10_007, 1_000_003, 9_007_199_254_740_881] {
            assert!(is_prime(p), "{p} deveria ser primo");
        }
        for &c in &[0, 1, 4, 9, 15, 561, 1_729, 341_550_071_728_321] {
            assert!(!is_prime(c), "{c} não deveria ser primo");
        }
    }
}
