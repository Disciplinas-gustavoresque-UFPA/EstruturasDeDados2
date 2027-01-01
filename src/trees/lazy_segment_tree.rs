//! Implementação de uma Segment Tree (Árvore de Segmentos) com Lazy Propagation.

/// Árvore de segmentos para intervalos semiabertos `[l, r)` com suporte a:
/// - Consulta de soma no intervalo `[l, r)` em `O(log n)`
/// - Atualização aditiva (`+ delta`) em todos os elementos de `[l, r)` em `O(log n)`
/// - Propagação preguiçosa (`lazy`) para adiar atualizações nos filhos.
#[derive(Debug, Clone)]
pub struct LazySegmentTree {
    n: usize,
    tree: Vec<i64>,
    lazy: Vec<i64>,
}

impl LazySegmentTree {
    /// Cria uma árvore de tamanho `n` inicializada com zeros em `O(n)`.
    pub fn new(n: usize) -> Self {
        if n == 0 {
            return Self {
                n: 0,
                tree: Vec::new(),
                lazy: Vec::new(),
            };
        }

        Self {
            n,
            tree: vec![0; 4 * n],
            lazy: vec![0; 4 * n],
        }
    }

    /// Constrói a árvore a partir de uma fatia (`slice`) em tempo `O(n)`.
    pub fn from_slice(data: &[i64]) -> Self {
        let n = data.len();
        if n == 0 {
            return Self::new(0);
        }

        let mut st = Self {
            n,
            tree: vec![0; 4 * n],
            lazy: vec![0; 4 * n],
        };
        st.build(1, 0, n, data);
        st
    }

    /// Retorna a quantidade de elementos cobertos pela estrutura.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Retorna `true` se a estrutura estiver vazia.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    fn build(&mut self, node: usize, start: usize, end: usize, data: &[i64]) {
        if end - start == 1 {
            self.tree[node] = data[start];
            return;
        }

        let mid = start + (end - start) / 2;
        let left = node * 2;
        let right = left + 1;

        self.build(left, start, mid, data);
        self.build(right, mid, end, data);
        self.tree[node] = self.tree[left] + self.tree[right];
    }

    /// Aplica um valor pendente `delta` ao nó `node` que cobre `[start, end)`.
    fn apply(&mut self, node: usize, start: usize, end: usize, delta: i64) {
        let len = (end - start) as i64;
        self.tree[node] += delta * len;
        self.lazy[node] += delta;
    }

    /// Empurra a atualização preguiçosa de `node` para seus filhos diretos.
    fn push(&mut self, node: usize, start: usize, end: usize) {
        let pending = self.lazy[node];
        if pending == 0 || end - start <= 1 {
            return;
        }

        let mid = start + (end - start) / 2;
        let left = node * 2;
        let right = left + 1;

        self.apply(left, start, mid, pending);
        self.apply(right, mid, end, pending);
        self.lazy[node] = 0;
    }

    /// Soma `delta` a todos os elementos no intervalo `[l, r)`.
    ///
    /// # Panics
    /// Entra em pânico se `l > r` ou `r > self.len()`.
    pub fn range_update(&mut self, l: usize, r: usize, delta: i64) {
        assert!(
            l <= r && r <= self.n,
            "intervalo [{l}, {r}) inválido para tamanho {}",
            self.n
        );
        if l == r || delta == 0 {
            return;
        }

        self.range_update_rec(1, 0, self.n, l, r, delta);
    }

    fn range_update_rec(
        &mut self,
        node: usize,
        start: usize,
        end: usize,
        l: usize,
        r: usize,
        delta: i64,
    ) {
        if l <= start && end <= r {
            self.apply(node, start, end, delta);
            return;
        }

        self.push(node, start, end);

        let mid = start + (end - start) / 2;
        let left = node * 2;
        let right = left + 1;

        if l < mid {
            self.range_update_rec(left, start, mid, l, r, delta);
        }
        if r > mid {
            self.range_update_rec(right, mid, end, l, r, delta);
        }

        self.tree[node] = self.tree[left] + self.tree[right];
    }

    /// Consulta a soma dos elementos no intervalo `[l, r)`.
    ///
    /// # Panics
    /// Entra em pânico se `l > r` ou `r > self.len()`.
    pub fn query(&mut self, l: usize, r: usize) -> i64 {
        assert!(
            l <= r && r <= self.n,
            "intervalo [{l}, {r}) inválido para tamanho {}",
            self.n
        );
        if l == r {
            return 0;
        }

        self.query_rec(1, 0, self.n, l, r)
    }

    fn query_rec(&mut self, node: usize, start: usize, end: usize, l: usize, r: usize) -> i64 {
        if l <= start && end <= r {
            return self.tree[node];
        }

        self.push(node, start, end);

        let mid = start + (end - start) / 2;
        let left = node * 2;
        let right = left + 1;
        let mut sum = 0;

        if l < mid {
            sum += self.query_rec(left, start, mid, l, r);
        }
        if r > mid {
            sum += self.query_rec(right, mid, end, l, r);
        }

        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Implementação ingênua de referência para validar os testes.
    struct NaiveArray {
        data: Vec<i64>,
    }

    impl NaiveArray {
        fn new(slice: &[i64]) -> Self {
            Self {
                data: slice.to_vec(),
            }
        }

        fn range_update(&mut self, l: usize, r: usize, delta: i64) {
            for item in &mut self.data[l..r] {
                *item += delta;
            }
        }

        fn query(&self, l: usize, r: usize) -> i64 {
            self.data[l..r].iter().sum()
        }
    }

    /// Gerador pseudo-aleatório simples (LCG) sem dependências externas.
    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.0
        }

        fn gen_range(&mut self, max: usize) -> usize {
            (self.next_u64() as usize) % max
        }

        fn gen_delta(&mut self) -> i64 {
            ((self.next_u64() % 201) as i64) - 100
        }
    }

    #[test]
    fn test_empty_and_single_element() {
        let mut empty = LazySegmentTree::new(0);
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.query(0, 0), 0);
        empty.range_update(0, 0, 10);

        let mut single = LazySegmentTree::from_slice(&[42]);
        assert_eq!(single.query(0, 1), 42);
        single.range_update(0, 1, -12);
        assert_eq!(single.query(0, 1), 30);
    }

    #[test]
    fn test_overlapping_range_updates_and_queries() {
        let initial = [4, -2, 7, 1, 9, -5, 3, 6];
        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        // Atualizações sobrepostas em subintervalos
        st.range_update(1, 6, 4);
        naive.range_update(1, 6, 4);
        assert_eq!(st.query(0, 8), naive.query(0, 8));
        assert_eq!(st.query(1, 6), naive.query(1, 6));

        st.range_update(3, 8, -3);
        naive.range_update(3, 8, -3);
        assert_eq!(st.query(2, 7), naive.query(2, 7));
        assert_eq!(st.query(0, 8), naive.query(0, 8));

        // Incremento neutro (delta = 0) não deve alterar o estado
        st.range_update(0, 8, 0);
        naive.range_update(0, 8, 0);
        assert_eq!(st.query(0, 8), naive.query(0, 8));
    }

    #[test]
    fn test_boundary_and_empty_intervals() {
        let mut empty_st = LazySegmentTree::new(0);
        assert!(empty_st.is_empty());
        assert_eq!(empty_st.len(), 0);
        assert_eq!(empty_st.query(0, 0), 0);
        empty_st.range_update(0, 0, 25);

        let initial = [15, 25, 35, 45];
        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        // Intervalos vazios (l == r)
        assert_eq!(st.query(2, 2), 0);
        st.range_update(2, 2, 100);
        assert_eq!(st.query(0, 4), naive.query(0, 4));

        // Elemento único e intervalo completo
        assert_eq!(st.query(1, 2), naive.query(1, 2));
        st.range_update(0, 4, 10);
        naive.range_update(0, 4, 10);
        assert_eq!(st.query(0, 4), naive.query(0, 4));
    }

    #[test]
    fn test_stress_against_naive_reference() {
        let mut rng = Rng(20261216);
        let n = 256;
        let initial: Vec<i64> = (0..n).map(|_| rng.gen_delta() * 3).collect();

        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        for step in 0..1_500 {
            let a = rng.gen_range(n + 1);
            let b = rng.gen_range(n + 1);
            let (l, r) = if a <= b { (a, b) } else { (b, a) };

            if step % 2 == 0 {
                let delta = rng.gen_delta() * 2;
                st.range_update(l, r, delta);
                naive.range_update(l, r, delta);
            } else {
                assert_eq!(
                    st.query(l, r),
                    naive.query(l, r),
                    "falha no passo {step} no intervalo [{l}, {r})"
                );
            }
        }
    }

    #[test]
    #[should_panic]
    fn test_panic_when_left_greater_than_right() {
        let mut st = LazySegmentTree::from_slice(&[1, 2, 3, 4, 5]);
        st.query(4, 2);
    }

    #[test]
    #[should_panic]
    fn test_panic_when_right_exceeds_length() {
        let mut st = LazySegmentTree::from_slice(&[1, 2, 3]);
        st.range_update(0, 4, 1);
    }
}
