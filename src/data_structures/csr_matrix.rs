#![doc = include_str!("../../docs/data_structures/csr_matrix.md")]

use std::fmt;

/// Falhas de construção ou de multiplicação de uma matriz CSR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsrError {
    /// Uma das triplas fica fora das dimensões declaradas.
    OutOfBounds(usize, usize),
    /// A mesma coordenada aparece mais de uma vez, inclusive com valor zero.
    Duplicate(usize, usize),
    /// O tamanho necessário excede o limite de representação ou a reserva falhou.
    Capacity,
    /// O comprimento do vetor difere do número de colunas.
    DimensionMismatch,
    /// Um produto ou soma parcial excedeu o intervalo de `i64` nesta linha.
    Overflow(usize),
}

impl fmt::Display for CsrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds(i, j) => write!(f, "coordenada ({i}, {j}) fora da matriz"),
            Self::Duplicate(i, j) => write!(f, "coordenada ({i}, {j}) duplicada"),
            Self::Capacity => write!(f, "capacidade indisponível"),
            Self::DimensionMismatch => write!(f, "comprimento do vetor incompatível"),
            Self::Overflow(i) => write!(f, "overflow no produto da linha {i}"),
        }
    }
}

impl std::error::Error for CsrError {}

fn reserved<T>(len: usize) -> Result<Vec<T>, CsrError> {
    let mut buffer = Vec::new();
    buffer
        .try_reserve_exact(len)
        .map_err(|_| CsrError::Capacity)?;
    Ok(buffer)
}

/// Matriz estática de inteiros de 64 bits, comprimida por linhas.
#[derive(Debug)]
pub struct CsrMatrix {
    rows: usize,
    cols: usize,
    values: Vec<i64>,
    col_indices: Vec<usize>,
    row_ptr: Vec<usize>,
}

impl CsrMatrix {
    /// Consome triplas em qualquer ordem, com coordenadas a partir de zero.
    /// Valida inclusive os zeros explícitos e armazena apenas os valores não nulos.
    ///
    /// # Errors
    ///
    /// Pode retornar [`CsrError::OutOfBounds`], [`CsrError::Duplicate`] ou
    /// [`CsrError::Capacity`]. Ambas as dimensões admitem zero.
    pub fn from_triplets(
        rows: usize,
        cols: usize,
        mut triplets: Vec<(usize, usize, i64)>,
    ) -> Result<Self, CsrError> {
        let ptr_len = rows.checked_add(1).ok_or(CsrError::Capacity)?;
        triplets.sort_unstable_by_key(|&(i, j, _)| (i, j));
        let mut previous = None;
        let mut nnz = 0;
        for &(i, j, value) in &triplets {
            if i >= rows || j >= cols {
                return Err(CsrError::OutOfBounds(i, j));
            }
            if previous == Some((i, j)) {
                return Err(CsrError::Duplicate(i, j));
            }
            previous = Some((i, j));
            nnz += usize::from(value != 0);
        }

        let mut row_ptr = reserved(ptr_len)?;
        let mut col_indices = reserved(nnz)?;
        let mut values = reserved(nnz)?;
        for (i, j, value) in triplets {
            if value != 0 {
                // Linhas saltadas compartilham o limite da próxima linha ocupada.
                row_ptr.resize(i + 1, values.len());
                col_indices.push(j);
                values.push(value);
            }
        }
        row_ptr.resize(ptr_len, values.len());
        Ok(Self {
            rows,
            cols,
            values,
            col_indices,
            row_ptr,
        })
    }

    /// Número de linhas em tempo constante.
    pub fn nrows(&self) -> usize {
        self.rows
    }

    /// Número de colunas em tempo constante.
    pub fn ncols(&self) -> usize {
        self.cols
    }

    /// Quantidade de valores não nulos em tempo constante.
    pub fn nnz(&self) -> usize {
        self.values.len()
    }

    /// Busca binária na linha. Devolve zero para uma ausência válida e
    /// `None` para uma coordenada fora das dimensões.
    pub fn get(&self, row: usize, col: usize) -> Option<i64> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        let mut lo = self.row_ptr[row];
        let mut hi = self.row_ptr[row + 1];
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match self.col_indices[mid].cmp(&col) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(self.values[mid]),
            }
        }
        Some(0)
    }

    /// Itera em ordem crescente de coluna sobre os pares (coluna, valor).
    /// Uma linha válida vazia gera um iterador vazio. Índice inválido gera `None`.
    pub fn row(&self, row: usize) -> Option<impl ExactSizeIterator<Item = (usize, i64)> + '_> {
        if row >= self.rows {
            return None;
        }
        let entries = self.row_ptr[row]..self.row_ptr[row + 1];
        Some(
            self.col_indices[entries.clone()]
                .iter()
                .copied()
                .zip(self.values[entries].iter().copied()),
        )
    }

    /// Calcula o produto por um vetor denso, acumulando em ordem de coluna.
    ///
    /// # Errors
    ///
    /// [`CsrError::DimensionMismatch`] exige que o vetor tenha `ncols()` entradas.
    /// [`CsrError::Capacity`] indica falha de reserva da saída.
    /// [`CsrError::Overflow`] identifica a primeira linha com produto ou soma parcial
    /// fora de `i64`, mesmo que termos posteriores pudessem cancelar o excesso.
    pub fn mul_vector(&self, vector: &[i64]) -> Result<Vec<i64>, CsrError> {
        if vector.len() != self.cols {
            return Err(CsrError::DimensionMismatch);
        }
        let mut result = reserved(self.rows)?;
        for (row, bounds) in self.row_ptr.windows(2).enumerate() {
            let mut sum = 0_i64;
            for k in bounds[0]..bounds[1] {
                let term = self.values[k]
                    .checked_mul(vector[self.col_indices[k]])
                    .ok_or(CsrError::Overflow(row))?;
                sum = sum.checked_add(term).ok_or(CsrError::Overflow(row))?;
            }
            result.push(sum);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limites_e_linhas_vazias_na_conversao() {
        let a = CsrMatrix::from_triplets(5, 4, vec![(3, 2, -5), (1, 3, 7), (4, 1, 0), (1, 0, -2)])
            .unwrap();
        assert_eq!((a.nrows(), a.ncols(), a.nnz()), (5, 4, 3));
        assert_eq!(a.row_ptr, [0, 0, 2, 2, 3, 3]);
        assert_eq!(a.col_indices, [0, 3, 2]);
        assert_eq!(a.values, [-2, 7, -5]);
        assert_eq!(a.row(2).unwrap().len(), 0);
        assert_eq!(a.get(1, 3), Some(7));
        assert_eq!(a.get(1, 1), Some(0));
        assert_eq!(a.mul_vector(&[3, 0, -2, 2]), Ok(vec![0, 8, 0, 10, 0]));
    }

    #[test]
    fn duplicatas_e_coordenadas_invalidas_inclusive_zeros() {
        for (v, w) in [(0, 0), (0, 2), (-3, 0), (2, -2)] {
            let result = CsrMatrix::from_triplets(1, 3, vec![(0, 2, v), (0, 0, 8), (0, 2, w)]);
            assert_eq!(result.unwrap_err(), CsrError::Duplicate(0, 2));
        }
        for (i, j) in [(2, 0), (0, 3), (usize::MAX, 1), (1, usize::MAX)] {
            assert_eq!(
                CsrMatrix::from_triplets(2, 3, vec![(i, j, 0)]).unwrap_err(),
                CsrError::OutOfBounds(i, j)
            );
        }
        let a = CsrMatrix::from_triplets(2, 3, vec![]).unwrap();
        assert_eq!(a.get(0, 3), None);
        assert_eq!(a.get(usize::MAX, 0), None);
        assert_eq!(a.get(0, usize::MAX), None);
        assert!(a.row(2).is_none());
        assert!(a.row(usize::MAX).is_none());
    }

    #[test]
    fn dimensoes_extremas_sem_produto_das_dimensoes() {
        for rows in [usize::MAX, usize::MAX - 1] {
            assert_eq!(
                CsrMatrix::from_triplets(rows, 0, vec![]).unwrap_err(),
                CsrError::Capacity
            );
        }
        let last = usize::MAX - 1;
        let a = CsrMatrix::from_triplets(40_000, usize::MAX, vec![(39_999, last, -7), (0, 1, 4)])
            .unwrap();
        assert_eq!(a.nnz(), 2);
        assert_eq!(a.row_ptr.len(), 40_001);
        assert_eq!(a.row(39_999).unwrap().collect::<Vec<_>>(), [(last, -7)]);
        assert_eq!(a.get(39_999, last), Some(-7));
        assert_eq!(a.get(39_999, usize::MAX), None);
    }

    #[test]
    fn dimensao_do_vetor_e_overflow_intermediario() {
        let a =
            CsrMatrix::from_triplets(2, 3, vec![(1, 0, i64::MAX), (1, 1, 1), (1, 2, -1)]).unwrap();
        for x in [&[][..], &[0; 4][..]] {
            assert_eq!(a.mul_vector(x), Err(CsrError::DimensionMismatch));
        }
        // A soma matemática caberia após cancelamento, mas a segunda parcela excede i64.
        assert_eq!(a.mul_vector(&[1, 1, 1]), Err(CsrError::Overflow(1)));
        assert_eq!(a.mul_vector(&[2, 0, 0]), Err(CsrError::Overflow(1)));
        assert_eq!(a.mul_vector(&[1, 0, 0]), Ok(vec![0, i64::MAX]));
        let b = CsrMatrix::from_triplets(1, 1, vec![(0, 0, i64::MIN)]).unwrap();
        assert_eq!(b.mul_vector(&[-1]), Err(CsrError::Overflow(0)));
        assert_eq!(b.mul_vector(&[1]), Ok(vec![i64::MIN]));
    }

    #[test]
    fn consulta_em_linha_longa_com_lacunas() {
        let entries = (0..1024).rev().map(|j| (0, 2 * j, j as i64 + 1)).collect();
        let a = CsrMatrix::from_triplets(1, 2048, entries).unwrap();
        for j in 0..1024 {
            assert_eq!(a.get(0, 2 * j), Some(j as i64 + 1));
            assert_eq!(a.get(0, 2 * j + 1), Some(0));
        }
    }

    #[test]
    fn comparacao_exaustiva_com_modelo_denso() {
        let mut cases = 0;
        for m in 0..=3 {
            for n in 0..=3 {
                if m * n > 6 {
                    continue;
                }
                let x: Vec<i64> = (0..n).map(|j| 2 * j as i64 - 3).collect();
                for mut code in 0..3_usize.pow((m * n) as u32) {
                    let mut dense = vec![vec![0_i64; n]; m];
                    let mut entries = Vec::new();
                    for (i, row) in dense.iter_mut().enumerate() {
                        for (j, cell) in row.iter_mut().enumerate() {
                            *cell = (code % 3) as i64 - 1;
                            code /= 3;
                            if *cell != 0 || (i + j) % 2 == 0 {
                                entries.push((i, j, *cell));
                            }
                        }
                    }
                    entries.reverse();
                    let a = CsrMatrix::from_triplets(m, n, entries).unwrap();
                    assert_eq!((a.nrows(), a.ncols()), (m, n));
                    let mut expected_ptr = vec![0];
                    let mut expected_cols = Vec::new();
                    let mut expected_values = Vec::new();
                    let mut product = Vec::new();
                    for (i, row) in dense.iter().enumerate() {
                        let nonzero: Vec<_> = row
                            .iter()
                            .copied()
                            .enumerate()
                            .filter(|&(_, v)| v != 0)
                            .collect();
                        assert_eq!(a.row(i).unwrap().collect::<Vec<_>>(), nonzero);
                        for (j, v) in nonzero {
                            expected_cols.push(j);
                            expected_values.push(v);
                        }
                        expected_ptr.push(expected_values.len());
                        for (j, &v) in row.iter().enumerate() {
                            assert_eq!(a.get(i, j), Some(v));
                        }
                        product.push(row.iter().zip(&x).map(|(v, w)| v * w).sum());
                    }
                    assert_eq!(a.row_ptr, expected_ptr);
                    assert_eq!(a.col_indices, expected_cols);
                    assert_eq!(a.values, expected_values);
                    assert_eq!(a.nnz(), expected_values.len());
                    assert_eq!(a.mul_vector(&x), Ok(product));
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 1621);
    }
}
