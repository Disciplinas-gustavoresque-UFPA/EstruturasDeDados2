//! Funções de apoio usadas pelas medidas do módulo.
//!
//! Este arquivo não calcula nenhuma estatística. Ele guarda as regras que,
//! sem ele, se repetiriam em quase todos os outros arquivos:
//!
//! - conferir se uma lista pode ser usada nos cálculos;
//! - fazer uma cópia ordenada da lista (ou dos pares (x, y), para a
//!   correlação de Kendall), usando o `merge_sort` da própria biblioteca
//!   (`src/sorting/merge_sort.rs`);
//! - achar um valor pela posição que ele teria na lista ordenada, **sem**
//!   ordenar, usando o `quickselect` da própria biblioteca
//!   (`src/searching/quickselect.rs`);
//! - (só nos testes) comparar dois números decimais com tolerância.

use std::cmp::Ordering;

use crate::searching::{min, quickselect};
use crate::sorting::merge_sort;

/// Confere se a lista pode ser usada nos cálculos.
///
/// Uma lista é **válida** quando:
///
/// - não está vazia; e
/// - todos os valores são números finitos: nenhum `NaN` ("não é um
///   número") e nenhum infinito.
///
/// # Complexidade
///
/// - Tempo: O(n). Olha cada valor uma vez.
/// - Espaço: O(1). Não guarda nada além da resposta.
pub(super) fn is_valid(data: &[f64]) -> bool {
    // A lista não pode estar vazia, e todos (`all`) os valores precisam ser
    // finitos. O `all` para no primeiro valor que falhar.
    !data.is_empty() && data.iter().all(|value| value.is_finite())
}

/// Um número decimal "embrulhado", para poder ser usado pelo `merge_sort`, pelo
/// `quickselect` e pelo `min` da biblioteca.
///
/// # Por que o embrulho é necessário
///
/// Essas funções da biblioteca (em `src/sorting` e `src/searching`) aceitam
/// qualquer tipo que possa ser copiado (`Copy`) e que tenha uma **ordem
/// total** (`Ord`): para quaisquer dois valores a e b, ou a < b, ou a > b, ou
/// a = b. O `f64` pode ser copiado, mas não tem a ordem total, por causa do
/// `NaN`, que não é menor, nem maior, nem igual a nada (nem a ele mesmo).
///
/// Aqui só ordenamos listas **já conferidas** por `is_valid` (sem `NaN` e sem
/// infinito). Nelas, a ordem é total. O embrulho é a forma de **prometer**
/// isso ao Rust: ele implementa a comparação "à mão", com `<` e `>`.
// Como ler as próximas linhas:
// - `struct Sortable(f64)` cria um tipo novo que guarda um único `f64`.
//   O número guardado é acessado com `.0` (o "campo número 0").
// - `#[derive(Clone, Copy, PartialEq)]` pede ao Rust para gerar sozinho três
//   habilidades simples: copiar o embrulho (Clone e Copy, que o `merge_sort`
//   exige), como se copia um número, e comparar dois embrulhos com `==`
//   (PartialEq).
#[derive(Clone, Copy, PartialEq)]
struct Sortable(f64);

// Cada `impl ... for Sortable` abaixo "ensina" uma habilidade ao embrulho.
// No Rust, essas habilidades se chamam *traits*: são contratos do tipo
// "eu sei me comparar". O `merge_sort` exige que o tipo cumpra o contrato
// `Ord` (ordem total), que por sua vez exige `Eq` e `PartialOrd`.

/// A igualdade do embrulho é total, porque ele só guarda números conferidos.
// `Eq` não tem nada para escrever: é só a promessa de que todo valor é igual
// a si mesmo, o que vale porque aqui nunca há NaN.
impl Eq for Sortable {}

/// Comparação parcial: aqui ela nunca falha, então devolve sempre a total.
impl PartialOrd for Sortable {
    // `partial_cmp` responde `Some(resultado)` ou `None` (quando não dá para
    // comparar). Como sempre dá, ela só repassa a resposta de `cmp`, abaixo.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A comparação total, escrita à mão: menor, maior ou igual.
impl Ord for Sortable {
    // `self` é este embrulho e `other` é o outro. A resposta é um `Ordering`:
    // `Less` (menor), `Greater` (maior) ou `Equal` (igual).
    fn cmp(&self, other: &Self) -> Ordering {
        if self.0 < other.0 {
            Ordering::Less
        } else if self.0 > other.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

/// Devolve uma **cópia** da lista em ordem crescente.
///
/// A lista original não é alterada: quem chamou a função continua com os
/// seus dados na ordem em que estavam.
///
/// A ordenação é feita pelo `merge_sort` da própria biblioteca
/// (`src/sorting/merge_sort.rs`), com os valores "embrulhados" em
/// `Sortable` (veja acima por quê).
///
/// Quem chama deve passar uma lista já conferida por `is_valid`.
///
/// # Complexidade
///
/// - Tempo: O(n log n). Embrulhar e desembrulhar são uma passada cada, O(n);
///   o `merge_sort` custa O(n log n), pela recorrência
///   T(n) = 2T(n/2) + n. A parcela maior é a que manda.
/// - Espaço: O(n), o tamanho das cópias.
pub(super) fn sorted_copy(data: &[f64]) -> Vec<f64> {
    // Passo 1: copiar a lista, embrulhando cada valor.
    let mut wrapped = wrapped_copy(data);

    // Passo 2: ordenar a cópia com o merge_sort da biblioteca.
    merge_sort(&mut wrapped);

    // Passo 3: desembrulhar, já em ordem crescente.
    wrapped.iter().map(|item| item.0).collect()
}

/// Devolve uma **cópia** dos pares `(x[i], y[i])` em ordem crescente de x e,
/// quando x empata, em ordem crescente de y.
///
/// É o primeiro passo da correlação de Kendall (`kendall.rs`). As listas
/// originais não são alteradas.
///
/// A ordenação é a mesma de [`sorted_copy`]: o `merge_sort` da biblioteca,
/// agora com **pares** de valores embrulhados. O Rust compara dois pares pelo
/// primeiro valor e, se eles forem iguais, pelo segundo (a ordem "de
/// dicionário"), e é essa a ordem que o Kendall precisa: com y crescente
/// dentro de cada bloco de x igual, um par empatado em x nunca aparece como
/// inversão de y.
///
/// Quem chama deve passar duas listas do mesmo tamanho, já conferidas por
/// `is_valid`.
///
/// # Complexidade
///
/// - Tempo: O(n log n), a do `merge_sort`.
/// - Espaço: O(n), o tamanho das cópias.
pub(super) fn sorted_pairs(x: &[f64], y: &[f64]) -> Vec<(f64, f64)> {
    // Passo 1: formar os pares (x[i], y[i]), embrulhando cada valor.
    let mut wrapped: Vec<(Sortable, Sortable)> = x
        .iter()
        .zip(y)
        .map(|(&a, &b)| (Sortable(a), Sortable(b)))
        .collect();

    // Passo 2: ordenar a cópia com o merge_sort da biblioteca.
    merge_sort(&mut wrapped);

    // Passo 3: desembrulhar os dois valores de cada par.
    wrapped.iter().map(|&(a, b)| (a.0, b.0)).collect()
}

/// Devolve os valores das posições `k` e `k + 1` que a lista teria **se
/// fosse ordenada**, sem ordenar a lista inteira.
///
/// Se `k` é a última posição, não existe vizinho à direita, e o segundo valor
/// devolvido é o próprio valor da posição `k`.
///
/// A lista original não é alterada. Quem chama deve passar uma lista já
/// conferida por `is_valid` e um `k` menor que o tamanho dela.
///
/// # Como funciona
///
/// 1. O `quickselect` da biblioteca coloca na posição `k` o valor certo e
///    deixa à direita dele só valores maiores ou iguais.
/// 2. O valor da posição `k + 1` é, então, o **menor** valor dessa parte da
///    direita, achado pelo `min` da biblioteca.
///
/// # Complexidade
///
/// - Tempo: O(n). Embrulhar (O(n)) + `quickselect` (O(n) no pior caso) +
///   `min` (O(n)).
/// - Espaço: O(n), o tamanho da cópia.
pub(super) fn select_with_next(data: &[f64], k: usize) -> (f64, f64) {
    // Passo 1: copiar a lista, embrulhando cada valor.
    let mut wrapped = wrapped_copy(data);

    // Passos 2 e 3, na cópia.
    select_with_next_in(&mut wrapped, k)
}

/// Faz o mesmo que [`select_with_next`] para **duas** posições, `k1` e `k2`,
/// copiando a lista uma vez só.
///
/// Funciona porque o `quickselect` só troca valores de lugar: depois da
/// primeira busca, a cópia continua tendo exatamente os mesmos valores, e a
/// segunda busca pode ser feita nela.
///
/// # Complexidade
///
/// - Tempo: O(n). Uma cópia (O(n)) + duas buscas de O(n) cada.
/// - Espaço: O(n), uma cópia só.
pub(super) fn select_two_with_next(data: &[f64], k1: usize, k2: usize) -> ((f64, f64), (f64, f64)) {
    let mut wrapped = wrapped_copy(data);
    let first = select_with_next_in(&mut wrapped, k1);
    let second = select_with_next_in(&mut wrapped, k2);
    (first, second)
}

/// Os passos 2 e 3 de [`select_with_next`], numa cópia já embrulhada.
/// A cópia muda de ordem (o `quickselect` troca valores de lugar).
fn select_with_next_in(wrapped: &mut [Sortable], k: usize) -> (f64, f64) {
    // Passo 2: o valor da posição k, como se a lista estivesse ordenada.
    let at_k = quickselect(wrapped, k).expect("k é uma posição da lista").0;

    // Passo 3: o vizinho da direita é o menor valor depois da posição k.
    let next = match min(&wrapped[k + 1..]) {
        Some(item) => item.0,
        None => at_k,
    };

    (at_k, next)
}

/// Copia a lista, embrulhando cada valor em `Sortable`.
fn wrapped_copy(data: &[f64]) -> Vec<Sortable> {
    data.iter().map(|&value| Sortable(value)).collect()
}

/// (Só nos testes.) Confere se `obtained` está perto de `expected`.
///
/// O computador erra na 16ª casa decimal: por exemplo, `0.1 + 0.2` dá
/// `0.30000000000000004`. Por isso os testes não exigem igualdade exata:
/// aceitam uma diferença menor que `0.000000001`.
///
/// Se a função testada responder `None` onde se esperava um número, o teste
/// falha com uma mensagem clara.
#[cfg(test)]
pub(super) fn assert_close(obtained: Option<f64>, expected: f64) {
    const TOLERANCE: f64 = 1e-9;
    match obtained {
        Some(value) => assert!(
            (value - expected).abs() < TOLERANCE,
            "esperado {expected}, obtido {value}: a diferença passou de {TOLERANCE}"
        ),
        None => panic!("esperado {expected}, mas a função respondeu None"),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_valid, select_with_next, sorted_copy, sorted_pairs};

    #[test]
    fn test_select_with_next_agrees_with_sorted_copy() {
        // Para cada posição k, o quickselect tem que achar os mesmos valores
        // que a lista ordenada pelo merge_sort mostra nas posições k e k + 1.
        let data = [3.5, -2.25, 0.0, 3.5, 10.0, -7.75, 0.1, 3.5, -2.25];
        let sorted = sorted_copy(&data);
        for k in 0..data.len() {
            let next = if k + 1 < data.len() {
                sorted[k + 1]
            } else {
                sorted[k]
            };
            assert_eq!(select_with_next(&data, k), (sorted[k], next));
        }
        // A lista original não muda.
        assert_eq!(data, [3.5, -2.25, 0.0, 3.5, 10.0, -7.75, 0.1, 3.5, -2.25]);
    }

    #[test]
    fn test_is_valid() {
        // Uma lista comum é válida.
        assert!(is_valid(&[2.0, 4.0, 4.0]));
        // Lista vazia, com NaN ou com infinito não é válida.
        assert!(!is_valid(&[]));
        assert!(!is_valid(&[1.0, f64::NAN]));
        assert!(!is_valid(&[1.0, f64::INFINITY]));
        assert!(!is_valid(&[f64::NEG_INFINITY, 1.0]));
    }

    #[test]
    fn test_sorted_copy_keeps_original() {
        // A cópia sai ordenada...
        let data = [9.0, 2.0, 5.0];
        assert_eq!(sorted_copy(&data), vec![2.0, 5.0, 9.0]);
        // ...e a lista original continua na ordem de antes.
        assert_eq!(data, [9.0, 2.0, 5.0]);
    }

    #[test]
    fn test_sorted_copy_with_decimals_negatives_and_repeats() {
        // O merge_sort da biblioteca, com o embrulho, ordena decimais,
        // negativos e valores repetidos.
        let data = [3.5, -2.25, 0.0, 3.5, 10.0, -7.75, 0.1];
        assert_eq!(
            sorted_copy(&data),
            vec![-7.75, -2.25, 0.0, 0.1, 3.5, 3.5, 10.0]
        );
    }

    #[test]
    fn test_sorted_pairs_orders_by_x_then_y() {
        // Os pares saem em ordem crescente de x; quando x empata, de y.
        let x = [3.0, 1.0, 3.0, 1.0];
        let y = [1.0, 5.0, 0.0, 2.0];
        assert_eq!(
            sorted_pairs(&x, &y),
            vec![(1.0, 2.0), (1.0, 5.0), (3.0, 0.0), (3.0, 1.0)]
        );
        // As listas originais continuam na ordem de antes.
        assert_eq!(x, [3.0, 1.0, 3.0, 1.0]);
        assert_eq!(y, [1.0, 5.0, 0.0, 2.0]);
    }

    #[test]
    fn test_sorted_copy_single_value() {
        assert_eq!(sorted_copy(&[5.0]), vec![5.0]);
    }
}
