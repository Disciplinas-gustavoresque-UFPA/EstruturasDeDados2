//! Somas em intervalos por decomposição em blocos.
//!
//! Espaço total O(n): O(n) para os valores e O(√n) para as somas dos blocos.

pub struct SqrtSum {
    values: Vec<i64>,
    sums: Vec<i128>,
    width: usize,
}

impl SqrtSum {
    /// Calcula a soma de cada bloco em O(n).
    pub fn new(values: Vec<i64>) -> Self {
        let width = values.len().isqrt().max(1);
        let sums = values
            .chunks(width)
            .map(|block| block.iter().map(|&x| i128::from(x)).sum())
            .collect();

        Self {
            values,
            sums,
            width,
        }
    }

    /// Substitui um valor em O(1). Retorna false se o índice for inválido.
    pub fn update(&mut self, index: usize, value: i64) -> bool {
        let Some(old) = self.values.get_mut(index) else {
            return false;
        };
        self.sums[index / self.width] += i128::from(value) - i128::from(*old);
        *old = value;
        true
    }

    /// Soma o intervalo [start, end) em O(√n). Limites inválidos retornam None.
    pub fn sum(&self, start: usize, end: usize) -> Option<i128> {
        if start > end || end > self.values.len() {
            return None;
        }

        let mut total = 0;
        let mut i = start;

        // Soma os elementos até alcançar o início de um bloco ou o fim do intervalo.
        while i < end && !i.is_multiple_of(self.width) {
            total += i128::from(self.values[i]);
            i += 1;
        }

        // Avançar pela largura do bloco mantém o alinhamento.
        while end - i >= self.width {
            total += self.sums[i / self.width];
            i += self.width;
        }

        // Soma os elementos restantes.
        while i < end {
            total += i128::from(self.values[i]);
            i += 1;
        }

        Some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::SqrtSum;

    #[test]
    fn empty_and_invalid() {
        let mut s = SqrtSum::new(vec![]);
        assert_eq!(s.sum(0, 0), Some(0));
        assert_eq!(s.sum(0, 1), None);
        assert!(!s.update(0, 7));
    }

    #[test]
    fn ranges_and_update() {
        let mut s = SqrtSum::new(vec![2, 5, -1, 4, 3, 7, 6, 1, 8, 9]);
        assert_eq!(s.sum(0, 3), Some(6));
        assert_eq!(s.sum(1, 10), Some(42));
        assert!(s.update(4, -2));
        assert_eq!(s.sum(1, 10), Some(37));
        assert_eq!(s.sum(5, 3), None);
    }

    #[test]
    fn incomplete_last_block() {
        let mut s = SqrtSum::new((1..=17).collect());

        // Quatro blocos de tamanho 4 e um último bloco com apenas o valor 17.
        assert_eq!(s.sum(0, 17), Some(153));
        assert_eq!(s.sum(16, 17), Some(17));
        assert_eq!(s.sum(12, 17), Some(75));

        assert!(s.update(16, 20));
        assert_eq!(s.sum(16, 17), Some(20));
        assert_eq!(s.sum(0, 17), Some(156));
    }
}
