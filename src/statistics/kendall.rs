//! # Mini-aula: a correlação de Kendall em 2 minutos
//!
//! **A pergunta.** Quando x aumenta, y também tende a aumentar? O Kendall
//! responde olhando só a **ordem** dos valores, nunca a distância entre eles.
//!
//! **A ideia: comparar as linhas duas a duas.** Em cada par de linhas, de uma
//! para a outra:
//!
//! ```text
//! (2, 10) → (5, 30)   x sobe e y sobe     concordante (C)
//! (2, 10) → (5, 4)    x sobe e y desce    discordante (D)
//! (2, 10) → (2, 30)   x não muda          empatado (não conta para nenhum lado)
//! ```
//!
//! **O número.** tau = (C − D) ÷ n₀, em que n₀ = n × (n − 1) ÷ 2 é o total de
//! pares. Vai de −1 (sempre em sentidos opostos) a 1 (sempre no mesmo
//! sentido); 0 quer dizer C = D, nenhuma tendência de subir ou descer junto.
//! Com empates, o tau-b troca n₀ por √((n₀ − n₁) × (n₀ − n₂)), que desconta
//! os pares empatados em x (n₁) e em y (n₂).
//!
//! **Um exemplo que dá para fazer de cabeça.**
//!
//! ```text
//! x = [1, 2, 3]
//! y = [1, 3, 2]
//!
//! linhas 1 e 2: x sobe, y sobe    → concordante
//! linhas 1 e 3: x sobe, y sobe    → concordante
//! linhas 2 e 3: x sobe, y desce   → discordante
//!
//! tau = (2 − 1) ÷ 3 = 0,33
//! ```
//!
//! **O problema e a solução.** Comparar todos os pares é um trabalho que
//! cresce como n²: com 1 milhão de linhas, são 5 × 10¹¹ pares. Knight (1966)
//! percebeu que, com as linhas em ordem de x (e, quando x empata, de y), um
//! par discordante é exatamente uma **inversão** de y (um valor maior que
//! aparece antes de um menor). E as inversões podem ser contadas durante um
//! merge sort, em n log n.
//!
//! **Como avaliar este arquivo.**
//!
//! - `kendall_tau_details`: a conta inteira, nos passos 0 a 4 comentados.
//! - `count_inversions`: o merge sort que conta as inversões (dá D).
//! - Os testes, no fim do arquivo, comparam o resultado com a força bruta
//!   (que olha cada par) em 597.861 combinações de listas pequenas, com
//!   muitos empates.

use super::helpers::{is_valid, sorted_pairs};

/// Calcula o **coeficiente de correlação de Kendall** (tau-b) entre duas
/// listas pareadas.
///
/// # O que é
///
/// Mede se x e y "andam juntos" olhando só a **ordem** dos valores, e não a
/// distância entre eles. Para cada par de observações i e j, a pergunta é:
/// de i para j, x e y mudam no mesmo sentido?
///
/// ```text
/// concordante: mudam no mesmo sentido     (x sobe e y sobe, ou os dois descem)
/// discordante: mudam em sentidos opostos  (um sobe e o outro desce)
/// empatado:    x ou y não muda            (o par não conta para nenhum lado)
/// ```
///
/// O resultado fica sempre entre −1 e 1:
///
/// ```text
///  1  → mesma ordem    (quanto maior x, maior y)
///  0  → nenhuma tendência
/// −1  → ordem inversa  (quanto maior x, menor y)
/// ```
///
/// Diferente da correlação de Pearson (`correlation`), que mede a relação
/// **linear**, o Kendall dá 1 para qualquer relação sempre crescente, como
/// y = x³ ou y = eˣ. Ele também sofre menos com valores extremos: trocar o
/// maior valor por um número enorme não muda a ordem, então não muda o
/// resultado.
///
/// # Fórmula
///
/// ```text
/// n₀ = n × (n − 1) ÷ 2    a quantidade de pares
/// C  = pares concordantes
/// D  = pares discordantes
/// n₁ = pares empatados em x
/// n₂ = pares empatados em y
///
/// tau-b = (C − D) ÷ √((n₀ − n₁) × (n₀ − n₂))
/// ```
///
/// Sem empates, n₁ = n₂ = 0, e a fórmula vira o tau original, (C − D) ÷ n₀.
/// Com empates, o denominador desconta os pares empatados (Kendall, 1945).
///
/// # Exemplo, passo a passo
///
/// Os mesmos dados do exemplo da correlação de Pearson:
///
/// ```text
/// x = [2, 4, 4, 5, 7, 9]
/// y = [1, 3, 2, 5, 6, 8]
///
/// n₀ = 6 × 5 ÷ 2 = 15 pares
/// o par formado por (4, 3) e (4, 2) está empatado em x: n₁ = 1, n₂ = 0
/// os outros 14 pares são concordantes:                  C = 14, D = 0
///
/// tau-b = (14 − 0) ÷ √((15 − 1) × (15 − 0)) = 14 ÷ √210 = 0,9661
/// ```
///
/// A correlação de Pearson desses dados é 0,9713.
///
/// # Como a conta é feita: o algoritmo de Knight
///
/// O jeito direto compara todos os n₀ pares, um trabalho que cresce como n².
/// Knight (1966) mostrou como fazer a mesma conta em n log n:
///
/// 1. **Ordenar os pares** (x, y) por x e, quando x empata, por y (com o
///    `merge_sort` da biblioteca). Nos blocos de valores iguais, contar os
///    pares empatados em x (n₁) e os empatados em x **e** em y (n₃). O
///    desempate por y é necessário: com y crescente dentro de cada bloco de x
///    igual, um par empatado em x nunca aparece como inversão no passo 2.
/// 2. **Contar as inversões de y.** Com x em ordem, um par i < j é
///    discordante exatamente quando `y[i] > y[j]`, o que se chama uma
///    **inversão** da sequência de y. As inversões são contadas enquanto y é
///    ordenado por intercalação (função `count_inversions`, abaixo). Isso dá D.
/// 3. **Contar os empates em y.** Com y já ordenado, os blocos de valores
///    iguais dão n₂.
/// 4. **Juntar.** Os pares que não empatam em nada são n₀ − n₁ − n₂ + n₃
///    (os empatados nos dois foram descontados duas vezes). Tirando os D
///    discordantes, sobram os concordantes:
///
/// ```text
/// C = n₀ − n₁ − n₂ + n₃ − D
/// ```
///
/// Exemplo do passo 2, sem empates:
///
/// ```text
/// x = [1, 2, 3, 4, 5]      (já em ordem)
/// y = [3, 1, 2, 5, 4]
///
/// inversões de y: (3, 1), (3, 2) e (5, 4)  → D = 3
/// C = 10 − 3 = 7
/// tau = (7 − 3) ÷ 10 = 0,4
/// ```
///
/// # Quando a resposta é `None`
///
/// - Nos mesmos casos da covariância: tamanhos diferentes, menos de 2 pares,
///   `NaN` ou infinito.
/// - Uma das listas é constante (todos os valores iguais): todos os pares
///   empatam nela, e o denominador é 0.
///
/// O 0 e o −0 contam como iguais (empate), e as listas recebidas não mudam.
///
/// Para ver também as contagens de pares (C, D, n₁, n₂ e n₃), use
/// [`kendall_tau_details`], que faz a mesma conta.
///
/// # Complexidade
///
/// - Tempo: Θ(n log n). As duas ordenações custam n log n cada, pela
///   recorrência T(n) = 2T(n/2) + n do merge sort; as contagens de empates são
///   passadas de n.
/// - Espaço: Θ(n). A cópia dos pares, a lista de y e a lista auxiliar da
///   intercalação.
///
/// A força bruta, que olha cada par, é Θ(n²). Ela está nos testes deste
/// arquivo, como referência para conferir esta função.
///
/// # Referências
///
/// - Kendall, M. G. (1938). A new measure of rank correlation. *Biometrika*,
///   30(1–2), 81–93.
/// - Kendall, M. G. (1945). The treatment of ties in ranking problems.
///   *Biometrika*, 33(3), 239–251.
/// - Knight, W. R. (1966). A computer method for calculating Kendall's tau
///   with ungrouped data. *Journal of the American Statistical Association*,
///   61(314), 436–439.
pub fn kendall_tau(x: &[f64], y: &[f64]) -> Option<f64> {
    // A conta inteira está em `kendall_tau_details`; aqui fica só o tau-b.
    kendall_tau_details(x, y).map(|result| result.tau_b)
}

/// O tau-b e as contagens de pares que levam a ele, devolvidos por
/// [`kendall_tau_details`].
///
/// Os campos seguem a notação da fórmula:
///
/// ```text
/// n₀ = pairs        C = concordant     n₁ = tied_x
///                   D = discordant     n₂ = tied_y
///                                      n₃ = tied_both
/// ```
///
/// Os pares empatados nas duas listas (n₃) também estão em n₁ e em n₂. Por
/// isso, C + D + n₁ + n₂ − n₃ = n₀.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KendallTau {
    /// O coeficiente tau-b, de −1 a 1.
    pub tau_b: f64,
    /// Quantos pares de valores (x, y) foram recebidos.
    pub n: usize,
    /// Quantos pares de observações dá para formar: n × (n − 1) ÷ 2 (n₀).
    pub pairs: u64,
    /// Pares concordantes: x e y mudam no mesmo sentido (C).
    pub concordant: u64,
    /// Pares discordantes: x e y mudam em sentidos opostos (D).
    pub discordant: u64,
    /// Pares empatados em x (n₁), incluindo os empatados nos dois.
    pub tied_x: u64,
    /// Pares empatados em y (n₂), incluindo os empatados nos dois.
    pub tied_y: u64,
    /// Pares empatados em x **e** em y ao mesmo tempo (n₃).
    pub tied_both: u64,
}

/// Faz a mesma conta de [`kendall_tau`] e devolve, além do tau-b, as
/// contagens de pares: concordantes, discordantes e empatados.
///
/// Serve para mostrar **de onde vem o número**. No exemplo de
/// [`kendall_tau`] (x = [2, 4, 4, 5, 7, 9], y = [1, 3, 2, 5, 6, 8]):
///
/// ```text
/// n = 6, n₀ = 15, C = 14, D = 0, n₁ = 1, n₂ = 0, n₃ = 0
/// tau-b = (14 − 0) ÷ √((15 − 1) × (15 − 0)) = 0,9661
/// ```
///
/// Responde `None` nos mesmos casos de [`kendall_tau`]. Tempo Θ(n log n) e
/// espaço Θ(n), como lá: as contagens já são calculadas no caminho.
pub fn kendall_tau_details(x: &[f64], y: &[f64]) -> Option<KendallTau> {
    // Passo 0: as listas precisam ter o mesmo tamanho, pelo menos 2 pares e
    // só números finitos (a mesma regra das outras medidas do módulo).
    if x.len() != y.len() || x.len() < 2 || !is_valid(x) || !is_valid(y) {
        return None;
    }
    let total_pairs = pairs_among(x.len());

    // Passo 1: ordenar os pares por x e, no empate, por y. Nos blocos de x
    // iguais estão os pares empatados em x; nos blocos de (x, y) iguais, os
    // empatados nos dois. (`|a, b| a.0 == b.0` compara só o x de dois pares.)
    let pairs = sorted_pairs(x, y);
    let tied_x = tied_pairs(&pairs, |a, b| a.0 == b.0);
    let tied_both = tied_pairs(&pairs, |a, b| a == b);

    // Passo 2: a sequência de y, na ordem dos pares, e as suas inversões.
    // Cada inversão é um par discordante. Depois disso, `ys` fica ordenada.
    let mut ys: Vec<f64> = pairs.iter().map(|&(_, b)| b).collect();
    let discordant = count_inversions(&mut ys);

    // Passo 3: com y ordenado, os blocos de y iguais dão os empatados em y.
    let tied_y = tied_pairs(&ys, |a, b| a == b);

    // Uma lista constante empata em todos os pares: o denominador seria 0.
    if tied_x == total_pairs || tied_y == total_pairs {
        return None;
    }

    // Passo 4: C = n₀ − n₁ − n₂ + n₃ − D. As somas vêm antes das subtrações
    // para a conta nunca passar por um número negativo (o u64 não aceita).
    let concordant = total_pairs + tied_both - tied_x - tied_y - discordant;

    // O produto do denominador é feito em f64: em u64, ele poderia estourar
    // (sem empates, a partir de n = 92.683). E √(a × a) dá exatamente a, então
    // listas na mesma ordem dão 1 exato.
    let not_tied_x = (total_pairs - tied_x) as f64;
    let not_tied_y = (total_pairs - tied_y) as f64;
    let tau = (concordant as f64 - discordant as f64) / (not_tied_x * not_tied_y).sqrt();

    // O arredondamento poderia passar um pouco de 1 (como 1,0000000000000002);
    // o limite corrige esse erro, como na correlação de Pearson.
    Some(KendallTau {
        tau_b: tau.clamp(-1.0, 1.0),
        n: x.len(),
        pairs: total_pairs,
        concordant,
        discordant,
        tied_x,
        tied_y,
        tied_both,
    })
}

/// Quantos pares dá para formar com `count` elementos: count × (count − 1) ÷ 2.
fn pairs_among(count: usize) -> u64 {
    let count = count as u64;
    count * count.saturating_sub(1) / 2
}

/// Quantos pares empatados há numa lista **já ordenada**.
///
/// Os valores iguais ficam vizinhos, em blocos. Um bloco de t valores iguais
/// tem t × (t − 1) ÷ 2 pares empatados. A função `same` diz quando dois
/// vizinhos contam como iguais: por exemplo, "o mesmo x" ou "o mesmo par".
///
/// Tempo O(n), uma passada; espaço O(1).
// `<T>` quer dizer que a função serve para listas de qualquer tipo T: aqui,
// listas de pares (f64, f64) e listas de f64. `impl Fn(&T, &T) -> bool` é
// "qualquer função que recebe dois valores e responde sim ou não".
fn tied_pairs<T>(sorted: &[T], same: impl Fn(&T, &T) -> bool) -> u64 {
    // `chunk_by` corta a lista em blocos de vizinhos iguais (como em `mode.rs`).
    sorted
        .chunk_by(same)
        .map(|block| pairs_among(block.len()))
        .sum()
}

/// Ordena `values` em ordem crescente e devolve quantas **inversões** a lista
/// tinha: pares de posições i < j com `values[i] > values[j]`. Valores iguais
/// não contam como inversão.
///
/// É o merge sort com uma conta a mais. Ao intercalar as duas metades já
/// ordenadas, quando o próximo valor sai da metade da **direita**, ele é
/// menor que todos os valores que ainda estão na metade da esquerda. Cada um
/// deles forma uma inversão com ele, então a conta soma quantos são, de uma
/// vez.
///
/// ```text
/// esquerda = [1, 3]   direita = [2, 5]
/// sai 1 (esquerda)
/// sai 2 (direita): ainda restam [3] na esquerda → +1 inversão, o par (3, 2)
/// sai 3 (esquerda), sai 5 (direita)            → 1 inversão nesta intercalação
/// ```
///
/// A biblioteca já tem um `merge_sort` (`src/sorting/merge_sort.rs`), mas ele
/// só ordena, não conta; por isso a intercalação é escrita aqui.
///
/// # Complexidade
///
/// - Tempo: Θ(n log n). Cada chamada resolve as duas metades e intercala em
///   uma passada: T(n) = 2T(n/2) + n, que pelo Teorema Mestre (caso 2) dá
///   Θ(n log n). A recursão desce log₂ n níveis.
/// - Espaço: Θ(n), a lista auxiliar da intercalação.
fn count_inversions(values: &mut [f64]) -> u64 {
    // A lista auxiliar é criada uma vez só e usada por todas as chamadas.
    let mut buffer = values.to_vec();
    sort_and_count(values, &mut buffer)
}

/// O trabalho de `count_inversions`, chamando a si mesmo nas duas metades.
/// `buffer` tem o mesmo tamanho de `values` e serve de rascunho.
fn sort_and_count(values: &mut [f64], buffer: &mut [f64]) -> u64 {
    let n = values.len();
    // Caso base: uma lista com 0 ou 1 valor já está ordenada e não tem
    // inversões.
    if n < 2 {
        return 0;
    }

    // Dividir: as duas metades e as duas partes do rascunho.
    // (`split_at_mut(m)` corta a lista em duas partes que podem ser alteradas
    // separadamente: as posições antes de m e as de m em diante.)
    let middle = n / 2;
    let (left, right) = values.split_at_mut(middle);
    let (buffer_left, buffer_right) = buffer.split_at_mut(middle);

    // Conquistar: as inversões dentro de cada metade (e as metades ordenadas).
    let mut inversions = sort_and_count(left, buffer_left) + sort_and_count(right, buffer_right);

    // Combinar: intercalar as metades no rascunho, contando as inversões
    // entre um valor da esquerda e um da direita.
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        if right[j] < left[i] {
            // O valor da direita é menor que todos os que restam na esquerda.
            inversions += (left.len() - i) as u64;
            buffer[k] = right[j];
            j += 1;
        } else {
            // Empate ou valor menor na esquerda: não é inversão.
            buffer[k] = left[i];
            i += 1;
        }
        k += 1;
    }
    // O que sobrou de uma das metades já está em ordem: vai para o fim.
    while i < left.len() {
        buffer[k] = left[i];
        i += 1;
        k += 1;
    }
    while j < right.len() {
        buffer[k] = right[j];
        j += 1;
        k += 1;
    }

    // Copiar o resultado do rascunho de volta para a lista.
    values.copy_from_slice(buffer);
    inversions
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{kendall_tau, kendall_tau_details};
    use crate::statistics::helpers::assert_close;

    const X: [f64; 6] = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0];
    const Y: [f64; 6] = [1.0, 3.0, 2.0, 5.0, 6.0, 8.0];

    /// O que a força bruta conta, par a par.
    struct Reference {
        concordant: u64,
        discordant: u64,
        tied_x: u64,
        tied_y: u64,
        tied_both: u64,
        tau_b: Option<f64>,
    }

    /// A referência: olha cada um dos n(n − 1)/2 pares, Θ(n²), e usa a
    /// fórmula do livro, escrita de outro jeito:
    ///
    /// tau-b = (C − D) ÷ √((C + D + Tₓ) × (C + D + Tᵧ)),
    ///
    /// em que Tₓ e Tᵧ são os pares empatados só em x e só em y.
    fn brute_force(x: &[f64], y: &[f64]) -> Reference {
        let (mut concordant, mut discordant) = (0u64, 0u64);
        let (mut only_x, mut only_y, mut both) = (0u64, 0u64, 0u64);
        for i in 0..x.len() {
            for j in (i + 1)..x.len() {
                let dx = x[i].partial_cmp(&x[j]).expect("sem NaN nos testes");
                let dy = y[i].partial_cmp(&y[j]).expect("sem NaN nos testes");
                match (dx, dy) {
                    (Ordering::Equal, Ordering::Equal) => both += 1,
                    (Ordering::Equal, _) => only_x += 1,
                    (_, Ordering::Equal) => only_y += 1,
                    _ if dx == dy => concordant += 1,
                    _ => discordant += 1,
                }
            }
        }
        let product = (concordant + discordant + only_x) * (concordant + discordant + only_y);
        let tau_b = if product == 0 {
            None
        } else {
            Some((concordant as f64 - discordant as f64) / (product as f64).sqrt())
        };
        Reference {
            concordant,
            discordant,
            tied_x: only_x + both,
            tied_y: only_y + both,
            tied_both: both,
            tau_b,
        }
    }

    /// Confere se a função e a força bruta dão a mesma resposta: o tau-b e,
    /// quando ele existe, cada uma das contagens de pares.
    fn assert_agrees(x: &[f64], y: &[f64]) {
        let reference = brute_force(x, y);
        match (kendall_tau(x, y), reference.tau_b) {
            (None, None) => {}
            (Some(fast), Some(slow)) => assert!(
                (fast - slow).abs() < 1e-12,
                "x = {x:?}, y = {y:?}: a função deu {fast}, a força bruta {slow}"
            ),
            (fast, slow) => {
                panic!("x = {x:?}, y = {y:?}: a função deu {fast:?}, a força bruta {slow:?}")
            }
        }
        if let Some(details) = kendall_tau_details(x, y) {
            let counts = (
                details.concordant,
                details.discordant,
                details.tied_x,
                details.tied_y,
                details.tied_both,
            );
            let expected = (
                reference.concordant,
                reference.discordant,
                reference.tied_x,
                reference.tied_y,
                reference.tied_both,
            );
            assert_eq!(counts, expected, "x = {x:?}, y = {y:?}: (C, D, n₁, n₂, n₃)");
            assert_eq!(details.n, x.len());
            assert_eq!(details.pairs, (x.len() * (x.len() - 1) / 2) as u64);
        }
    }

    /// A lista de tamanho `n` cujos valores (0, 1 ou 2) são os algarismos de
    /// `code` escrito na base 3.
    fn list_from_code(mut code: usize, n: usize) -> Vec<f64> {
        (0..n)
            .map(|_| {
                let digit = code % 3;
                code /= 3;
                digit as f64
            })
            .collect()
    }

    /// Uma lista de números inteiros de 0 a `distinct − 1`, pseudoaleatórios
    /// (gerador congruencial linear), só para montar dados de teste.
    fn pseudo_random_list(n: usize, distinct: u64, seed: u64) -> Vec<f64> {
        let mut state = seed;
        (0..n)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((state >> 33) % distinct) as f64
            })
            .collect()
    }

    #[test]
    fn test_main_example() {
        // O exemplo da documentação: 14 ÷ √210.
        assert_close(kendall_tau(&X, &Y), 14.0 / 210.0_f64.sqrt());
        // As contagens do exemplo de `kendall_tau_details` e do README.
        let result = kendall_tau_details(&X, &Y).unwrap();
        assert_eq!((result.n, result.pairs), (6, 15));
        assert_eq!((result.concordant, result.discordant), (14, 0));
        assert_eq!((result.tied_x, result.tied_y, result.tied_both), (1, 0, 0));
        assert_eq!(kendall_tau(&X, &Y), Some(result.tau_b));
    }

    #[test]
    fn test_mini_lesson_example() {
        // O exemplo da mini-aula: 2 concordantes e 1 discordante, tau = 1 ÷ 3.
        let result = kendall_tau_details(&[1.0, 2.0, 3.0], &[1.0, 3.0, 2.0]).unwrap();
        assert_eq!(
            (result.pairs, result.concordant, result.discordant),
            (3, 2, 1)
        );
        assert_eq!((result.tied_x, result.tied_y, result.tied_both), (0, 0, 0));
        assert_close(Some(result.tau_b), 1.0 / 3.0);
    }

    #[test]
    fn test_step_by_step_example() {
        // O exemplo do passo 2: 3 inversões, tau = (7 − 3) ÷ 10.
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [3.0, 1.0, 2.0, 5.0, 4.0];
        assert_close(kendall_tau(&x, &y), 0.4);
    }

    #[test]
    fn test_counts_of_the_ratings_example() {
        // 20 notas de 1 a 5, com muitos empates (o exemplo da página).
        let service = [
            5.0, 4.0, 4.0, 3.0, 5.0, 2.0, 3.0, 4.0, 1.0, 2.0, 5.0, 3.0, 4.0, 2.0, 5.0, 3.0, 1.0,
            4.0, 3.0, 2.0,
        ];
        let would_recommend = [
            5.0, 5.0, 4.0, 4.0, 4.0, 2.0, 3.0, 4.0, 1.0, 3.0, 5.0, 2.0, 3.0, 1.0, 4.0, 3.0, 2.0,
            5.0, 3.0, 2.0,
        ];
        let result = kendall_tau_details(&service, &would_recommend).unwrap();
        assert_eq!((result.n, result.pairs), (20, 190));
        assert_eq!((result.concordant, result.discordant), (125, 7));
        assert_eq!(
            (result.tied_x, result.tied_y, result.tied_both),
            (33, 33, 8)
        );
        // C = n₀ − n₁ − n₂ + n₃ − D = 190 − 33 − 33 + 8 − 7 = 125.
        // tau-b = (125 − 7) ÷ √((190 − 33) × (190 − 33)) = 118 ÷ 157.
        assert_close(Some(result.tau_b), 118.0 / 157.0);
        assert_eq!(kendall_tau(&service, &would_recommend), Some(result.tau_b));
    }

    #[test]
    fn test_same_order_is_exactly_one() {
        let double: Vec<f64> = X.iter().map(|&value| 2.0 * value).collect();
        assert_eq!(kendall_tau(&X, &double), Some(1.0));
        // Também com empates nas duas listas, nos mesmos pares.
        assert_eq!(
            kendall_tau(&[1.0, 2.0, 2.0, 3.0], &[10.0, 20.0, 20.0, 30.0]),
            Some(1.0)
        );
    }

    #[test]
    fn test_reverse_order_is_exactly_minus_one() {
        let minus: Vec<f64> = X.iter().map(|&value| -value).collect();
        assert_eq!(kendall_tau(&X, &minus), Some(-1.0));
    }

    #[test]
    fn test_increasing_transformation_does_not_change() {
        // eˣ e x³ mantêm a ordem dos valores, então o Kendall não muda.
        let exp_y: Vec<f64> = Y.iter().map(|&value| value.exp()).collect();
        assert_eq!(kendall_tau(&X, &exp_y), kendall_tau(&X, &Y));
        // y = x³ não é uma relação linear, mas é sempre crescente: tau = 1.
        let cubes: Vec<f64> = X.iter().map(|&value| value.powi(3)).collect();
        assert_eq!(kendall_tau(&X, &cubes), Some(1.0));
    }

    #[test]
    fn test_extreme_value_does_not_change() {
        // Trocar o maior y (8) por um número enorme não muda a ordem.
        let extreme = [1.0, 3.0, 2.0, 5.0, 6.0, 1e300];
        assert_eq!(kendall_tau(&X, &extreme), kendall_tau(&X, &Y));
    }

    #[test]
    fn test_swapping_the_lists_does_not_change() {
        assert_eq!(kendall_tau(&Y, &X), kendall_tau(&X, &Y));
    }

    #[test]
    fn test_negating_y_flips_the_sign() {
        let minus_y: Vec<f64> = Y.iter().map(|&value| -value).collect();
        let tau = kendall_tau(&X, &Y).unwrap();
        assert_eq!(kendall_tau(&X, &minus_y), Some(-tau));
    }

    #[test]
    fn test_agrees_with_brute_force_on_all_small_lists() {
        // Todos os pares de listas com 2 a 6 valores tirados de {0, 1, 2}:
        // 597.861 casos, com muitos empates (e listas constantes, que dão None).
        for n in 2..=6 {
            let lists: Vec<Vec<f64>> = (0..3usize.pow(n as u32))
                .map(|code| list_from_code(code, n))
                .collect();
            for x in &lists {
                for y in &lists {
                    assert_agrees(x, y);
                }
            }
        }
    }

    #[test]
    fn test_agrees_with_brute_force_on_long_lists() {
        // Listas de 1.000 valores, com muitos empates (5 valores diferentes),
        // alguns (50) ou quase nenhum (1 milhão de valores possíveis).
        for (seed, distinct) in [(1, 5), (2, 50), (3, 1_000_000)] {
            let x = pseudo_random_list(1000, distinct, seed);
            let noise = pseudo_random_list(1000, distinct, seed + 100);
            assert_agrees(&x, &noise);
            // y = x + ruído: mais pares concordantes que discordantes.
            let y: Vec<f64> = x.iter().zip(&noise).map(|(a, b)| a + b / 2.0).collect();
            assert_agrees(&x, &y);
        }
    }

    #[test]
    fn test_none_cases() {
        // Tamanhos diferentes.
        assert_eq!(kendall_tau(&[1.0, 2.0, 3.0], &[1.0, 2.0]), None);
        // Menos de 2 pares.
        assert_eq!(kendall_tau(&[], &[]), None);
        assert_eq!(kendall_tau(&[1.0], &[2.0]), None);
        // NaN ou infinito.
        assert_eq!(kendall_tau(&[1.0, f64::NAN], &[1.0, 2.0]), None);
        assert_eq!(kendall_tau(&[1.0, 2.0], &[f64::INFINITY, 2.0]), None);
        // Uma das listas constante.
        assert_eq!(kendall_tau(&[5.0, 5.0, 5.0], &[1.0, 2.0, 3.0]), None);
        assert_eq!(kendall_tau(&[1.0, 2.0, 3.0], &[0.1, 0.1, 0.1]), None);
    }

    #[test]
    fn test_zero_and_negative_zero_are_a_tie() {
        // 0 e −0 são iguais: o primeiro par está empatado em x.
        // C = 2, n₁ = 1 → tau-b = 2 ÷ √((3 − 1) × 3) = 2 ÷ √6.
        let x = [0.0, -0.0, 1.0];
        let y = [1.0, 2.0, 3.0];
        assert_close(kendall_tau(&x, &y), 2.0 / 6.0_f64.sqrt());
    }

    #[test]
    fn test_negative_zero_in_y_is_also_a_tie() {
        // O mesmo caso, com o −0 em y: o primeiro par está empatado em y.
        assert_close(
            kendall_tau(&[1.0, 2.0, 3.0], &[0.0, -0.0, 1.0]),
            2.0 / 6.0_f64.sqrt(),
        );
        // 0 e −0 misturados nas duas listas, nas mesmas posições: mesma ordem.
        assert_eq!(
            kendall_tau(&[0.0, -0.0, 1.0, -0.0], &[-0.0, 0.0, 1.0, 0.0]),
            Some(1.0)
        );
    }

    #[test]
    fn test_does_not_change_the_lists() {
        let x = [3.0, 1.0, 2.0];
        let y = [9.0, 7.0, 8.0];
        kendall_tau(&x, &y);
        assert_eq!(x, [3.0, 1.0, 2.0]);
        assert_eq!(y, [9.0, 7.0, 8.0]);
    }

    #[test]
    fn test_large_lists_with_known_answer() {
        // 100 mil valores: n₀ = 4.999.950.000 pares. O produto do denominador
        // passaria do maior inteiro u64 se fosse calculado em inteiros.
        let n = 100_000;
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let reversed: Vec<f64> = x.iter().map(|&value| -value).collect();
        assert_eq!(kendall_tau(&x, &x), Some(1.0));
        assert_eq!(kendall_tau(&x, &reversed), Some(-1.0));
        // Trocar cada vizinho de lugar (1, 0, 3, 2, ...) cria n/2 inversões:
        // D = n/2, e tau = (n₀ − 2D) ÷ n₀ = (n₀ − n) ÷ n₀.
        let swapped: Vec<f64> = (0..n).map(|i| (i ^ 1) as f64).collect();
        let pairs = (n as f64) * (n as f64 - 1.0) / 2.0;
        assert_close(kendall_tau(&x, &swapped), (pairs - n as f64) / pairs);
    }
}
