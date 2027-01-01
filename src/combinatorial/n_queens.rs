/// N-Rainhas por backtracking: posiciona `n` rainhas em um tabuleiro n x n
/// sem que duas se ataquem.
///
/// Cada solução é um vetor em que `s[linha]` é a coluna da rainha.
///
/// ```
/// use estruturas_de_dados2::combinatorial::n_queens;
///
/// assert_eq!(n_queens(4), vec![vec![1, 3, 0, 2], vec![2, 0, 3, 1]]);
/// ```
pub fn n_queens(n: usize) -> Vec<Vec<usize>> {
    let mut board = Board {
        cols: vec![false; n],
        diag: vec![false; 2 * n],
        anti: vec![false; 2 * n],
        queens: Vec::with_capacity(n),
    };
    let mut solutions = Vec::new();
    place(n, &mut board, &mut solutions);
    solutions
}

/// Casas já atacadas, para testar cada posição em O(1).
struct Board {
    cols: Vec<bool>,
    diag: Vec<bool>, // diagonal: linha + coluna
    anti: Vec<bool>, // antidiagonal: linha + n - coluna
    queens: Vec<usize>,
}

fn place(n: usize, b: &mut Board, solutions: &mut Vec<Vec<usize>>) {
    let row = b.queens.len();
    if row == n {
        solutions.push(b.queens.clone());
        return;
    }
    for col in 0..n {
        let (d, a) = (row + col, row + n - col);
        if b.cols[col] || b.diag[d] || b.anti[a] {
            continue; // poda: posição atacada
        }
        // escolhe
        (b.cols[col], b.diag[d], b.anti[a]) = (true, true, true);
        b.queens.push(col);
        // explora
        place(n, b, solutions);
        // desfaz (backtrack)
        b.queens.pop();
        (b.cols[col], b.diag[d], b.anti[a]) = (false, false, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid(s: &[usize]) -> bool {
        (0..s.len()).all(|i| (i + 1..s.len()).all(|j| s[i] != s[j] && s[i].abs_diff(s[j]) != j - i))
    }

    #[test]
    fn melhor_caso_uma_rainha() {
        assert_eq!(n_queens(1), vec![vec![0]]);
    }

    #[test]
    fn sem_solucao() {
        assert!(n_queens(2).is_empty());
        assert!(n_queens(3).is_empty());
    }

    // maior entrada testada: a árvore de busca cresce de forma fatorial
    #[test]
    fn pior_caso_oito_rainhas() {
        let solutions = n_queens(8);
        assert_eq!(solutions.len(), 92);
        assert!(solutions.iter().all(|s| is_valid(s)));
    }
}
