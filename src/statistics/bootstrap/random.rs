//! Os sorteios do bootstrap, escritos à mão (sem pacote pronto).
//!
//! São duas peças:
//!
//! 1. [`SplitMix64`], um **gerador de números pseudoaleatórios**: a partir de
//!    uma semente, produz uma sequência de números inteiros que parece
//!    sorteada, mas que é sempre a mesma para a mesma semente. É isso que
//!    deixa o resultado do bootstrap reproduzível.
//! 2. [`uniform_index`], que transforma esses números numa **posição** da
//!    lista (de 0 a n − 1), com a mesma chance para todas as posições.

/// Gerador SplitMix64 (Steele, Lea e Flood, 2014).
///
/// # Como funciona
///
/// O gerador guarda um único número inteiro de 64 bits, o **estado**. A cada
/// pedido:
///
/// 1. soma ao estado uma constante fixa (se passar do maior número de 64
///    bits, "dá a volta" e recomeça do zero, como um odômetro);
/// 2. embaralha uma cópia do estado com deslocamentos de bits, "ou
///    exclusivos" (`^`) e multiplicações por constantes escolhidas pelos
///    autores;
/// 3. devolve a cópia embaralhada.
///
/// Como a constante somada é ímpar, o estado passa por **todos** os 2⁶⁴
/// valores possíveis antes de repetir. O embaralhamento faz números vizinhos
/// do estado virarem saídas bem diferentes.
///
/// # Complexidade
///
/// Cada número custa O(1): uma soma, três "ou exclusivos", três
/// deslocamentos e duas multiplicações. Espaço O(1).
pub(super) struct SplitMix64 {
    /// O estado: o único número que o gerador guarda.
    state: u64,
}

impl SplitMix64 {
    /// Cria o gerador a partir da semente. Qualquer `u64` serve, até o 0.
    pub(super) fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    /// Devolve o próximo número da sequência (de 0 a 2⁶⁴ − 1).
    pub(super) fn next_u64(&mut self) -> u64 {
        // Passo 1: soma a constante. `wrapping_add` é a soma que "dá a volta"
        // em vez de parar o programa por estouro.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        // Passo 2: embaralha uma cópia do estado.
        // - `z >> 30` desloca os bits de z 30 casas para a direita;
        // - `^` é o "ou exclusivo", bit a bit;
        // - `wrapping_mul` é a multiplicação que "dá a volta".
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        // Passo 3: um último embaralhamento, e a resposta.
        z ^ (z >> 31)
    }
}

/// Sorteia uma posição de 0 a `n − 1`, todas com a mesma chance.
///
/// `next` é a **fonte de números**: cada vez que é chamada, devolve um número
/// de 0 a 2⁶⁴ − 1. No bootstrap, a fonte é o [`SplitMix64`]; nos testes, pode
/// ser uma lista de números escolhidos a dedo.
///
/// # Por que não basta `x % n`
///
/// O resto da divisão, `x % n`, parece resolver: ele sempre fica entre 0 e
/// n − 1. Mas há 2⁶⁴ valores possíveis para x, e 2⁶⁴ quase nunca é múltiplo
/// de n. Exemplo pequeno, com x de 0 a 9 (10 valores) e n = 3:
///
/// ```text
/// x:      0 1 2 | 3 4 5 | 6 7 8 | 9
/// x % 3:  0 1 2 | 0 1 2 | 0 1 2 | 0
/// ```
///
/// A posição 0 sai 4 vezes em 10; as outras, 3. O 9 é a **sobra**: o pedaço
/// do fim que não completa uma volta inteira. Com x de 64 bits a diferença é
/// minúscula, mas existe.
///
/// # A solução: descartar a sobra
///
/// 1. Calcula a **zona boa**: o maior múltiplo de n que cabe em 2⁶⁴, ou seja,
///    ⌊2⁶⁴ ÷ n⌋ × n. Os números de 0 até zona − 1 formam voltas completas.
/// 2. Pede um número x à fonte. Se x cair na sobra (x ≥ zona), descarta e
///    pede outro.
/// 3. Devolve x % n.
///
/// Dentro da zona boa, cada posição aparece exatamente o mesmo número de
/// vezes, então todas têm a mesma chance.
///
/// # Complexidade
///
/// A sobra é menor que n, entre 2⁶⁴ números. A chance de descartar é menor
/// que n ÷ 2⁶⁴ (para n = 1 milhão, menos de 1 em 18 trilhões). Na prática,
/// **um** número por sorteio: tempo O(1) em média, espaço O(1).
///
/// Exige n ≥ 1 (com n = 0 não há posição para sortear).
pub(super) fn uniform_index(n: usize, next: &mut impl FnMut() -> u64) -> usize {
    // As contas são feitas em `u128` (inteiros de 128 bits), porque 2⁶⁴ não
    // cabe num `u64`.
    let n = n as u128;
    // Passo 1: a zona boa. `/` entre inteiros já arredonda para baixo.
    let total = 1_u128 << 64; // 2⁶⁴: `1 << 64` desloca o 1 para a 64ª casa
    let zone = (total / n) * n;
    loop {
        // Passo 2: pede um número; se cair na sobra, o `loop` pede outro.
        let x = next() as u128;
        if x < zone {
            // Passo 3: a posição. O resultado é menor que n, então cabe num
            // `usize`.
            return (x % n) as usize;
        }
    }
}
