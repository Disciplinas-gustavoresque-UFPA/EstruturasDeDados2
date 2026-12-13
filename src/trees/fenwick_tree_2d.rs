// ÁRVORE DE FENWICK 2D (BIT 2D) PARA SOMAS EM SUBMATRIZES

pub struct FenwickTree2D {
    linhas: usize,
    colunas: usize,
    arvore: Vec<i128>,
}

impl FenwickTree2D {
    pub fn new(linhas: usize, colunas: usize) -> Self {
        let total = (linhas + 1) * (colunas + 1);
        Self {
            linhas,
            colunas,
            arvore: vec![0; total],
        }
    }

    pub fn from_matrix(matriz: &[Vec<i64>]) -> Self {
        let linhas = matriz.len();
        let colunas = if linhas == 0 { 0 } else { matriz[0].len() };
        let mut bit = Self::new(linhas, colunas);

        for (r, linha) in matriz.iter().enumerate() {
            for (c, &val) in linha.iter().enumerate() {
                if c < colunas && val != 0 {
                    bit.add(r, c, val as i128);
                }
            }
        }
        bit
    }

    fn idx(&self, r_1based: usize, c_1based: usize) -> usize {
        r_1based * (self.colunas + 1) + c_1based
    }

    pub fn linhas(&self) -> usize {
        self.linhas
    }

    pub fn colunas(&self) -> usize {
        self.colunas
    }

    // Condição de saída: `r` avança enquanto `r <= self.linhas`
    pub fn add(&mut self, linha: usize, coluna: usize, delta: i128) {
        if linha >= self.linhas || coluna >= self.colunas {
            return;
        }

        let mut r = linha + 1;
        while r <= self.linhas {
            // Condição de saída: `c` avança enquanto `c <= self.colunas`
            let mut c = coluna + 1;
            while c <= self.colunas {
                let pos = self.idx(r, c);
                self.arvore[pos] += delta;
                c += c.isolate_lowest_one();
            }
            r += r.isolate_lowest_one();
        }
    }

    // Soma acumulada da submatriz [0..=linha, 0..=coluna]
    // Condição de saída: `r` recua enquanto `r > 0`
    pub fn prefix_sum(&self, linha: usize, coluna: usize) -> i128 {
        if self.linhas == 0 || self.colunas == 0 || linha >= self.linhas || coluna >= self.colunas {
            return 0;
        }

        let mut soma: i128 = 0;
        let mut r = linha + 1;
        while r > 0 {
            // Condição de saída: `c` recua enquanto `c > 0`
            let mut c = coluna + 1;
            while c > 0 {
                soma += self.arvore[self.idx(r, c)];
                c -= c.isolate_lowest_one();
            }
            r -= r.isolate_lowest_one();
        }
        soma
    }

    // Soma na submatriz [r1..=r2, c1..=c2] via inclusão-exclusão 2D
    pub fn range_sum(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> i128 {
        if r1 > r2 || c1 > c2 || r2 >= self.linhas || c2 >= self.colunas {
            return 0;
        }

        let total = self.prefix_sum(r2, c2);
        let acima = if r1 > 0 {
            self.prefix_sum(r1 - 1, c2)
        } else {
            0
        };
        let esquerda = if c1 > 0 {
            self.prefix_sum(r2, c1 - 1)
        } else {
            0
        };
        let sobreposicao = if r1 > 0 && c1 > 0 {
            self.prefix_sum(r1 - 1, c1 - 1)
        } else {
            0
        };

        total - acima - esquerda + sobreposicao
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_fenwick_tree_2d() {
        let grade = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        let mut bit = FenwickTree2D::from_matrix(&grade);

        assert_eq!(bit.prefix_sum(0, 0), 1);
        assert_eq!(bit.prefix_sum(1, 1), 1 + 2 + 4 + 5);
        assert_eq!(bit.range_sum(1, 1, 2, 2), 5 + 6 + 8 + 9);

        bit.add(1, 1, 10);
        assert_eq!(bit.range_sum(1, 1, 2, 2), 15 + 6 + 8 + 9);
        assert_eq!(bit.range_sum(0, 0, 0, 2), 6);
    }
}
