//! Permutações de 0..n. O elemento de índice i vai para image[i].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permutation(Vec<usize>);
impl Permutation {
    /// Rejeita destinos repetidos ou fora do domínio em O(n).
    pub fn new(image: Vec<usize>) -> Option<Self> {
        let mut seen = vec![false; image.len()];
        for &i in &image {
            if std::mem::replace(seen.get_mut(i)?, true) {
                return None;
            }
        }
        Some(Self(image))
    }
    pub fn image(&self) -> &[usize] {
        &self.0
    }
}
#[test]
fn bijection() -> Result<(), &'static str> {
    assert!(Permutation::new(vec![1, 1]).is_none());
    assert!(Permutation::new(vec![usize::MAX]).is_none());
    assert_eq!(
        Permutation::new(vec![1, 0])
            .ok_or("A entrada válida deveria representar uma permutação")?
            .image(),
        [1, 0]
    );
    Ok(())
}

impl Permutation {
    /// Cada ciclo começa pelo menor índice. Tempo e espaço O(n).
    pub fn cycles(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.0.len()];
        let mut result = Vec::new();
        for mut i in 0..self.0.len() {
            if seen[i] {
                continue;
            }
            let mut cycle = Vec::new();
            while !seen[i] {
                seen[i] = true;
                cycle.push(i);
                i = self.0[i];
            }
            result.push(cycle);
        }
        result
    }
}
#[test]
fn decomposition() -> Result<(), &'static str> {
    assert_eq!(
        Permutation::new(vec![2, 1, 3, 0])
            .ok_or("A entrada válida deveria representar uma permutação")?
            .cycles(),
        [vec![0, 2, 3], vec![1]]
    );
    Ok(())
}

impl Permutation {
    /// Índices omitidos permanecem fixos. Ciclos vazios são ignorados.
    pub fn from_cycles(n: usize, cycles: &[Vec<usize>]) -> Option<Self> {
        let mut seen = vec![false; n];
        let mut image: Vec<_> = (0..n).collect();
        for cycle in cycles {
            for (i, &v) in cycle.iter().enumerate() {
                if std::mem::replace(seen.get_mut(v)?, true) {
                    return None;
                }
                image[v] = cycle[(i + 1) % cycle.len()];
            }
        }
        Some(Self(image))
    }
}
#[test]
fn cycle_input() -> Result<(), &'static str> {
    assert_eq!(
        Permutation::from_cycles(3, &[vec![2, 0]])
            .ok_or("A entrada válida deveria representar uma permutação")?
            .image(),
        [2, 1, 0]
    );
    assert!(Permutation::from_cycles(3, &[vec![0], vec![0, 1]]).is_none());
    Ok(())
}

impl Permutation {
    pub fn inverse(&self) -> Self {
        let mut inv = vec![0; self.0.len()];
        for (i, &j) in self.0.iter().enumerate() {
            inv[j] = i
        }
        Self(inv)
    }
}
#[test]
fn reversal() -> Result<(), &'static str> {
    let p = Permutation::new(vec![2, 0, 1])
        .ok_or("A entrada válida deveria representar uma permutação")?;
    assert_eq!(p.inverse().image(), [1, 2, 0]);
    Ok(())
}

impl Permutation {
    /// Aplica self e depois next.
    pub fn then(&self, next: &Self) -> Option<Self> {
        (self.0.len() == next.0.len()).then(|| Self(self.0.iter().map(|&j| next.0[j]).collect()))
    }
}
#[test]
fn composition() -> Result<(), &'static str> {
    let p = Permutation::new(vec![1, 0, 2])
        .ok_or("A entrada válida deveria representar uma permutação")?;
    let q = Permutation::new(vec![0, 2, 1])
        .ok_or("A entrada válida deveria representar uma permutação")?;
    assert_eq!(
        p.then(&q)
            .ok_or("Os dois domínios têm tamanho três")?
            .image(),
        [2, 0, 1]
    );
    assert!(p.then(&Permutation(vec![])).is_none());
    Ok(())
}

impl Permutation {
    /// O(n) inclusive para expoentes negativos e i128::MIN.
    pub fn power(&self, exponent: i128) -> Self {
        let mut out = Self(vec![0; self.0.len()]);
        for cycle in self.cycles() {
            let n = cycle.len();
            let shift = exponent.rem_euclid(n as i128) as usize;
            for (i, &v) in cycle.iter().enumerate() {
                out.0[v] = cycle[(i + shift) % n];
            }
        }
        out
    }
}
#[test]
fn signed_power() {
    let p = Permutation(vec![1, 2, 0]);
    assert_eq!(p.power(-1), p.inverse());
    assert_eq!(p.power(i128::MIN), p);
    assert_eq!(p.power(0).image(), [0, 1, 2]);
}

impl Permutation {
    /// Menor expoente positivo que produz a identidade, se couber em u128.
    pub fn order(&self) -> Option<u128> {
        self.cycles().iter().try_fold(1u128, |acc, c| {
            let n = c.len() as u128;
            let (mut a, mut b) = (acc, n);
            while b != 0 {
                (a, b) = (b, a % b);
            }
            (acc / a).checked_mul(n)
        })
    }
}
#[test]
fn period() {
    assert_eq!(Permutation(vec![1, 0, 3, 4, 2]).order(), Some(6));
    assert_eq!(Permutation(vec![]).order(), Some(1));
}

impl Permutation {
    /// Trocas a executar na ordem devolvida. Um ciclo de tamanho k exige k−1 trocas.
    pub fn swaps(&self) -> Vec<(usize, usize)> {
        let cycles = self.cycles();
        let mut swaps = Vec::with_capacity(self.0.len() - cycles.len());
        for c in cycles {
            for &j in &c[1..] {
                swaps.push((c[0], j))
            }
        }
        swaps
    }
}
#[test]
fn transpositions() {
    assert_eq!(Permutation(vec![2, 0, 1]).swaps(), [(0, 2), (0, 1)]);
}

impl Permutation {
    /// Devolve false e preserva o vetor se os tamanhos divergirem.
    pub fn apply<T>(&self, values: &mut [T]) -> bool {
        if values.len() != self.0.len() {
            return false;
        }
        for (i, j) in self.swaps() {
            values.swap(i, j)
        }
        true
    }
}
#[test]
fn moves() {
    let mut data = ["x", "y", "z"].map(String::from);
    let p = Permutation(vec![2, 0, 1]);
    assert!(!p.apply(&mut data[..2]));
    assert!(p.apply(&mut data));
    assert_eq!(data, ["y", "z", "x"]);
}

impl Permutation {
    pub fn is_even(&self) -> bool {
        (self.0.len() - self.cycles().len()).is_multiple_of(2)
    }
}
#[test]
fn parity() {
    assert!(Permutation(vec![2, 0, 1]).is_even());
    assert!(!Permutation(vec![1, 0]).is_even());
}

impl Permutation {
    /// O(n log n) no pior caso, preservando a ordem relativa de chaves iguais.
    pub fn sorting<T: Ord>(keys: &[T]) -> Self {
        let mut indices: Vec<_> = (0..keys.len()).collect();
        indices.sort_by_key(|&i| &keys[i]);
        Self(indices).inverse()
    }
}
#[test]
fn stable() {
    assert_eq!(Permutation::sorting(&[4, 1, 4, 0]).image(), [2, 1, 3, 0]);
}

// Árvore de Fenwick com uma unidade por destino ainda disponível.
struct Available(Vec<usize>);

impl Available {
    fn new(n: usize) -> Self {
        Self((0..=n).map(usize::isolate_lowest_one).collect())
    }

    fn remove(&mut self, value: usize) {
        let mut i = value + 1;
        while i < self.0.len() {
            self.0[i] -= 1;
            i += i.isolate_lowest_one();
        }
    }

    fn count_before(&self, mut value: usize) -> usize {
        let mut count = 0;
        while value > 0 {
            count += self.0[value];
            value &= value - 1;
        }
        count
    }

    // Maior prefixo com no máximo 'digit' destinos disponíveis.
    fn select(&self, mut digit: usize) -> usize {
        let mut index = 0;
        let mut step = 1 << self.0.len().ilog2();
        while step > 0 {
            let next = index + step;
            if next < self.0.len() && self.0[next] <= digit {
                digit -= self.0[next];
                index = next;
            }
            step >>= 1;
        }
        index
    }
}

impl Permutation {
    /// Código de Lehmer em tempo O(n log n) e espaço O(n).
    pub fn lehmer(&self) -> Vec<usize> {
        let mut pool = Available::new(self.0.len());
        self.0
            .iter()
            .map(|&value| {
                let digit = pool.count_before(value);
                pool.remove(value);
                digit
            })
            .collect()
    }
}
#[test]
fn digits() {
    assert_eq!(Permutation(vec![3, 0, 2, 1]).lehmer(), [3, 0, 1, 0]);
}

impl Permutation {
    /// Decodifica em O(n log n), rejeitando dígitos fora da base atual.
    pub fn from_lehmer(code: &[usize]) -> Option<Self> {
        let mut pool = Available::new(code.len());
        let mut image = Vec::with_capacity(code.len());
        for (i, &digit) in code.iter().enumerate() {
            if digit >= code.len() - i {
                return None;
            }
            let value = pool.select(digit);
            pool.remove(value);
            image.push(value);
        }
        Some(Self(image))
    }
}
#[test]
fn decode() -> Result<(), &'static str> {
    assert!(Permutation::from_lehmer(&[1, 1]).is_none());
    assert_eq!(
        Permutation::from_lehmer(&[1, 0])
            .ok_or("A entrada válida deveria representar uma permutação")?
            .image(),
        [1, 0]
    );
    Ok(())
}

impl Permutation {
    /// Índice a partir de zero. None se o resultado exceder u128.
    pub fn rank(&self) -> Option<u128> {
        self.lehmer()
            .into_iter()
            .enumerate()
            .try_fold(0u128, |r, (i, d)| {
                r.checked_mul((self.0.len() - i) as u128)?
                    .checked_add(d as u128)
            })
    }
}
#[test]
fn last() {
    assert_eq!(Permutation(vec![2, 1, 0]).rank(), Some(5));
    assert_eq!(Permutation((0..40).rev().collect()).rank(), None);
}

impl Permutation {
    pub fn unrank(n: usize, mut rank: u128) -> Option<Self> {
        let mut code = vec![0; n];
        for base in 1..=n {
            code[n - base] = (rank % base as u128) as usize;
            rank /= base as u128;
        }
        if rank != 0 {
            return None;
        }
        Self::from_lehmer(&code)
    }
}
#[test]
fn rank_bounds() -> Result<(), &'static str> {
    assert!(Permutation::unrank(3, 6).is_none());
    assert_eq!(
        Permutation::unrank(0, 0)
            .ok_or("A entrada válida deveria representar uma permutação")?
            .image()
            .len(),
        0
    );
    Ok(())
}

#[test]
fn exhaustive() -> Result<(), &'static str> {
    for rank in 0..5040 {
        let p = Permutation::unrank(7, rank).ok_or("Posição válida em 0..5040")?;
        assert_eq!(p.rank(), Some(rank));
        assert_eq!(Permutation::from_cycles(7, &p.cycles()).as_ref(), Some(&p));
        assert_eq!(
            p.power(
                p.order()
                    .ok_or("A ordem de uma permutação de sete elementos cabe em u128")?
                    as i128
            ),
            p.then(&p.inverse())
                .ok_or("A inversa deve preservar o domínio")?
        );
        assert_eq!(
            p.power(2),
            p.then(&p)
                .ok_or("A composição consigo mesma deve existir")?
        );
        assert_eq!(
            p.is_even(),
            p.lehmer().iter().sum::<usize>().is_multiple_of(2)
        );
    }
    Ok(())
}

#[test]
fn identity_and_empty_cycles() -> Result<(), &'static str> {
    let mut data = [7, 3, 7];
    let identity = Permutation::from_cycles(3, &[vec![], vec![1]]).ok_or("Identidade inválida")?;
    assert!(identity.apply(&mut data));
    assert_eq!(data, [7, 3, 7]);
    let empty = Permutation::from_cycles(0, &[]).ok_or("Domínio vazio inválido")?;
    assert!(empty.apply::<u8>(&mut []));
    assert!(!identity.apply::<u8>(&mut []));
    assert_eq!(Permutation::from_cycles(3, &[vec![1, 1]]), None);
    assert_eq!(Permutation::from_cycles(0, &[vec![0]]), None);
    Ok(())
}

#[test]
fn lehmer_matches_suffix_counts() {
    for n in 0..=65 {
        let p = Permutation((0..n).step_by(2).chain((1..n).step_by(2).rev()).collect());
        let code: Vec<_> =
            p.0.iter()
                .enumerate()
                .map(|(i, x)| p.0[i + 1..].iter().filter(|&y| y < x).count())
                .collect();
        assert_eq!(p.lehmer(), code);
        assert_eq!(Permutation::from_lehmer(&code), Some(p));
    }
}
