//! Scapegoat Tree (árvore do bode expiatório), de Galperin e Rivest (1993).
//!
//! É uma árvore binária de busca balanceada que não guarda nenhuma
//! informação de balanceamento nos nós: não há altura, cor nem prioridade,
//! apenas o valor e os dois filhos.
//!
//! O balanceamento é controlado por um parâmetro α, com 0,5 < α < 1:
//! - um nó é α-balanceado quando cada uma das suas subárvores tem no máximo
//!   α vezes o tamanho dele;
//! - a árvore exige apenas que nenhum nó fique mais profundo que
//!   `h_α(n) = ⌊log₁/α n⌋`, permitindo desequilíbrios locais.
//!
//! Quando uma inserção cria um nó mais profundo que esse limite, a estrutura
//! volta pelo caminho até a raiz procurando o *bode expiatório*: o primeiro
//! ancestral que não é α-balanceado, que sempre existe nessa situação. A
//! subárvore dele é então reconstruída de forma perfeitamente balanceada.
//!
//! Uma reconstrução custa O(k), em que k é o tamanho da subárvore, mas só
//! ocorre depois de Ω(k) inserções naquela região. Por isso, inserção e
//! remoção custam O(log n) amortizado, enquanto a busca custa O(log n) no
//! pior caso, porque a altura está sempre limitada.

use std::cmp::Ordering;
use std::mem;

type Link<T> = Option<Box<Node<T>>>;

/// Nó da árvore: apenas o valor e os filhos, sem campo de balanceamento.
#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Link<T>,
    right: Link<T>,
}

impl<T> Node<T> {
    fn new(value: T) -> Self {
        Node {
            value,
            left: None,
            right: None,
        }
    }
}

/// Limite de profundidade `h_α(n)`: o maior k tal que (1/α)^k ≤ n, ou seja,
/// ⌊log₁/α n⌋. Calculado por multiplicações sucessivas, e não com
/// logaritmos, para evitar erros de arredondamento em potências exatas.
fn height_limit(n: usize, alpha: f64) -> usize {
    let base = 1.0 / alpha;
    let n = n as f64;
    let mut k = 0;
    let mut power = base;
    while power <= n {
        k += 1;
        power *= base;
    }
    k
}

/// Quantidade de nós de uma subárvore. Complexidade: O(tamanho).
fn count<T>(link: &Link<T>) -> usize {
    let mut total = 0;
    let mut stack: Vec<&Node<T>> = link.as_deref().into_iter().collect();
    while let Some(node) = stack.pop() {
        total += 1;
        stack.extend(node.left.as_deref());
        stack.extend(node.right.as_deref());
    }
    total
}

/// Altura de uma subárvore (árvore vazia tem altura 0).
fn height<T>(link: &Link<T>) -> usize {
    match link {
        None => 0,
        Some(node) => 1 + height(&node.left).max(height(&node.right)),
    }
}

/// Reconstrói a subárvore de forma perfeitamente balanceada.
///
/// Os nós são "achatados" em um vetor, em ordem crescente, por um percurso
/// em ordem com pilha explícita, e religados recursivamente escolhendo o
/// elemento do meio como raiz. Os nós são reaproveitados, sem novas
/// alocações. Complexidade: O(k), em que k é o tamanho da subárvore.
fn rebuild<T>(link: &mut Link<T>) {
    let mut nodes: Vec<Option<Box<Node<T>>>> = Vec::new();
    let mut stack: Vec<Box<Node<T>>> = Vec::new();
    let mut current = link.take();
    loop {
        while let Some(mut node) = current {
            current = node.left.take();
            stack.push(node);
        }
        let Some(mut node) = stack.pop() else { break };
        current = node.right.take();
        nodes.push(Some(node));
    }
    *link = build_balanced(&mut nodes);
}

/// Monta uma árvore perfeitamente balanceada a partir de nós em ordem
/// crescente: o nó do meio vira a raiz, e as metades viram as subárvores.
/// A altura resultante é ⌈log₂(k + 1)⌉.
fn build_balanced<T>(nodes: &mut [Option<Box<Node<T>>>]) -> Link<T> {
    let mid = nodes.len() / 2;
    let (left, rest) = nodes.split_at_mut(mid);
    let (middle, right) = rest.split_first_mut()?;
    let mut node = middle.take()?;
    node.left = build_balanced(left);
    node.right = build_balanced(right);
    Some(node)
}

/// Resultado da inserção recursiva.
enum Insertion {
    /// O valor já estava na árvore.
    Duplicate,
    /// O valor foi inserido e não há mais nada a fazer.
    Done,
    /// O valor foi inserido em um nó profundo demais, e o bode expiatório
    /// ainda está sendo procurado; carrega o tamanho da subárvore de onde
    /// a recursão acabou de voltar.
    Searching(usize),
}

/// Insere `value` na subárvore `link`, em que `depth` é a profundidade de
/// `link` (em arestas) e `limit` é o limite `h_α(n)`.
///
/// Na volta da recursão, enquanto o bode expiatório não for encontrado, o
/// tamanho de cada ancestral é calculado a partir do tamanho do filho (já
/// conhecido) e da contagem do irmão. O primeiro ancestral cujo filho tem
/// mais que α vezes o seu tamanho é o bode expiatório.
fn insert_rec<T: Ord>(
    link: &mut Link<T>,
    value: T,
    depth: usize,
    limit: usize,
    alpha: f64,
    rebuilds: &mut usize,
) -> Insertion {
    let Some(node) = link else {
        *link = Some(Box::new(Node::new(value)));
        return if depth > limit {
            Insertion::Searching(1)
        } else {
            Insertion::Done
        };
    };

    let (result, went_left) = match value.cmp(&node.value) {
        Ordering::Equal => return Insertion::Duplicate,
        Ordering::Less => (
            insert_rec(&mut node.left, value, depth + 1, limit, alpha, rebuilds),
            true,
        ),
        Ordering::Greater => (
            insert_rec(&mut node.right, value, depth + 1, limit, alpha, rebuilds),
            false,
        ),
    };

    let Insertion::Searching(child_size) = result else {
        return result;
    };
    let sibling_size = if went_left {
        count(&node.right)
    } else {
        count(&node.left)
    };
    let size = child_size + sibling_size + 1;

    if child_size as f64 > alpha * size as f64 {
        // este nó não é α-balanceado: é o bode expiatório
        rebuild(link);
        *rebuilds += 1;
        Insertion::Done
    } else {
        Insertion::Searching(size)
    }
}

/// Remove e retorna o nó de menor valor da subárvore, religando o seu filho
/// direito no lugar dele. Retorna `None` se a subárvore estiver vazia.
fn remove_min<T>(mut link: &mut Link<T>) -> Option<Box<Node<T>>> {
    while link.as_ref()?.left.is_some() {
        link = &mut link.as_mut()?.left;
    }
    let mut node = link.take()?;
    *link = node.right.take();
    Some(node)
}

/// Remove `value` da subárvore como em uma árvore binária de busca comum.
/// Retorna `true` se o valor foi removido.
fn remove_rec<T: Ord>(link: &mut Link<T>, value: &T) -> bool {
    let Some(node) = link else { return false };
    match value.cmp(&node.value) {
        Ordering::Less => remove_rec(&mut node.left, value),
        Ordering::Greater => remove_rec(&mut node.right, value),
        Ordering::Equal => {
            if node.left.is_some() && node.right.is_some() {
                // dois filhos: o valor é trocado pelo do sucessor (o menor
                // da subárvore direita), e o nó do sucessor é removido
                if let Some(mut successor) = remove_min(&mut node.right) {
                    mem::swap(&mut node.value, &mut successor.value);
                }
            } else if let Some(mut removed) = link.take() {
                // zero ou um filho: o filho ocupa o lugar do nó
                *link = removed.left.take().or_else(|| removed.right.take());
            }
            true
        }
    }
}

/// Conjunto ordenado implementado como Scapegoat Tree, sem elementos
/// repetidos.
///
/// Busca em O(log n) no pior caso; inserção e remoção em O(log n)
/// amortizado: uma única operação pode custar O(n) ao disparar uma
/// reconstrução, mas qualquer sequência de m operações custa O(m log n).
#[derive(Debug)]
pub struct ScapegoatTree<T> {
    root: Link<T>,
    len: usize,
    // maior tamanho desde a última reconstrução completa; usado na remoção
    max_len: usize,
    alpha: f64,
    rebuilds: usize,
}

impl<T: Ord> ScapegoatTree<T> {
    /// Cria uma árvore vazia com α = 2/3. Complexidade: O(1).
    pub fn new() -> Self {
        Self::with_alpha(2.0 / 3.0)
    }

    /// Cria uma árvore vazia com o parâmetro de balanceamento `alpha`.
    ///
    /// Valores de α próximos de 0,5 mantêm a árvore mais baixa, à custa de
    /// mais reconstruções; valores próximos de 1 fazem menos reconstruções,
    /// mas permitem uma árvore mais alta.
    /// Complexidade: O(1).
    ///
    /// Causa panic se `alpha` não estiver no intervalo aberto (0,5; 1).
    pub fn with_alpha(alpha: f64) -> Self {
        assert!(
            alpha > 0.5 && alpha < 1.0,
            "alpha deve estar no intervalo aberto (0,5; 1)"
        );
        ScapegoatTree {
            root: None,
            len: 0,
            max_len: 0,
            alpha,
            rebuilds: 0,
        }
    }

    /// Retorna a quantidade de elementos. Complexidade: O(1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore não tiver elementos. Complexidade: O(1).
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna o parâmetro de balanceamento α.
    pub fn alpha(&self) -> f64 {
        self.alpha
    }

    /// Retorna quantas reconstruções foram feitas desde a criação da árvore,
    /// contando as parciais (inserção) e as completas (remoção). Usado na
    /// análise experimental do custo amortizado.
    pub fn rebuilds(&self) -> usize {
        self.rebuilds
    }

    /// Insere `value`. Retorna `false`, sem alterar a árvore, se o valor já
    /// estiver presente.
    ///
    /// A inserção é a de uma árvore binária de busca comum. Se o novo nó
    /// ficar mais profundo que `h_α(n)`, a subárvore do bode expiatório é
    /// reconstruída.
    /// Complexidade: O(log n) amortizado.
    pub fn insert(&mut self, value: T) -> bool {
        let limit = height_limit(self.len + 1, self.alpha);
        let result = insert_rec(
            &mut self.root,
            value,
            0,
            limit,
            self.alpha,
            &mut self.rebuilds,
        );
        match result {
            Insertion::Duplicate => false,
            Insertion::Done => {
                self.len += 1;
                self.max_len = self.max_len.max(self.len);
                true
            }
            Insertion::Searching(_) => {
                // Pela análise de Galperin e Rivest, um nó profundo sempre
                // tem um ancestral que não é α-balanceado. Por segurança,
                // se nenhum for encontrado, a árvore inteira é reconstruída.
                rebuild(&mut self.root);
                self.rebuilds += 1;
                self.len += 1;
                self.max_len = self.max_len.max(self.len);
                true
            }
        }
    }

    /// Remove `value`. Retorna `false` se o valor não estiver presente.
    ///
    /// A remoção é a de uma árvore binária de busca comum. Se o tamanho cair
    /// abaixo de α vezes o maior tamanho desde a última reconstrução
    /// completa, a árvore inteira é reconstruída.
    /// Complexidade: O(log n) amortizado.
    pub fn remove(&mut self, value: &T) -> bool {
        if !remove_rec(&mut self.root, value) {
            return false;
        }
        self.len -= 1;
        if (self.len as f64) < self.alpha * self.max_len as f64 {
            rebuild(&mut self.root);
            self.rebuilds += 1;
            self.max_len = self.len;
        }
        true
    }

    /// Retorna `true` se `value` estiver presente.
    /// Complexidade: O(log n) no pior caso.
    pub fn contains(&self, value: &T) -> bool {
        let mut link = &self.root;
        while let Some(node) = link {
            match value.cmp(&node.value) {
                Ordering::Less => link = &node.left,
                Ordering::Greater => link = &node.right,
                Ordering::Equal => return true,
            }
        }
        false
    }

    /// Retorna o menor elemento, ou `None` se a árvore estiver vazia.
    /// Complexidade: O(log n) no pior caso.
    pub fn min(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(left) = node.left.as_deref() {
            node = left;
        }
        Some(&node.value)
    }

    /// Retorna o maior elemento, ou `None` se a árvore estiver vazia.
    /// Complexidade: O(log n) no pior caso.
    pub fn max(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(right) = node.right.as_deref() {
            node = right;
        }
        Some(&node.value)
    }

    /// Retorna a altura da árvore (0 para a árvore vazia), usada para
    /// verificar experimentalmente o limite `h_α(n) + 1`.
    /// Complexidade: O(n).
    pub fn height(&self) -> usize {
        height(&self.root)
    }

    /// Percorre os elementos em ordem crescente.
    /// Complexidade: O(n) no total, com memória O(altura) para a pilha.
    pub fn iter(&self) -> Iter<'_, T> {
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(&self.root);
        iter
    }
}

impl<T: Ord> Default for ScapegoatTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Iterador em ordem crescente sobre os elementos de uma Scapegoat Tree.
pub struct Iter<'a, T> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T> Iter<'a, T> {
    /// Empilha o nó e todos os seus descendentes à esquerda.
    fn push_left_spine(&mut self, mut link: &'a Link<T>) {
        while let Some(node) = link.as_deref() {
            self.stack.push(node);
            link = &node.left;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.stack.pop()?;
        self.push_left_spine(&node.right);
        Some(&node.value)
    }
}

impl<'a, T: Ord> IntoIterator for &'a ScapegoatTree<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Verifica: ordem de árvore binária de busca, quantidade de nós igual a
    /// `len`, relação entre `len` e `max_len` e limite de altura.
    fn check_invariants<T: Ord + std::fmt::Debug>(tree: &ScapegoatTree<T>) {
        fn check_order<'a, T: Ord + std::fmt::Debug>(
            link: &'a Link<T>,
            lower: Option<&'a T>,
            upper: Option<&'a T>,
        ) {
            let Some(node) = link else { return };
            if let Some(lower) = lower {
                assert!(node.value > *lower, "ordem violada em {:?}", node.value);
            }
            if let Some(upper) = upper {
                assert!(node.value < *upper, "ordem violada em {:?}", node.value);
            }
            check_order(&node.left, lower, Some(&node.value));
            check_order(&node.right, Some(&node.value), upper);
        }

        check_order(&tree.root, None, None);
        assert_eq!(
            count(&tree.root),
            tree.len,
            "len diferente da quantidade de nós"
        );
        assert!(tree.max_len >= tree.len, "max_len menor que len");
        assert!(
            tree.len as f64 >= tree.alpha * tree.max_len as f64,
            "len = {} abaixo de α · max_len = {}",
            tree.len,
            tree.max_len
        );
        let limite = height_limit(tree.max_len, tree.alpha) + 1;
        assert!(
            tree.height() <= limite,
            "altura {} acima do limite {} (n = {}, α = {})",
            tree.height(),
            limite,
            tree.len,
            tree.alpha
        );
    }

    fn tree_from(values: impl IntoIterator<Item = i32>) -> ScapegoatTree<i32> {
        let mut tree = ScapegoatTree::new();
        for v in values {
            tree.insert(v);
        }
        tree
    }

    /// Monta à mão uma cadeia degenerada 0 → 1 → ... → n-1 (só filhos
    /// direitos), como uma BST sem balanceamento após inserções crescentes.
    fn degenerate_chain(n: i32) -> Link<i32> {
        let mut link = None;
        for v in (0..n).rev() {
            let mut node = Box::new(Node::new(v));
            node.right = link;
            link = Some(node);
        }
        link
    }

    fn in_order(link: &Link<i32>) -> Vec<i32> {
        let mut out = Vec::new();
        let mut iter = Iter { stack: Vec::new() };
        iter.push_left_spine(link);
        out.extend(iter.copied());
        out
    }

    // ── casos básicos ───────────────────────────────────────────────────────

    #[test]
    fn arvore_vazia() {
        let tree: ScapegoatTree<i32> = ScapegoatTree::new();
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.height(), 0);
        assert_eq!(tree.min(), None);
        assert_eq!(tree.max(), None);
        assert!(!tree.contains(&1));
        assert_eq!(tree.iter().next(), None);
        assert_eq!(tree.rebuilds(), 0);
        check_invariants(&tree);
    }

    #[test]
    fn default_usa_alpha_dois_tercos() {
        let tree: ScapegoatTree<i32> = ScapegoatTree::default();
        assert!(tree.is_empty());
        assert_eq!(tree.alpha(), 2.0 / 3.0);
    }

    #[test]
    fn um_elemento() {
        let mut tree = ScapegoatTree::new();
        assert!(tree.insert(7));
        assert_eq!(tree.len(), 1);
        assert_eq!(tree.height(), 1);
        assert!(tree.contains(&7));
        assert_eq!(tree.min(), Some(&7));
        assert_eq!(tree.max(), Some(&7));
        assert!(tree.remove(&7));
        assert!(tree.is_empty());
        check_invariants(&tree);
    }

    #[test]
    fn insercao_repetida_retorna_false() {
        let mut tree = tree_from([5, 3, 8]);
        assert!(!tree.insert(3));
        assert_eq!(tree.len(), 3);
        check_invariants(&tree);
    }

    #[test]
    fn remocao_de_inexistente_retorna_false() {
        let mut tree = tree_from([5, 3, 8]);
        assert!(!tree.remove(&4));
        assert!(!tree.remove(&100));
        assert_eq!(tree.len(), 3);
        check_invariants(&tree);
    }

    #[test]
    fn remove_raiz_folha_e_no_com_dois_filhos() {
        //        50
        //      /    \
        //    30      70
        //   /  \    /  \
        //  20  40  60  80
        let mut tree = tree_from([50, 30, 70, 20, 40, 60, 80]);
        assert!(tree.remove(&20)); // folha
        check_invariants(&tree);
        assert!(tree.remove(&70)); // dois filhos
        check_invariants(&tree);
        let raiz = tree.root.as_ref().map(|node| node.value);
        assert!(tree.remove(&raiz.unwrap())); // raiz
        check_invariants(&tree);
        let restantes: Vec<i32> = [30, 40, 50, 60, 80]
            .into_iter()
            .filter(|&v| Some(v) != raiz)
            .collect();
        assert_eq!(tree.iter().copied().collect::<Vec<_>>(), restantes);
    }

    // ── parâmetro α ─────────────────────────────────────────────────────────

    #[test]
    #[should_panic(expected = "alpha deve estar no intervalo aberto (0,5; 1)")]
    fn alpha_igual_a_meio_causa_panic() {
        ScapegoatTree::<i32>::with_alpha(0.5);
    }

    #[test]
    #[should_panic(expected = "alpha deve estar no intervalo aberto (0,5; 1)")]
    fn alpha_igual_a_um_causa_panic() {
        ScapegoatTree::<i32>::with_alpha(1.0);
    }

    #[test]
    #[should_panic(expected = "alpha deve estar no intervalo aberto (0,5; 1)")]
    fn alpha_menor_que_meio_causa_panic() {
        ScapegoatTree::<i32>::with_alpha(0.3);
    }

    #[test]
    #[should_panic(expected = "alpha deve estar no intervalo aberto (0,5; 1)")]
    fn alpha_nan_causa_panic() {
        ScapegoatTree::<i32>::with_alpha(f64::NAN);
    }

    #[test]
    fn height_limit_em_valores_conhecidos() {
        // α = 2/3 → base 1,5: 1,5^1 = 1,5; 1,5^2 = 2,25; 1,5^3 = 3,375
        assert_eq!(height_limit(0, 2.0 / 3.0), 0);
        assert_eq!(height_limit(1, 2.0 / 3.0), 0);
        assert_eq!(height_limit(2, 2.0 / 3.0), 1);
        assert_eq!(height_limit(3, 2.0 / 3.0), 2);
        assert_eq!(height_limit(4, 2.0 / 3.0), 3);
        // α = 0,75 → base 4/3: (4/3)^4 ≈ 3,16; (4/3)^5 ≈ 4,21
        assert_eq!(height_limit(4, 0.75), 4);
        assert_eq!(height_limit(5, 0.75), 5);
    }

    // ── reconstrução ────────────────────────────────────────────────────────

    #[test]
    fn rebuild_balanceia_cadeia_degenerada() {
        for n in [0, 1, 2, 3, 7, 8, 100, 1_000] {
            let mut link = degenerate_chain(n);
            assert_eq!(height(&link), n as usize);
            rebuild(&mut link);
            // altura de uma árvore perfeitamente balanceada: ⌈log₂(n + 1)⌉
            let esperada = (usize::BITS - (n as usize).leading_zeros()) as usize;
            assert_eq!(height(&link), esperada, "n={n}");
            assert_eq!(in_order(&link), (0..n).collect::<Vec<_>>(), "n={n}");
        }
    }

    #[test]
    fn remocao_em_massa_dispara_reconstrucao_completa() {
        let mut tree = tree_from(0..1_000);
        let mut completas = 0;
        // remove 40% dos elementos: len cai abaixo de (2/3) · max_len
        for v in 0..400 {
            let antes = tree.rebuilds();
            assert!(tree.remove(&v));
            check_invariants(&tree);
            if tree.rebuilds() > antes {
                // reconstrução completa: max_len é reiniciado e a árvore
                // inteira fica perfeitamente balanceada (⌈log₂(n + 1)⌉)
                completas += 1;
                assert_eq!(tree.max_len, tree.len);
                let esperada = (usize::BITS - tree.len.leading_zeros()) as usize;
                assert_eq!(tree.height(), esperada);
            }
        }
        // 1.000 → 666 (< 2/3 · 1.000): exatamente uma reconstrução completa
        assert_eq!(completas, 1);
        assert_eq!(
            tree.iter().copied().collect::<Vec<_>>(),
            (400..1_000).collect::<Vec<_>>()
        );
    }

    // ── consultas ───────────────────────────────────────────────────────────

    #[test]
    fn min_max_e_iter_comparados_com_btreeset() {
        let valores = [50, 20, 80, 10, 30, 70, 90, -5, 45, 20];
        let tree = tree_from(valores);
        let referencia: BTreeSet<i32> = valores.into_iter().collect();
        assert!(tree.iter().eq(referencia.iter()));
        assert_eq!(tree.min(), referencia.first());
        assert_eq!(tree.max(), referencia.last());

        let mut visitados = Vec::new();
        for v in &tree {
            visitados.push(*v);
        }
        assert_eq!(visitados, referencia.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn strings_como_chave() {
        let mut tree = ScapegoatTree::new();
        for s in ["pera", "uva", "abacaxi", "uva", "banana"] {
            tree.insert(s.to_string());
        }
        assert_eq!(tree.len(), 4);
        let ordenados: Vec<&str> = tree.iter().map(String::as_str).collect();
        assert_eq!(ordenados, vec!["abacaxi", "banana", "pera", "uva"]);
        assert!(tree.remove(&"banana".to_string()));
        assert!(!tree.contains(&"banana".to_string()));
        check_invariants(&tree);
    }

    // ── testes aleatórios ───────────────────────────────────────────────────

    /// Gerador pseudoaleatório simples (xorshift), para não adicionar dependências.
    struct Xorshift(u64);

    impl Xorshift {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    #[test]
    fn operacoes_aleatorias_comparadas_com_btreeset() {
        // semente fixa: o teste é reproduzível
        let mut rng = Xorshift(0x2545_F491_4F6C_DD1D);
        for alpha in [0.55, 2.0 / 3.0, 0.9] {
            let mut tree = ScapegoatTree::with_alpha(alpha);
            let mut referencia = BTreeSet::new();
            for passo in 0..20_000 {
                let valor = (rng.next() % 500) as i32 - 250;
                match rng.next() % 4 {
                    0 | 1 => assert_eq!(tree.insert(valor), referencia.insert(valor)),
                    2 => assert_eq!(tree.remove(&valor), referencia.remove(&valor)),
                    _ => assert_eq!(tree.contains(&valor), referencia.contains(&valor)),
                }
                assert_eq!(tree.len(), referencia.len());
                if passo % 250 == 0 {
                    check_invariants(&tree);
                }
            }
            check_invariants(&tree);
            assert!(tree.iter().eq(referencia.iter()), "alpha={alpha}");
        }
    }

    // ── escala e efeito de α ────────────────────────────────────────────────

    #[test]
    fn entradas_ordenadas_grandes_respeitam_o_limite_de_altura() {
        // Uma BST sem balanceamento viraria uma lista de altura n.
        let n = 200_000;
        for crescente in [true, false] {
            let mut tree = ScapegoatTree::new();
            for i in 0..n {
                tree.insert(if crescente { i } else { n - 1 - i });
            }
            assert_eq!(tree.len(), n as usize);
            assert!(tree.rebuilds() > 0);
            check_invariants(&tree);
            assert_eq!(tree.min(), Some(&0));
            assert_eq!(tree.max(), Some(&(n - 1)));
        }
    }

    #[test]
    fn alpha_menor_gera_arvore_mais_baixa_e_mais_reconstrucoes() {
        let n = 50_000;
        let mut rigida = ScapegoatTree::with_alpha(0.55);
        let mut flexivel = ScapegoatTree::with_alpha(0.9);
        for v in 0..n {
            rigida.insert(v);
            flexivel.insert(v);
        }
        check_invariants(&rigida);
        check_invariants(&flexivel);
        assert!(rigida.height() <= flexivel.height());
        assert!(rigida.rebuilds() > flexivel.rebuilds());
    }
}
