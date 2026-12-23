//! Indexed Skip List (Skip List com `span` para estatísticas de ordem).
//!
//! Diferencia-se de uma Skip List comum por armazenar em cada elo a distância
//! (`span`) saltada no nível base, o que permite consultas de posição (`kth`,
//! `rank`) em tempo esperado O(log n), além de `insert`, `contains` e `remove`.
//!
//! | Operação          | Tempo esperado | Pior caso | Espaço        |
//! |-------------------|----------------|-----------|---------------|
//! | `insert`          | O(log n)       | O(n)      | O(n) esperado |
//! | `remove`          | O(log n)       | O(n)      | O(n) esperado |
//! | `contains`        | O(log n)       | O(n)      | O(n) esperado |
//! | `kth(k)`          | O(log n)       | O(n)      | O(n) esperado |
//! | `rank(key)`       | O(log n)       | O(n)      | O(n) esperado |
//! | `iter` (percurso) | O(n)           | O(n)      | O(1) auxiliar |
//! | `len`, `is_empty` | O(1)           | O(1)      | O(1)          |
//!
//! Os nós ficam em uma arena (`Vec`) e se ligam por índices, sem ponteiros nem
//! recursão: nem as operações nem o `Drop` automático estouram a pilha, seja
//! qual for a ordem de inserção. Posições liberadas por `remove` são
//! reaproveitadas, então a memória acompanha a quantidade de chaves vivas.
//!
//! Convenção dos `span`: a cabeça está na posição 0 e a i-ésima chave, na
//! posição i. O `span` de um elo é a distância, em posições, até o nó seguinte;
//! se não há seguinte, é a distância até o fim da lista (`len - posição`).

const MAX_LEVEL: usize = 32;

#[derive(Debug, Clone, Copy)]
struct Link {
    next: Option<usize>,
    span: usize,
}

const NO_LINK: Link = Link {
    next: None,
    span: 0,
};

#[derive(Debug)]
struct Node<K: Ord> {
    key: K,
    links: Vec<Link>,
}

/// Resultado da descida pelos níveis: último nó com chave menor que a buscada
/// e sua posição, para cada nível.
struct Path {
    update: [Option<usize>; MAX_LEVEL],
    rank: [usize; MAX_LEVEL],
}

#[derive(Debug)]
pub struct IndexedSkipList<K: Ord> {
    nodes: Vec<Option<Node<K>>>,
    free: Vec<usize>,
    head_links: [Link; MAX_LEVEL],
    level: usize,
    size: usize,
    rng_state: u64,
}

impl<K: Ord> Default for IndexedSkipList<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> IndexedSkipList<K> {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free: Vec::new(),
            head_links: [NO_LINK; MAX_LEVEL],
            level: 1,
            size: 0,
            rng_state: 0x517C_C1B7_2722_0A95,
        }
    }

    pub fn len(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    fn node(&self, idx: usize) -> &Node<K> {
        self.nodes[idx]
            .as_ref()
            .expect("índice alcançável pela lista deve conter um nó vivo")
    }

    fn link_at(&self, curr: Option<usize>, lvl: usize) -> Link {
        match curr {
            None => self.head_links[lvl],
            Some(idx) => self.node(idx).links[lvl],
        }
    }

    fn link_at_mut(&mut self, curr: Option<usize>, lvl: usize) -> &mut Link {
        match curr {
            None => &mut self.head_links[lvl],
            Some(idx) => {
                &mut self.nodes[idx]
                    .as_mut()
                    .expect("índice alcançável pela lista deve conter um nó vivo")
                    .links[lvl]
            }
        }
    }

    fn random_level(&mut self) -> usize {
        let mut lvl = 1;
        while lvl < MAX_LEVEL {
            self.rng_state ^= self.rng_state << 13;
            self.rng_state ^= self.rng_state >> 7;
            self.rng_state ^= self.rng_state << 17;
            if (self.rng_state & 1) == 0 {
                lvl += 1;
            } else {
                break;
            }
        }
        lvl
    }

    /// Desce pelos níveis e retorna o predecessor de `key` e a contagem de
    /// chaves menores. O visitante permite guardar o caminho só nas mutações.
    fn search(
        &self,
        key: &K,
        mut visit: impl FnMut(usize, Option<usize>, usize),
    ) -> (Option<usize>, usize) {
        let mut curr: Option<usize> = None;
        let mut pos = 0;

        for lvl in (0..self.level).rev() {
            loop {
                let link = self.link_at(curr, lvl);
                match link.next {
                    Some(next_idx) if self.node(next_idx).key < *key => {
                        pos += link.span;
                        curr = Some(next_idx);
                    }
                    _ => break,
                }
            }
            visit(lvl, curr, pos);
        }
        (curr, pos)
    }

    /// Guarda o predecessor e a posição em cada nível para inserir ou remover.
    fn find_path(&self, key: &K) -> Path {
        let mut path = Path {
            update: [None; MAX_LEVEL],
            rank: [0; MAX_LEVEL],
        };
        self.search(key, |lvl, curr, pos| {
            path.update[lvl] = curr;
            path.rank[lvl] = pos;
        });
        path
    }

    pub fn contains(&self, key: &K) -> bool {
        let (prev, _) = self.search(key, |_, _, _| {});
        self.link_at(prev, 0)
            .next
            .is_some_and(|candidate| self.node(candidate).key == *key)
    }

    /// Quantidade de elementos estritamente menores que `key`.
    pub fn rank(&self, key: &K) -> usize {
        self.search(key, |_, _, _| {}).1
    }

    /// Percorre as chaves em ordem crescente pelo nível 0, sem cloná-las.
    /// O percurso completo custa O(n) em tempo e O(1) em espaço auxiliar.
    pub fn iter(&self) -> impl Iterator<Item = &K> {
        std::iter::successors(self.head_links[0].next, move |&idx| {
            self.node(idx).links[0].next
        })
        .map(move |idx| &self.node(idx).key)
    }

    /// Retorna o k-ésimo menor elemento (índice começando em 0).
    pub fn kth(&self, k: usize) -> Option<&K> {
        if k >= self.size {
            return None;
        }
        let mut curr: Option<usize> = None;
        let mut remaining = k + 1;
        for lvl in (0..self.level).rev() {
            loop {
                let link = self.link_at(curr, lvl);
                match link.next {
                    Some(next_idx) if link.span <= remaining => {
                        remaining -= link.span;
                        curr = Some(next_idx);
                        if remaining == 0 {
                            return Some(&self.node(next_idx).key);
                        }
                    }
                    _ => break,
                }
            }
        }
        None
    }

    /// Guarda o nó na arena, reaproveitando uma posição livre se houver.
    fn allocate(&mut self, node: Node<K>) -> usize {
        match self.free.pop() {
            Some(idx) => {
                self.nodes[idx] = Some(node);
                idx
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        }
    }

    pub fn insert(&mut self, key: K) -> bool {
        let path = self.find_path(&key);
        let ja_existe = self
            .link_at(path.update[0], 0)
            .next
            .is_some_and(|candidate| self.node(candidate).key == key);
        if ja_existe {
            return false;
        }
        let pos = path.rank[0];

        let new_lvl = self.random_level();
        while self.level < new_lvl {
            // Nível novo: só a cabeça o alcança, e o elo vai até o fim da lista.
            self.head_links[self.level] = Link {
                next: None,
                span: self.size,
            };
            self.level += 1;
        }

        let new_idx = self.allocate(Node {
            key,
            links: vec![NO_LINK; new_lvl],
        });

        for (lvl, (&prev, &prev_rank)) in path
            .update
            .iter()
            .zip(path.rank.iter())
            .enumerate()
            .take(new_lvl)
        {
            let delta = pos - prev_rank;
            let prev_link = self.link_at(prev, lvl);
            self.nodes[new_idx]
                .as_mut()
                .expect("nó recém-inserido existe")
                .links[lvl] = Link {
                next: prev_link.next,
                span: prev_link.span - delta,
            };
            *self.link_at_mut(prev, lvl) = Link {
                next: Some(new_idx),
                span: delta + 1,
            };
        }

        // Elos mais altos que o novo nó passam por cima dele: ganham 1 de span.
        for (lvl, &prev) in path
            .update
            .iter()
            .enumerate()
            .take(self.level)
            .skip(new_lvl)
        {
            self.link_at_mut(prev, lvl).span += 1;
        }

        self.size += 1;
        true
    }

    pub fn remove(&mut self, key: &K) -> bool {
        let path = self.find_path(key);
        let Some(target_idx) = self.link_at(path.update[0], 0).next else {
            return false;
        };
        if self.node(target_idx).key != *key {
            return false;
        }

        let target = self.nodes[target_idx]
            .take()
            .expect("alvo alcançável pela lista existe");

        for (lvl, &prev) in path.update.iter().enumerate().take(self.level) {
            let link = self.link_at_mut(prev, lvl);
            match target.links.get(lvl) {
                Some(target_link) => {
                    debug_assert_eq!(link.next, Some(target_idx));
                    link.next = target_link.next;
                    link.span = link.span + target_link.span - 1;
                }
                // Elo mais alto que o alvo: passa por cima dele e encurta 1.
                None => link.span -= 1,
            }
        }

        self.free.push(target_idx);
        while self.level > 1 && self.head_links[self.level - 1].next.is_none() {
            self.level -= 1;
        }
        self.size -= 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::rc::Rc;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// Imprime um bloco de saída de uma só vez (um único `println!`), com
    /// cabeçalho de largura fixa, para que testes paralelos não misturem as linhas.
    fn bloco(titulo: &str, corpo: &str) {
        println!("\n{:=^64}\n{}", format!(" {titulo} "), corpo.trim_end());
    }

    /// Monta linhas `rótulo : valor` com os rótulos alinhados.
    fn resumo(campos: &[(&str, String)]) -> String {
        campos
            .iter()
            .map(|(rotulo, valor)| format!("  {rotulo:<22}: {valor}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Desenha todos os níveis, com o `span` de cada elo, para inspeção visual.
    fn render(sl: &IndexedSkipList<i32>) -> String {
        let mut out = format!("len = {}, níveis = {}\n", sl.len(), sl.level);
        for lvl in (0..sl.level).rev() {
            let mut line = format!("L{lvl:02} CABEÇA");
            let mut link = sl.head_links[lvl];
            loop {
                line.push_str(&format!(" -({})->", link.span));
                match link.next {
                    Some(idx) => {
                        line.push_str(&format!(" {}", sl.node(idx).key));
                        link = sl.node(idx).links[lvl];
                    }
                    None => {
                        line.push_str(" FIM");
                        break;
                    }
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
        out
    }

    /// Chaves do nível 0, em ordem.
    fn keys_in_order(sl: &IndexedSkipList<i32>) -> Vec<i32> {
        sl.iter().copied().collect()
    }

    #[test]
    fn iter_follows_key_order_after_slot_reuse() {
        let mut sl = IndexedSkipList::new();
        assert_eq!(sl.iter().next(), None);
        for key in [30, 10, 20] {
            assert!(sl.insert(key));
        }
        assert!(!sl.insert(20));
        assert!(sl.remove(&20));
        assert!(sl.insert(40));
        assert!(sl.iter().copied().eq([10, 30, 40]));
        for key in [10, 30, 40] {
            assert!(sl.remove(&key));
        }
        assert_eq!(sl.iter().next(), None);
    }

    /// Verifica a estrutura inteira: ordem, tamanho, nós alcançáveis,
    /// `span` de todos os elos em todos os níveis e consistência da arena.
    fn check_invariants<K: Ord>(sl: &IndexedSkipList<K>) {
        let mut pos = vec![usize::MAX; sl.nodes.len()];
        let mut keys = Vec::new();
        let mut curr = sl.head_links[0].next;
        while let Some(idx) = curr {
            keys.push(&sl.node(idx).key);
            pos[idx] = keys.len();
            curr = sl.node(idx).links[0].next;
        }
        assert_eq!(keys.len(), sl.len(), "len diverge do nível 0");
        assert!(
            keys.windows(2).all(|w| w[0] < w[1]),
            "nível 0 fora de ordem"
        );
        assert_eq!(
            sl.nodes.len(),
            sl.len() + sl.free.len(),
            "arena inconsistente"
        );
        assert!(sl.free.iter().all(|&i| sl.nodes[i].is_none()));

        for lvl in 0..sl.level {
            let mut prev_pos = 0;
            let mut link = sl.head_links[lvl];
            loop {
                let end = match link.next {
                    Some(idx) => {
                        assert_ne!(
                            pos[idx],
                            usize::MAX,
                            "nível {lvl} aponta p/ nó fora do nível 0"
                        );
                        assert!(sl.node(idx).links.len() > lvl, "nó curto demais");
                        assert!(pos[idx] > prev_pos, "nível {lvl} fora de ordem");
                        pos[idx]
                    }
                    None => sl.len(),
                };
                assert_eq!(
                    prev_pos + link.span,
                    end,
                    "span incorreto no nível {lvl} após a posição {prev_pos}"
                );
                match link.next {
                    Some(idx) => {
                        prev_pos = pos[idx];
                        link = sl.node(idx).links[lvl];
                    }
                    None => break,
                }
            }
        }
        assert!(sl.head_links[sl.level..].iter().all(|l| l.next.is_none()));
        assert!(sl.level == 1 || sl.head_links[sl.level - 1].next.is_some());
    }

    /// Confere `kth` e `rank` de todas as posições contra um vetor ordenado.
    fn check_queries(sl: &IndexedSkipList<i32>, sorted: &[i32]) {
        assert_eq!(sl.len(), sorted.len());
        assert!(sl.iter().eq(sorted.iter()));
        for (i, key) in sorted.iter().enumerate() {
            assert_eq!(sl.kth(i), Some(key), "kth({i})");
            assert_eq!(sl.rank(key), i, "rank({key})");
            assert!(sl.contains(key));
        }
        assert_eq!(sl.kth(sorted.len()), None);
    }

    #[test]
    fn indexed_skip_list_differential_and_order_queries() {
        let mut sl = IndexedSkipList::new();
        let mut reference = BTreeSet::new();
        assert!(sl.is_empty());
        assert_eq!(sl.kth(0), None);
        assert_eq!(sl.rank(&1), 0);
        assert!(!sl.remove(&1));

        let mut state = 0x243F_6A88_85A3_08D3_u64;
        for i in 0..20_000_i32 {
            let key = (xorshift(&mut state) % 2_000) as i32;
            if i % 3 == 0 {
                assert_eq!(sl.remove(&key), reference.remove(&key));
            } else {
                assert_eq!(sl.insert(key), reference.insert(key));
            }
            assert_eq!(sl.len(), reference.len());
            if i % 500 == 0 {
                check_invariants(&sl);
            }
            if i % 200 == 0 && !reference.is_empty() {
                let mid = reference.len() / 2;
                let expected = reference.iter().nth(mid).copied();
                assert_eq!(sl.kth(mid).copied(), expected);
                if let Some(val) = expected {
                    assert_eq!(sl.rank(&val), mid);
                }
            }
        }
        check_invariants(&sl);
        let sorted: Vec<i32> = reference.iter().copied().collect();
        check_queries(&sl, &sorted);
        for probe in -5..2_005 {
            assert_eq!(sl.rank(&probe), reference.range(..probe).count());
        }
        bloco(
            "diferencial 20 mil operações",
            &resumo(&[
                ("chaves finais", sl.len().to_string()),
                ("níveis em uso", sl.level.to_string()),
            ]),
        );
    }

    #[test]
    fn visual_inspection_small_list() {
        let mut sl = IndexedSkipList::new();
        for k in [50, 40, 30, 20, 10, 60, 70, 35, 45, 25] {
            assert!(sl.insert(k));
        }
        assert!(!sl.insert(30), "duplicatas devem ser rejeitadas");
        bloco("spans: após inserir 10 chaves", &render(&sl));
        check_invariants(&sl);
        let sorted = [10, 20, 25, 30, 35, 40, 45, 50, 60, 70];
        assert_eq!(keys_in_order(&sl), sorted);
        check_queries(&sl, &sorted);

        assert!(sl.remove(&30));
        assert!(sl.remove(&10));
        assert!(sl.remove(&70));
        assert!(!sl.remove(&30), "remover duas vezes deve falhar");
        bloco("spans: após remover 30, 10 e 70", &render(&sl));
        check_invariants(&sl);
        let sorted = [20, 25, 35, 40, 45, 50, 60];
        check_queries(&sl, &sorted);
    }

    #[test]
    fn edge_cases() {
        let mut sl = IndexedSkipList::new();
        assert_eq!(sl.kth(0), None);
        assert!(!sl.contains(&0));
        assert!(sl.insert(5));
        assert_eq!(sl.kth(0), Some(&5));
        assert_eq!(sl.kth(1), None);
        assert_eq!(sl.rank(&5), 0);
        assert_eq!(sl.rank(&6), 1);
        assert_eq!(sl.rank(&-1), 0);
        assert!(!sl.remove(&4), "chave inexistente");
        assert!(sl.remove(&5));
        assert!(sl.is_empty());
        check_invariants(&sl);
        assert_eq!(sl.level, 1);
    }

    fn escala(titulo: &str, keys: impl Iterator<Item = i32>) {
        let mut sl = IndexedSkipList::new();
        let mut reference = BTreeSet::new();
        for k in keys {
            assert_eq!(sl.insert(k), reference.insert(k));
        }
        check_invariants(&sl);
        let sorted: Vec<i32> = reference.iter().copied().collect();
        check_queries(&sl, &sorted);

        // Remove metade das chaves (as de índice par) e confere de novo.
        let remover: Vec<i32> = sorted.iter().copied().step_by(2).collect();
        for k in &remover {
            assert!(sl.remove(k));
            reference.remove(k);
        }
        check_invariants(&sl);
        let sorted: Vec<i32> = reference.iter().copied().collect();
        check_queries(&sl, &sorted);
        bloco(
            titulo,
            &resumo(&[
                (
                    "chaves inseridas",
                    (sorted.len() + remover.len()).to_string(),
                ),
                ("chaves removidas", remover.len().to_string()),
                ("chaves restantes", sl.len().to_string()),
                ("níveis em uso", sl.level.to_string()),
            ]),
        );
    }

    #[test]
    fn stress_ascending_100k() {
        escala("escala crescente 100k", 0..100_000);
    }

    #[test]
    fn stress_descending_100k() {
        escala("escala decrescente 100k", (0..100_000).rev());
    }

    #[test]
    fn stress_pseudo_random_100k() {
        let mut state = 0xDEAD_BEEF_CAFE_F00D_u64;
        let keys: Vec<i32> = (0..100_000)
            .map(|_| (xorshift(&mut state) % 1_000_000) as i32)
            .collect();
        escala("escala pseudoaleatória 100k", keys.into_iter());
    }

    #[test]
    fn churn_reuses_freed_slots() {
        let mut sl = IndexedSkipList::new();
        for round in 0..200 {
            for k in 0..500 {
                assert!(sl.insert(k));
            }
            for k in 0..500 {
                assert!(sl.remove(&k));
            }
            assert!(sl.is_empty(), "rodada {round}");
        }
        check_invariants(&sl);
        assert!(
            sl.nodes.len() <= 500,
            "a arena cresceu para {} posições em vez de reaproveitar",
            sl.nodes.len()
        );
        bloco(
            "reaproveitamento de posições",
            &resumo(&[
                ("rodadas", "200".to_string()),
                ("chaves por rodada", "500".to_string()),
                ("tamanho final da arena", sl.nodes.len().to_string()),
            ]),
        );
    }

    #[test]
    fn small_stack_256_kib() {
        let n = 100_000_i32;
        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || {
                let mut sl = IndexedSkipList::new();
                for k in (0..n).rev() {
                    assert!(sl.insert(k));
                }
                for k in 0..n / 2 {
                    assert!(sl.remove(&k));
                }
                assert_eq!(sl.kth(0), Some(&(n / 2)));
                let restantes = sl.len();
                drop(sl);
                restantes
            })
            .expect("falha ao criar a thread");
        let restantes = handle.join().expect("a thread não deve estourar a pilha");
        assert_eq!(restantes, (n / 2) as usize);
        bloco(
            "pilha pequena (thread de 256 KiB)",
            &resumo(&[
                ("chaves inseridas", n.to_string()),
                ("chaves removidas", (n / 2).to_string()),
                ("chaves restantes", restantes.to_string()),
                ("descarte (Drop)", "concluído sem estouro".to_string()),
            ]),
        );
    }

    #[test]
    fn default_is_empty() {
        let sl: IndexedSkipList<i32> = IndexedSkipList::default();
        assert!(sl.is_empty());
        assert_eq!(sl.len(), 0);
        assert_eq!(sl.kth(0), None);
        check_invariants(&sl);
    }

    #[test]
    fn extreme_values() {
        let mut sl = IndexedSkipList::new();
        for k in [i32::MAX, 0, i32::MIN, -1, 1, i32::MIN + 1, i32::MAX - 1] {
            assert!(sl.insert(k));
        }
        let sorted = [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX];
        check_invariants(&sl);
        check_queries(&sl, &sorted);
        assert!(sl.remove(&i32::MIN));
        assert!(sl.remove(&i32::MAX));
        check_invariants(&sl);
        assert_eq!(sl.kth(0), Some(&(i32::MIN + 1)));
        assert_eq!(sl.kth(4), Some(&(i32::MAX - 1)));
        assert_eq!(sl.rank(&i32::MAX), 5);
    }

    #[test]
    fn duplicates_never_change_state() {
        let mut sl = IndexedSkipList::new();
        for k in 0..1_000 {
            assert!(sl.insert(k));
        }
        for k in 0..1_000 {
            assert!(!sl.insert(k), "duplicata {k} deve ser rejeitada");
        }
        assert_eq!(sl.len(), 1_000);
        assert_eq!(sl.nodes.len(), 1_000, "duplicatas não podem ocupar a arena");
        check_invariants(&sl);
        let sorted: Vec<i32> = (0..1_000).collect();
        check_queries(&sl, &sorted);
    }

    #[test]
    fn reinsert_same_key_many_times() {
        let mut sl = IndexedSkipList::new();
        for _ in 0..10_000 {
            assert!(sl.insert(7));
            assert_eq!(sl.kth(0), Some(&7));
            assert!(sl.remove(&7));
            assert!(sl.is_empty());
        }
        check_invariants(&sl);
        assert_eq!(
            sl.nodes.len(),
            1,
            "uma única posição deve ser reaproveitada"
        );
        assert_eq!(sl.level, 1);
    }

    #[test]
    fn rank_of_absent_keys() {
        let mut sl = IndexedSkipList::new();
        for k in (0..2_000).step_by(2) {
            sl.insert(k);
        }
        check_invariants(&sl);
        for probe in -3..2_003 {
            let menores = (0..2_000).step_by(2).filter(|&e| e < probe).count();
            assert_eq!(sl.rank(&probe), menores, "rank({probe})");
            assert_eq!(
                sl.contains(&probe),
                (0..2_000).contains(&probe) && probe % 2 == 0
            );
        }
    }

    #[test]
    fn remove_patterns() {
        let n = 2_000_i32;
        let cheia = || {
            let mut sl = IndexedSkipList::new();
            for k in 0..n {
                sl.insert(k);
            }
            sl
        };

        // Do início para o fim.
        let mut sl = cheia();
        for k in 0..n {
            assert!(sl.remove(&k));
            if k % 100 == 0 {
                check_invariants(&sl);
            }
        }
        assert!(sl.is_empty());
        check_invariants(&sl);

        // Do fim para o início.
        let mut sl = cheia();
        for k in (0..n).rev() {
            assert!(sl.remove(&k));
            if k % 100 == 0 {
                check_invariants(&sl);
            }
        }
        assert!(sl.is_empty());

        // Do meio para as pontas.
        let mut sl = cheia();
        let mut reference: BTreeSet<i32> = (0..n).collect();
        for d in 0..n / 2 {
            for k in [n / 2 - 1 - d, n / 2 + d] {
                assert!(sl.remove(&k));
                reference.remove(&k);
            }
            if d % 100 == 0 {
                check_invariants(&sl);
                let sorted: Vec<i32> = reference.iter().copied().collect();
                check_queries(&sl, &sorted);
            }
        }
        assert!(sl.is_empty());

        // Alternando pontas: menor, maior, menor, maior...
        let mut sl = cheia();
        let (mut lo, mut hi) = (0, n - 1);
        while lo <= hi {
            assert_eq!(sl.kth(0), Some(&lo));
            assert!(sl.remove(&lo));
            lo += 1;
            if lo <= hi {
                assert_eq!(sl.kth(sl.len() - 1), Some(&hi));
                assert!(sl.remove(&hi));
                hi -= 1;
            }
        }
        assert!(sl.is_empty());
        check_invariants(&sl);
    }

    #[test]
    fn deque_like_boundary_operations() {
        // Insere sempre um novo mínimo ou máximo e remove os extremos,
        // como uma fila dupla ordenada.
        let mut sl = IndexedSkipList::new();
        let mut reference = BTreeSet::new();
        let (mut menor, mut maior) = (0_i32, 0_i32);
        sl.insert(0);
        reference.insert(0);
        let mut state = 0x1234_5678_9ABC_DEF1_u64;
        for i in 0..20_000 {
            match xorshift(&mut state) % 4 {
                0 => {
                    menor -= 1;
                    assert!(sl.insert(menor));
                    reference.insert(menor);
                }
                1 => {
                    maior += 1;
                    assert!(sl.insert(maior));
                    reference.insert(maior);
                }
                2 => {
                    if let Some(&min) = reference.iter().next() {
                        assert!(sl.remove(&min));
                        reference.remove(&min);
                    }
                }
                _ => {
                    if let Some(&max) = reference.iter().next_back() {
                        assert!(sl.remove(&max));
                        reference.remove(&max);
                    }
                }
            }
            assert_eq!(sl.len(), reference.len());
            assert_eq!(sl.kth(0), reference.iter().next());
            if !reference.is_empty() {
                assert_eq!(sl.kth(sl.len() - 1), reference.iter().next_back());
            }
            if i % 2_000 == 0 {
                check_invariants(&sl);
            }
        }
        check_invariants(&sl);
    }

    #[test]
    fn many_seeds_differential() {
        let mut total_ops = 0;
        for seed_idx in 1..=12_u64 {
            let mut state = 0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed_idx);
            let faixa = [10, 50, 300, 5_000][(seed_idx % 4) as usize];
            let mut sl = IndexedSkipList::new();
            let mut reference = BTreeSet::new();
            for i in 0..5_000_i32 {
                let key = (xorshift(&mut state) % faixa) as i32;
                if xorshift(&mut state) % 5 < 2 {
                    assert_eq!(
                        sl.remove(&key),
                        reference.remove(&key),
                        "semente {seed_idx}"
                    );
                } else {
                    assert_eq!(sl.insert(key), reference.insert(key), "semente {seed_idx}");
                }
                assert_eq!(sl.len(), reference.len());
                if i % 1_000 == 0 {
                    check_invariants(&sl);
                }
                total_ops += 1;
            }
            check_invariants(&sl);
            let sorted: Vec<i32> = reference.iter().copied().collect();
            check_queries(&sl, &sorted);
        }
        bloco(
            "várias sementes",
            &resumo(&[
                ("sementes", "12".to_string()),
                ("faixas de chaves", "10, 50, 300, 5000".to_string()),
                ("operações no total", total_ops.to_string()),
            ]),
        );
    }

    #[test]
    fn string_keys_differential() {
        let mut state = 0xA11C_E5ED_0F00_BA11_u64;
        let mut sl: IndexedSkipList<String> = IndexedSkipList::new();
        let mut reference: BTreeSet<String> = BTreeSet::new();
        for i in 0..8_000 {
            let tamanho = 1 + (xorshift(&mut state) % 4) as usize;
            let chave: String = (0..tamanho)
                .map(|_| (b'a' + (xorshift(&mut state) % 3) as u8) as char)
                .collect();
            if i % 3 == 0 {
                assert_eq!(sl.remove(&chave), reference.remove(&chave));
            } else {
                assert_eq!(sl.insert(chave.clone()), reference.insert(chave));
            }
            assert_eq!(sl.len(), reference.len());
        }
        check_invariants(&sl);
        for (i, chave) in reference.iter().enumerate() {
            assert_eq!(sl.kth(i), Some(chave));
            assert_eq!(sl.rank(chave), i);
        }
        let ausente = "zzzz".to_string();
        assert!(!sl.contains(&ausente));
        assert_eq!(sl.rank(&ausente), sl.len());
        bloco(
            "chaves String",
            &resumo(&[
                ("chaves distintas", sl.len().to_string()),
                ("níveis em uso", sl.level.to_string()),
            ]),
        );
    }

    #[test]
    fn tuple_keys() {
        let mut sl = IndexedSkipList::new();
        let mut reference = BTreeSet::new();
        for a in 0..30_i32 {
            for b in (0..30_i32).rev() {
                assert_eq!(sl.insert((a % 7, b)), reference.insert((a % 7, b)));
            }
        }
        check_invariants(&sl);
        for (i, chave) in reference.iter().enumerate() {
            assert_eq!(sl.kth(i), Some(chave));
            assert_eq!(sl.rank(chave), i);
        }
    }

    /// Chave que conta quantas vezes foi criada e descartada.
    struct Rastreada {
        id: u32,
        descartes: Rc<Cell<usize>>,
    }

    impl Rastreada {
        fn nova(id: u32, criadas: &Cell<usize>, descartes: &Rc<Cell<usize>>) -> Self {
            criadas.set(criadas.get() + 1);
            Self {
                id,
                descartes: Rc::clone(descartes),
            }
        }
    }

    impl Drop for Rastreada {
        fn drop(&mut self) {
            self.descartes.set(self.descartes.get() + 1);
        }
    }

    impl PartialEq for Rastreada {
        fn eq(&self, other: &Self) -> bool {
            self.id == other.id
        }
    }
    impl Eq for Rastreada {}
    impl PartialOrd for Rastreada {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Rastreada {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.id.cmp(&other.id)
        }
    }

    #[test]
    fn drops_every_key_exactly_once() {
        let criadas = Cell::new(0);
        let descartes = Rc::new(Cell::new(0));
        {
            let mut sl = IndexedSkipList::new();
            for id in 0..1_000 {
                assert!(sl.insert(Rastreada::nova(id, &criadas, &descartes)));
            }
            // Duplicatas: a chave recebida é descartada na hora.
            for id in (0..1_000).step_by(10) {
                assert!(!sl.insert(Rastreada::nova(id, &criadas, &descartes)));
            }
            // Remoções: a chave do nó é descartada; a de consulta também.
            for id in 0..300 {
                let sonda = Rastreada::nova(id, &criadas, &descartes);
                assert!(sl.remove(&sonda));
            }
            // Reaproveita posições livres com chaves novas.
            for id in 2_000..2_100 {
                assert!(sl.insert(Rastreada::nova(id, &criadas, &descartes)));
            }
            check_invariants(&sl);
            assert_eq!(sl.len(), 1_000 - 300 + 100);
            assert!(criadas.get() > descartes.get(), "ainda há chaves vivas");
        }
        assert_eq!(
            criadas.get(),
            descartes.get(),
            "toda chave criada deve ser descartada exatamente uma vez"
        );
        bloco(
            "descarte de chaves (Drop)",
            &resumo(&[
                ("chaves criadas", criadas.get().to_string()),
                ("chaves descartadas", descartes.get().to_string()),
            ]),
        );
    }
}
