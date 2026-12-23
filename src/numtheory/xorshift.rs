//! Gerador de números pseudoaleatórios **Xorshift64**, sem dependências externas.
//!
//! O gerador mantém um único número de 64 bits (o *estado*) e avança com três
//! "ou exclusivos" bit a bit combinados com deslocamentos:
//!
//! ```text
//! x ^= x << 13;
//! x ^= x >> 7;
//! x ^= x << 17;
//! ```
//!
//! Essa sequência tem período `2^64 - 1`: por isso o estado inicial (semente)
//! não pode ser zero, caso em que o gerador ficaria preso em zero para sempre.
//! Cada número custa O(1) e o estado ocupa O(1).

use std::time::{SystemTime, UNIX_EPOCH};

/// Semente substituta quando o relógio do sistema não fornece um valor ou
/// quando o usuário passa `0`.
const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Gerador Xorshift64 com semente explícita, para resultados reproduzíveis.
#[derive(Debug, Clone)]
pub struct Xorshift {
    state: u64,
}

impl Xorshift {
    /// Cria o gerador a partir de `seed` (zero é substituído por uma constante).
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { DEFAULT_SEED } else { seed },
        }
    }

    /// Cria o gerador usando o tempo desde a época Unix como semente.
    pub fn from_time() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(DEFAULT_SEED, |d| d.as_nanos() as u64);
        Self::new(seed)
    }

    /// Avança o estado e devolve o próximo número de 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    /// Sorteia uniformemente no intervalo `[0, bound)`, sem viés de módulo.
    ///
    /// Usar apenas `next_u64() % bound` favorece os primeiros restos, porque
    /// `2^64` raramente é múltiplo de `bound`. Aqui descartamos as saídas que
    /// caem na "sobra" da última volta incompleta (`2^64 mod bound` valores).
    pub fn next_below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "o limite deve ser positivo");
        // Em aritmética modular de 64 bits, `bound.wrapping_neg()` é 2^64 - bound,
        // logo esse resto é exatamente 2^64 % bound.
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let value = self.next_u64();
            if value >= threshold {
                return value % bound;
            }
        }
    }

    /// Sorteia uniformemente no intervalo fechado `[low, high]`.
    pub fn gen_range(&mut self, low: u64, high: u64) -> u64 {
        assert!(low <= high, "o limite inferior não pode exceder o superior");
        let span = (high - low).wrapping_add(1);
        if span == 0 {
            return self.next_u64(); // intervalo completo [0, u64::MAX]
        }
        low + self.next_below(span)
    }
}

/// Sorteia um único `u64` com Xorshift64 e semente baseada no relógio do sistema.
///
/// Para gerar uma sequência reproduzível, use [`Xorshift::new`] e [`Xorshift::next_u64`].
pub fn rng_xorshift() -> u64 {
    Xorshift::from_time().next_u64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesma_semente_gera_mesma_sequencia() {
        println!("\n--- Xorshift64: semente 42 (mesma sequência para dois geradores) ---");
        let mut a = Xorshift::new(42);
        let mut b = Xorshift::new(42);
        for i in 1..=10 {
            let (va, vb) = (a.next_u64(), b.next_u64());
            println!("  passo {i:2}: gerador A = {va:20}, gerador B = {vb:20}");
            assert_eq!(va, vb);
        }
        for _ in 11..=100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn semente_zero_nao_trava_o_gerador() {
        let mut rng = Xorshift::new(0);
        println!("\n--- Xorshift64: semente 0 substituída por {DEFAULT_SEED:#018x} ---");
        let first = rng.next_u64();
        let second = rng.next_u64();
        println!("  primeiro = {first}, segundo = {second}");
        assert_ne!(first, 0);
        assert_ne!(second, first);
    }

    #[test]
    fn intervalos_respeitam_os_limites() {
        let mut rng = Xorshift::new(0x2545_F491_4F6C_DD1D);
        println!("\n--- Xorshift64: 10.000 sorteios em [0, 7) ---");
        let mut buckets = [0_usize; 7];
        for _ in 0..10_000 {
            let v = rng.gen_range(2, 10);
            assert!((2..=10).contains(&v));
            let b = rng.next_below(7) as usize;
            buckets[b] += 1;
        }
        for (valor, contagem) in buckets.iter().enumerate() {
            println!("  valor {valor}: {contagem} ocorrências");
        }
        assert_eq!(rng.gen_range(5, 5), 5);
        println!("  gen_range(5, 5) = 5 (intervalo de um único valor)");
        let fim = rng.gen_range(0, u64::MAX);
        println!("  gen_range(0, u64::MAX) = {fim}");
    }
}
