//! Reconstrução de uma maior subsequência comum (LCS) por Hirschberg.
//!
//! Para m e n elementos, realiza O(mn) comparações de igualdade. As linhas de
//! programação dinâmica ocupam O(min(m,n)); a pilha, O(log(max(m,n)+1));
//! a saída ocupa O(L), com L <= min(m,n). Não constrói a matriz m por n.
//! Custos de Eq e Clone dos elementos são adicionais.
//!
//! ```
//! use estruturas_de_dados2::alignment::hirschberg::longest_common_subsequence;
//! let a: Vec<char> = "ação".chars().collect();
//! let b: Vec<char> = "avião".chars().collect();
//! let result: String = longest_common_subsequence(&a, &b).into_iter().collect();
//! assert_eq!(result, "aão");
//! ```

/// Devolve uma LCS de duas fatias. É uma subsequência, não necessariamente
/// contígua. Aceita entradas vazias e escolhe uma solução determinística em
/// caso de empate, sem garantir a menor solução lexicográfica.
///
/// Para texto Unicode, passe `Vec<char>` para trabalhar por escalares, ou
/// `as_bytes()` para trabalhar por bytes. Não normaliza Unicode nem grafemas.
pub fn longest_common_subsequence<T: Eq + Clone>(left: &[T], right: &[T]) -> Vec<T> {
    let (long, short) = if left.len() >= right.len() {
        (left, right)
    } else {
        (right, left)
    };
    let mut output = Vec::new();
    reconstruct(long, short, &mut output);
    output
}

fn lengths<T: Eq>(a: &[T], b: &[T], reverse: bool) -> Vec<usize> {
    let mut row = vec![0; b.len() + 1];
    for ai in 0..a.len() {
        let x = &a[if reverse { a.len() - 1 - ai } else { ai }];
        let mut diagonal = 0;
        for bj in 0..b.len() {
            let y = &b[if reverse { b.len() - 1 - bj } else { bj }];
            let old = row[bj + 1];
            row[bj + 1] = if x == y {
                diagonal + 1
            } else {
                row[bj].max(old)
            };
            diagonal = old;
        }
    }
    row
}

fn reconstruct<T: Eq + Clone>(a: &[T], b: &[T], output: &mut Vec<T>) {
    if a.is_empty() || b.is_empty() {
        return;
    }
    if a.len() == 1 {
        if b.contains(&a[0]) {
            output.push(a[0].clone());
        }
        return;
    }
    let middle = a.len() / 2;
    // Solta as duas linhas antes da recursão: não acumula buffers na pilha.
    let cut = {
        let forward = lengths(&a[..middle], b, false);
        let backward = lengths(&a[middle..], b, true);
        let (mut best, mut cut) = (0, 0);
        for j in 0..=b.len() {
            let score = forward[j] + backward[b.len() - j];
            if score > best {
                best = score;
                cut = j;
            }
        }
        cut
    };
    reconstruct(&a[..middle], &b[..cut], output);
    reconstruct(&a[middle..], &b[cut..], output);
}

#[cfg(test)]
mod tests {
    use super::longest_common_subsequence as lcs;

    fn oracle(a: &[u8], b: &[u8]) -> usize {
        let mut matrix = vec![vec![0; b.len() + 1]; a.len() + 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                matrix[i + 1][j + 1] = if x == y {
                    matrix[i][j] + 1
                } else {
                    matrix[i][j + 1].max(matrix[i + 1][j])
                };
            }
        }
        matrix[a.len()][b.len()]
    }
    fn is_subsequence<T: Eq>(part: &[T], full: &[T]) -> bool {
        let mut matched = 0;
        for item in full {
            if matched < part.len() && item == &part[matched] {
                matched += 1;
            }
        }
        matched == part.len()
    }
    #[test]
    fn all_short_binary_pairs_against_full_matrix() {
        let mut words = Vec::new();
        for n in 0..=5 {
            for code in 0..1usize << n {
                words.push(
                    (0..n)
                        .map(|bit| ((code >> bit) & 1) as u8)
                        .collect::<Vec<_>>(),
                );
            }
        }
        for a in &words {
            for b in &words {
                let result = lcs(a, b);
                assert_eq!(result.len(), oracle(a, b), "{a:?}, {b:?}");
                assert!(is_subsequence(&result, a) && is_subsequence(&result, b));
            }
        }
    }
    #[test]
    fn unicode_owned_items_and_ties() {
        let a: Vec<_> = "a\u{301}🦀中\0a".chars().collect();
        let b: Vec<_> = "🦀a\u{301}\0中".chars().collect();
        let result = lcs(&a, &b);
        assert_eq!(result.len(), 3);
        assert!(is_subsequence(&result, &a) && is_subsequence(&result, &b));
        assert_eq!(lcs(&a, &b), result);
        let a = ["ab".to_owned(), "cd".to_owned(), "ef".to_owned()];
        let b = ["cd".to_owned(), "ef".to_owned()];
        assert_eq!(lcs(&a, &b), b);
    }
    #[test]
    fn unbalanced_repetitive_and_disjoint_inputs() {
        assert_eq!(lcs(&vec![7; 100_000], &[7, 7, 7]), vec![7; 3]);
        assert_eq!(lcs(&[7, 7, 7], &vec![7; 100_000]), vec![7; 3]);
        assert!(lcs(&vec![0; 1000], &vec![1; 1000]).is_empty());
        let values: Vec<_> = (0..512).collect();
        assert_eq!(lcs(&values, &values), values);
    }
}
