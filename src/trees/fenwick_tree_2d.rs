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

    /// Constrói a árvore a partir de uma matriz retangular.
    ///
    /// # Panics
    /// Entra em pânico se as linhas tiverem tamanhos diferentes.
    /// Use `try_from_matrix` para tratar esse erro sem interromper a execução.
    pub fn from_matrix(matriz: &[Vec<i64>]) -> Self {
        Self::try_from_matrix(matriz).expect("matriz inválida")
    }

    /// Retorna um erro se as linhas tiverem tamanhos diferentes.
    pub fn try_from_matrix(matriz: &[Vec<i64>]) -> Result<Self, &'static str> {
        let linhas = matriz.len();
        let colunas = matriz.first().map_or(0, Vec::len);

        if matriz.iter().any(|linha| linha.len() != colunas) {
            return Err("todas as linhas devem ter o mesmo número de colunas");
        }

        let mut bit = Self::new(linhas, colunas);

        for (r, linha) in matriz.iter().enumerate() {
            for (c, &val) in linha.iter().enumerate() {
                if val != 0 {
                    bit.add(r, c, val as i128);
                }
            }
        }
        Ok(bit)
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

    /// Soma `delta` à célula. Ignora coordenadas fora da grade.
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

    /// Soma o retângulo de (0, 0) até (linha, coluna), inclusive.
    /// Retorna 0 se a grade estiver vazia ou a coordenada for inválida.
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

    /// Soma o retângulo inclusivo via inclusão-exclusão 2D.
    /// Retorna 0 se os limites estiverem invertidos ou fora da grade.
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

    #[test]
    fn testa_matriz_vazia() {
        let mut bit = FenwickTree2D::from_matrix(&[]);
        assert_eq!((bit.linhas(), bit.colunas()), (0, 0));
        bit.add(0, 0, 5);
        assert_eq!(bit.prefix_sum(0, 0), 0);
        assert_eq!(bit.range_sum(0, 0, 0, 0), 0);

        let sem_colunas = FenwickTree2D::from_matrix(&[vec![], vec![]]);
        assert_eq!((sem_colunas.linhas(), sem_colunas.colunas()), (2, 0));
        assert_eq!(sem_colunas.prefix_sum(1, 0), 0);
    }

    #[test]
    fn testa_matriz_retangular() {
        let mut bit = FenwickTree2D::from_matrix(&[vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!((bit.linhas(), bit.colunas()), (2, 3));
        assert_eq!(bit.prefix_sum(1, 2), 21);
        assert_eq!(bit.range_sum(0, 1, 1, 2), 16);
        bit.add(1, 2, -4);
        assert_eq!(bit.range_sum(1, 2, 1, 2), 2);
        assert_eq!(bit.prefix_sum(1, 2), 17);
    }

    #[test]
    fn testa_limites_invalidos() {
        let mut bit = FenwickTree2D::from_matrix(&[vec![1, 2], vec![3, 4]]);
        bit.add(2, 0, 10);
        bit.add(0, 2, 10);
        assert_eq!(bit.prefix_sum(1, 1), 10);
        assert_eq!(bit.prefix_sum(2, 0), 0);
        assert_eq!(bit.prefix_sum(0, 2), 0);
        assert_eq!(bit.range_sum(0, 0, 2, 1), 0);
        assert_eq!(bit.range_sum(0, 0, 1, 2), 0);
        assert_eq!(bit.range_sum(1, 0, 0, 1), 0);
        assert_eq!(bit.range_sum(0, 1, 1, 0), 0);
    }

    #[test]
    fn testa_matrizes_irregulares() {
        assert!(FenwickTree2D::try_from_matrix(&[vec![1], vec![2, 3]]).is_err());
        assert!(FenwickTree2D::try_from_matrix(&[vec![1, 2], vec![3]]).is_err());
        assert!(FenwickTree2D::try_from_matrix(&[vec![], vec![1]]).is_err());
    }

    #[test]
    #[should_panic(expected = "mesmo número de colunas")]
    fn testa_from_matrix_rejeita_linha_maior() {
        FenwickTree2D::from_matrix(&[vec![1], vec![2, 3]]);
    }
}
