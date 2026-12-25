/// Ordena uma fatia em ordem crescente com Shell Sort.
///
/// Usa a sequência de Knuth (1, 4, 13, 40, ...) em ordem decrescente.
/// Cada passagem ordena por inserção as subsequências de índices separados
/// pelo intervalo atual. Na última passagem, o intervalo é 1.
///
/// O melhor caso requer Θ(n log n) comparações e o pior caso, O(n √n).
/// A ordenação usa O(1) de espaço auxiliar e não é estável.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados2::sorting::shell_sort;
///
/// let mut dados = [12, 34, 54, 2, 3];
/// shell_sort(&mut dados);
/// assert_eq!(dados, [2, 3, 12, 34, 54]);
///
/// let mut nomes = ["Zélia", "Ana", "Bia"].map(String::from);
/// shell_sort(&mut nomes);
/// assert_eq!(nomes, ["Ana", "Bia", "Zélia"]);
/// ```
///
/// Na raiz do projeto, use `cargo run --example shell_sort` para compilar e
/// executar o exemplo e `cargo test --lib sorting::shell_sort` para rodar os testes.
pub fn shell_sort<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    let mut gap = 1;
    while gap < n / 3 {
        gap = 3 * gap + 1;
    }

    while gap > 0 {
        for i in gap..n {
            let mut j = i;

            // Só escreve na fatia quando o par está fora de ordem.
            while j >= gap && arr[j - gap] > arr[j] {
                arr.swap(j - gap, j);
                j -= gap;
            }
        }

        gap /= 3;
    }
}

#[cfg(test)]
mod tests {
    use super::shell_sort;

    #[test]
    fn ordena_exemplo() {
        let mut dados = [12, 34, 54, 2, 3];
        shell_sort(&mut dados);
        assert_eq!(dados, [2, 3, 12, 34, 54]);
    }

    // A comparação com a ordenação padrão também detecta valores perdidos ou duplicados.
    fn conferir(entrada: &[i32]) {
        let mut esperado = entrada.to_vec();
        esperado.sort_unstable();

        let mut obtido = entrada.to_vec();
        shell_sort(&mut obtido);
        assert_eq!(obtido, esperado, "Entrada original: {entrada:?}");
    }

    #[test]
    fn aceita_vetor_vazio() {
        conferir(&[]);
    }

    #[test]
    fn preserva_elemento_unico() {
        conferir(&[42]);
    }

    #[test]
    fn preserva_ordem_crescente() {
        conferir(&[1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn ordena_sequencia_invertida() {
        conferir(&[8, 7, 6, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn preserva_repeticoes() {
        conferir(&[3, 1, 3, 2, 1, 2, 2]);
        conferir(&[5, 5, 5, 5]);
    }

    #[test]
    fn ordena_negativos_zero_e_extremos() {
        conferir(&[i32::MAX, -9, 0, -2, i32::MIN, 1]);
    }

    #[test]
    fn ordena_grupos_intercalados() {
        // Intercala as metades superior e inferior, ambas já ordenadas.
        conferir(&[9, 1, 10, 2, 11, 3, 12, 4, 13, 5, 14, 6, 15, 7, 16, 8]);
    }

    #[test]
    fn confere_todas_as_sequencias_curtas() {
        // Cada dígito em base 3 representa um valor entre -1 e 1.
        // De zero a oito posições, são 9.841 entradas possíveis.
        for tamanho in 0..=8 {
            for mut codigo in 0..3_i32.pow(tamanho) {
                let mut dados = vec![0; tamanho as usize];
                for valor in &mut dados {
                    *valor = codigo % 3 - 1;
                    codigo /= 3;
                }
                conferir(&dados);
            }
        }
    }

    #[test]
    fn ordena_strings_sem_copy() {
        let mut palavras = ["uva", "abacate", "banana", "uva"].map(String::from);
        shell_sort(&mut palavras);
        assert_eq!(palavras, ["abacate", "banana", "uva", "uva"]);
    }

    #[test]
    fn ordena_em_torno_dos_intervalos_de_knuth() {
        for tamanho in [4, 13, 40, 121, 364] {
            for n in tamanho - 1..=tamanho + 2 {
                let dados: Vec<_> = (0..n).map(|i| (i * 37) % n).collect();
                conferir(&dados);
            }
        }
    }
}
