//! Árvores em arena: os nós ficam num `Vec` e são ligados por índices ([`NodeId`]).
//!
//! Em vez de cada nó possuir seus filhos (como em `Box<Node>`), a **arena é a dona
//! de todos os nós** e os nós guardam apenas índices. Isso evita a auto-referência
//! e os conflitos com o *borrow checker*.
//!
//! | Estrutura            | Filhos de um nó                | Inserir filho                      |
//! |----------------------|--------------------------------|------------------------------------|
//! | [`ArenaTree`]        | `Vec<NodeId>` por nó           | O(profundidade), checa ciclo       |
//! | [`CompactArenaTree`] | `first_child` + `next_sibling` | O(1), o nó nasce já ligado         |
//!
//! # Convenções do código
//!
//! - Identificadores, nomes de testes e dados de teste ficam em inglês.
//! - Comentários e documentação ficam em português.
//! - A complexidade de cada função está na seção `# Complexidade` da sua
//!   documentação. Legenda: `n` = nós da árvore, `k` = nós afetados pela operação,
//!   `h` = profundidade do nó, `c` = número de filhos.
//!
//! # Complexidade das operações (resumo)
//!
//! | Operação                          | [`ArenaTree`]             | [`CompactArenaTree`] |
//! |-----------------------------------|---------------------------|----------------------|
//! | criar nó / inserir filho          | O(1) / O(h)               | O(1)                 |
//! | `get`, `get_mut`, `len`           | O(1)                      | O(1)                 |
//! | filhos de um nó                   | O(1) (fatia)              | O(c) (`children`)    |
//! | `preorder`, `postorder`, `bfs`    | O(k)                      | O(k)                 |
//! | `ancestors`                       | O(h)                      | O(h)                 |
//! | `remove` (subárvore)              | O(c + k)                  | O(1) + O(k)          |
//!
//! `h` = profundidade, `c` = filhos, `k` = nós na subárvore.
//!
//! # Visualizar a estrutura nos testes
//!
//! Os testes imprimem a cadeia `parent -> first_child -> next_sibling` com
//! `println!`. Para ver a saída, rode `cargo test -- --nocapture`.
//!
//! # Remoção e ids
//!
//! Remover um nó deixa um buraco (`None`) na arena. Os ids **nunca são reutilizados**:
//! um id removido passa a ser inválido, em vez de apontar para outro nó.
use std::collections::VecDeque;
use std::iter::{from_fn, successors};

/// Identificador de um nó: o índice dele na arena.
///
/// É apenas um alias de `usize`, então o compilador não impede misturar ids de
/// árvores diferentes. Um *newtype* resolveria isso (ver trabalhos futuros).
pub type NodeId = usize;

/// Erros de [`ArenaTree::add_child`]. Em caso de erro, a árvore **não é alterada**.
#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    /// `parent` ou `child` não existe: índice fora da arena ou nó já removido.
    InvalidNode,
    /// `parent` e `child` são o mesmo nó.
    SelfLink,
    /// `child` já tem pai; ligá-lo de novo daria dois pais ao mesmo nó.
    AlreadyHasParent,
    /// `child` é ancestral de `parent`; a ligação fecharia um ciclo.
    WouldCreateCycle,
}

// ---------------- ArenaTree ----------------

/// Nó de uma [`ArenaTree`]: um dado, o pai e a lista de filhos.
///
/// Os campos de ligação são privados para que só as funções da árvore, que
/// validam a entrada, possam alterá-los. Use os acessores para ler.
#[derive(Debug)]
pub struct Node<T> {
    /// Dado guardado no nó.
    pub data: T,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

impl<T> Node<T> {
    /// Pai do nó, ou `None` se ele for uma raiz.
    ///
    /// # Complexidade
    /// O(1).
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }

    /// Filhos do nó, na ordem em que foram ligados.
    ///
    /// # Complexidade
    /// O(1).
    pub fn children(&self) -> &[NodeId] {
        &self.children
    }
}

/// Árvore em que cada nó guarda os filhos num `Vec<NodeId>`.
///
/// # Invariantes
/// Garantidas por [`ArenaTree::add_child`], a única função que liga nós:
/// 1. cada nó tem no máximo um pai;
/// 2. não há ciclos;
/// 3. `parent` e `children` são sempre consistentes entre si.
///
/// # Quando usar
/// Quando é preciso ligar nós que já existem, em qualquer ordem, e manter os
/// filhos na ordem de inserção. Se só for preciso inserir folhas, prefira
/// [`CompactArenaTree`].
#[derive(Debug)]
pub struct ArenaTree<T> {
    nodes: Vec<Option<Node<T>>>,
    alive: usize,
}

impl<T> Default for ArenaTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ArenaTree<T> {
    /// Cria uma arena vazia.
    ///
    /// # Complexidade
    /// O(1).
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            alive: 0,
        }
    }

    /// Cria um novo nó **solto** (sem pai e sem filhos) e devolve o id dele.
    ///
    /// Para ligá-lo a outro nó, use [`ArenaTree::add_child`].
    ///
    /// # Complexidade
    /// O(1) amortizado (`Vec::push`).
    pub fn new_node(&mut self, data: T) -> NodeId {
        self.nodes.push(Some(Node {
            data,
            parent: None,
            children: Vec::new(),
        }));
        self.alive += 1;
        self.nodes.len() - 1
    }

    /// Conecta `child` a `parent`, validando os casos que corromperiam a árvore.
    ///
    /// `child` vira o **último** filho de `parent`.
    ///
    /// # Erros
    /// - [`TreeError::InvalidNode`]: `parent` ou `child` não existe;
    /// - [`TreeError::SelfLink`]: `parent == child`;
    /// - [`TreeError::AlreadyHasParent`]: `child` já tem pai;
    /// - [`TreeError::WouldCreateCycle`]: `child` é ancestral de `parent`.
    ///
    /// # Complexidade
    /// O(h), em que `h` é a profundidade de `parent`: a checagem de ciclo sobe
    /// pelos ancestrais dele. É o custo de garantir a invariante da árvore.
    pub fn add_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), TreeError> {
        if self.get(parent).is_none() || self.get(child).is_none() {
            return Err(TreeError::InvalidNode);
        }
        if parent == child {
            return Err(TreeError::SelfLink);
        }
        if self.get(child).is_some_and(|n| n.parent.is_some()) {
            return Err(TreeError::AlreadyHasParent);
        }
        // `child` é raiz; se for ancestral de `parent`, ligar criaria ciclo.
        let mut cur = Some(parent);
        while let Some(id) = cur {
            if id == child {
                return Err(TreeError::WouldCreateCycle);
            }
            cur = self.get(id).and_then(|n| n.parent);
        }
        // Os dois ids foram validados acima, então os `expect` não falham.
        self.get_mut(child).expect("validated").parent = Some(parent);
        self.get_mut(parent)
        .expect("validated")
        .children
        .push(child);
        Ok(())
    }

    /// Acesso mutável a um nó. Só `data` é público; as ligações continuam protegidas.
    ///
    /// Devolve `None` se o id for inválido ou o nó tiver sido removido.
    ///
    /// # Complexidade
    /// O(1).
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Node<T>> {
        self.nodes.get_mut(id)?.as_mut()
    }

    /// Acesso de leitura a um nó.
    ///
    /// Devolve `None` se o id for inválido ou o nó tiver sido removido.
    ///
    /// # Complexidade
    /// O(1).
    pub fn get(&self, id: NodeId) -> Option<&Node<T>> {
        self.nodes.get(id)?.as_ref()
    }

    /// Quantidade de nós **vivos** (os removidos não contam).
    ///
    /// # Complexidade
    /// O(1).
    pub fn len(&self) -> usize {
        self.alive
    }

    /// Indica se a arena não tem nenhum nó.
    ///
    /// # Complexidade
    /// O(1).
    pub fn is_empty(&self) -> bool {
        self.alive == 0
    }

    /// Percorre a subárvore de `start` em **pré-ordem** (pai antes dos filhos;
    /// filhos na ordem de inserção).
    ///
    /// É iterativo (pilha explícita), então não estoura a pilha em árvores
    /// profundas. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso, com `k` nós
    /// na subárvore.
    pub fn preorder(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut stack: Vec<NodeId> = self.get(start).map(|_| start).into_iter().collect();
        from_fn(move || {
            let id = stack.pop()?;
            stack.extend(self.get(id)?.children.iter().rev().copied());
            Some(id)
        })
    }

    /// Percorre a subárvore de `start` em **pós-ordem** (filhos antes do pai).
    ///
    /// Iterativo. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso.
    pub fn postorder(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        // O `bool` indica se os filhos do nó já foram empilhados.
        let mut stack: Vec<(NodeId, bool)> = self
        .get(start)
        .map(|_| (start, false))
        .into_iter()
        .collect();
        from_fn(move || loop {
            let (id, expanded) = stack.pop()?;
            if expanded {
                return Some(id);
            }
            stack.push((id, true));
            stack.extend(self.get(id)?.children.iter().rev().map(|&c| (c, false)));
        })
    }

    /// Percorre a subárvore de `start` **por nível** (busca em largura).
    ///
    /// Iterativo. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso (a fila
    /// guarda um nível inteiro).
    pub fn bfs(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut queue: VecDeque<NodeId> = self.get(start).map(|_| start).into_iter().collect();
        from_fn(move || {
            let id = queue.pop_front()?;
            queue.extend(self.get(id)?.children.iter().copied());
            Some(id)
        })
    }

    /// Sobe de `start` até a raiz. **Não inclui** o próprio `start`.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(h) tempo e O(1) memória auxiliar, com `h` = profundidade de `start`.
    pub fn ancestors(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        successors(self.get(start).and_then(|n| n.parent), move |&id| {
            self.get(id).and_then(|n| n.parent)
        })
    }

    /// Remove o nó `id` **e toda a sua subárvore**.
    ///
    /// Devolve os dados removidos em pré-ordem, ou `None` se `id` for inválido ou
    /// já tiver sido removido (remover duas vezes é seguro). Os ids removidos não
    /// são reutilizados.
    ///
    /// # Complexidade
    /// O(c + k): `c` = filhos do pai (o `retain` percorre a lista dele para tirar
    /// `id`) e `k` = nós removidos.
    pub fn remove(&mut self, id: NodeId) -> Option<Vec<T>> {
        let parent = self.get(id)?.parent;
        if let Some(p) = parent {
            if let Some(node) = self.get_mut(p) {
                node.children.retain(|&c| c != id);
            }
        }
        let mut removed = Vec::new();
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            if let Some(node) = self.nodes[cur].take() {
                stack.extend(node.children.iter().rev().copied());
                removed.push(node.data);
            }
        }
        self.alive -= removed.len();
        Some(removed)
    }
}

// ---------------- CompactArenaTree ----------------

/// Nó de uma [`CompactArenaTree`], na representação *left-child right-sibling*.
///
/// Em vez de um `Vec` de filhos, o pai guarda só o primeiro filho e cada filho
/// guarda o próximo irmão (e o anterior). Os filhos de um nó formam, na prática,
/// uma lista duplamente ligada.
///
/// ```text
/// A.first_child  = B
/// B.next_sibling = C      B.prev_sibling = None
/// C.next_sibling = D      C.prev_sibling = B
/// D.next_sibling = None   D.prev_sibling = C
/// ```
#[derive(Debug)]
pub struct CompactNode<T> {
    /// Dado guardado no nó.
    pub data: T,
    parent: Option<NodeId>,
    first_child: Option<NodeId>,
    next_sibling: Option<NodeId>,
    prev_sibling: Option<NodeId>, // permite remoção O(1)
}

impl<T> CompactNode<T> {
    /// Pai do nó, ou `None` se ele for uma raiz. O(1).
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }

    /// Primeiro filho do nó, ou `None` se for folha. O(1).
    pub fn first_child(&self) -> Option<NodeId> {
        self.first_child
    }

    /// Próximo irmão, ou `None` se for o último. O(1).
    pub fn next_sibling(&self) -> Option<NodeId> {
        self.next_sibling
    }

    /// Irmão anterior, ou `None` se for o primeiro. O(1).
    pub fn prev_sibling(&self) -> Option<NodeId> {
        self.prev_sibling
    }
}

/// Árvore em que os filhos são ligados por `first_child` e `next_sibling`.
///
/// Não há alocação extra por nó (nenhum `Vec` de filhos). O nó **nasce já
/// ligado**: não é possível ligar nós existentes, por isso não há como formar
/// ciclo e `add` não precisa de [`TreeError`].
///
/// # Ordem dos filhos
/// Cada novo filho entra como **primeiro** filho do pai. Inserir B, C e D, nessa
/// ordem, deixa a cadeia `first_child = D -> C -> B`: a ordem fica inversa à de
/// inserção.
#[derive(Debug)]
pub struct CompactArenaTree<T> {
    nodes: Vec<Option<CompactNode<T>>>,
    alive: usize,
}

impl<T> Default for CompactArenaTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> CompactArenaTree<T> {
    /// Cria uma arena vazia.
    ///
    /// # Complexidade
    /// O(1).
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            alive: 0,
        }
    }

    /// Acesso mutável interno a um nó que **precisa existir**.
    ///
    /// Só é chamado com ids vindos de ligações já válidas; um `None` aqui
    /// indicaria uma ligação apontando para nó removido (invariante quebrada).
    fn node_mut(&mut self, id: NodeId) -> &mut CompactNode<T> {
        self.nodes[id].as_mut().expect("link to removed node")
    }

    /// Insere o novo nó como **primeiro** filho de `parent`.
    ///
    /// Com `parent = None` cria uma raiz (pode haver várias). Devolve `None` se
    /// `parent` for inválido; nesse caso nada é criado.
    ///
    /// Não há checagem de ciclo: o nó é criado aqui dentro e entra como folha, então
    /// não pode ser ancestral de ninguém.
    ///
    /// # Complexidade
    /// O(1) amortizado.
    pub fn add(&mut self, parent: Option<NodeId>, data: T) -> Option<NodeId> {
        if parent.is_some_and(|p| self.get(p).is_none()) {
            return None;
        }

        let id = self.nodes.len();
        let old_first = parent.and_then(|p| self.get(p)?.first_child);

        self.nodes.push(Some(CompactNode {
            data,
            parent,
            first_child: None,
            next_sibling: old_first,
            prev_sibling: None,
        }));
        self.alive += 1;

        if let Some(p) = parent {
            if let Some(f) = old_first {
                self.node_mut(f).prev_sibling = Some(id);
            }
            self.node_mut(p).first_child = Some(id);
        }
        Some(id)
    }

    /// Acesso de leitura a um nó.
    ///
    /// Devolve `None` se o id for inválido ou o nó tiver sido removido.
    ///
    /// # Complexidade
    /// O(1).
    pub fn get(&self, id: NodeId) -> Option<&CompactNode<T>> {
        self.nodes.get(id)?.as_ref()
    }

    /// Acesso mutável a um nó. Só `data` é público; as ligações continuam protegidas.
    ///
    /// Devolve `None` se o id for inválido ou o nó tiver sido removido.
    ///
    /// # Complexidade
    /// O(1).
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut CompactNode<T>> {
        self.nodes.get_mut(id)?.as_mut()
    }

    /// Quantidade de nós **vivos** (os removidos não contam).
    ///
    /// # Complexidade
    /// O(1).
    pub fn len(&self) -> usize {
        self.alive
    }

    /// Indica se a arena não tem nenhum nó.
    ///
    /// # Complexidade
    /// O(1).
    pub fn is_empty(&self) -> bool {
        self.alive == 0
    }

    /// Filhos de `id`, seguindo `first_child` e depois `next_sibling`.
    ///
    /// A ordem é a inversa da inserção (ver [`CompactArenaTree`]). Um id inválido
    /// produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(c) tempo e O(1) memória auxiliar, com `c` = número de filhos.
    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        successors(self.get(id).and_then(|n| n.first_child), move |&c| {
            self.get(c).and_then(|n| n.next_sibling)
        })
    }

    /// Percorre a subárvore de `start` em **pré-ordem**, visitando os filhos na
    /// ordem de [`CompactArenaTree::children`].
    ///
    /// Iterativo. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso.
    pub fn preorder(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut stack: Vec<NodeId> = self.get(start).map(|_| start).into_iter().collect();
        from_fn(move || {
            let id = stack.pop()?;
            // Empilha os filhos invertidos para o primeiro filho sair primeiro.
            let base = stack.len();
            stack.extend(self.children(id));
            stack[base..].reverse();
            Some(id)
        })
    }

    /// Percorre a subárvore de `start` em **pós-ordem** (filhos antes do pai).
    ///
    /// Iterativo. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso.
    pub fn postorder(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        // O `bool` indica se os filhos do nó já foram empilhados.
        let mut stack: Vec<(NodeId, bool)> = self
        .get(start)
        .map(|_| (start, false))
        .into_iter()
        .collect();
        from_fn(move || loop {
            let (id, expanded) = stack.pop()?;
            if expanded {
                return Some(id);
            }
            stack.push((id, true));
            let base = stack.len();
            stack.extend(self.children(id).map(|c| (c, false)));
            stack[base..].reverse();
        })
    }

    /// Percorre a subárvore de `start` **por nível** (busca em largura).
    ///
    /// Iterativo. Um id inválido produz um iterador vazio.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(k) tempo e O(k) memória auxiliar no pior caso.
    pub fn bfs(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut queue: VecDeque<NodeId> = self.get(start).map(|_| start).into_iter().collect();
        from_fn(move || {
            let id = queue.pop_front()?;
            queue.extend(self.children(id));
            Some(id)
        })
    }

    /// Sobe de `start` até a raiz. **Não inclui** o próprio `start`.
    ///
    /// # Complexidade
    /// Percorrer tudo: O(h) tempo e O(1) memória auxiliar, com `h` = profundidade de `start`.
    pub fn ancestors(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        successors(self.get(start).and_then(|n| n.parent), move |&id| {
            self.get(id).and_then(|n| n.parent)
        })
    }

    /// Remove o nó `id` **e toda a sua subárvore**.
    ///
    /// Devolve os dados removidos em pré-ordem, ou `None` se `id` for inválido ou
    /// já tiver sido removido. Os ids removidos não são reutilizados.
    ///
    /// # Complexidade
    /// O(1) para desligar `id` dos irmãos e do pai (graças a `prev_sibling`) mais
    /// O(k) para apagar a subárvore, com `k` = nós removidos.
    pub fn remove(&mut self, id: NodeId) -> Option<Vec<T>> {
        let node = self.get(id)?;
        let (parent, prev, next) = (node.parent, node.prev_sibling, node.next_sibling);

        // 1. Desliga `id` da cadeia de irmãos (e do pai, se era o primeiro filho).
        if let Some(p) = prev {
            self.node_mut(p).next_sibling = next;
        } else if let Some(p) = parent {
            self.node_mut(p).first_child = next;
        }
        if let Some(n) = next {
            self.node_mut(n).prev_sibling = prev;
        }

        // 2. Coleta a subárvore antes de apagar qualquer nó, depois apaga.
        let ids: Vec<NodeId> = self.preorder(id).collect();
        let removed: Vec<T> = ids
        .into_iter()
        .filter_map(|i| self.nodes[i].take())
        .map(|n| n.data)
        .collect();
        self.alive -= removed.len();
        Some(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Debug;

    // ---- Visualização (rode com `cargo test -- --nocapture`) ----

    /// Texto de um id opcional: o número, ou `-` quando não há.
    fn show(id: Option<NodeId>) -> String {
        id.map_or_else(|| "-".to_string(), |i| i.to_string())
    }

    /// Texto de um nó da árvore compacta no formato `"dado"(id)`.
    fn compact_label<T: Debug>(t: &CompactArenaTree<T>, id: NodeId) -> String {
        t.get(id)
        .map_or_else(|| format!("?({id})"), |n| format!("{:?}({id})", n.data))
    }

    /// Imprime os quatro ponteiros de cada nó, a cadeia de irmãos de cada pai
    /// (`first_child -> next_sibling -> ...`) e o caminho de cada nó até a raiz.
    fn dump_compact<T: Debug>(title: &str, t: &CompactArenaTree<T>) {
        println!("\n== {title} ==");
        for id in 0..t.nodes.len() {
            let Some(n) = t.get(id) else {
                println!("[{id}] (removed)");
                continue;
            };
            println!(
                "[{id}] {:?}  parent={} first_child={} next_sibling={} prev_sibling={}",
                n.data,
                show(n.parent()),
                     show(n.first_child()),
                     show(n.next_sibling()),
                     show(n.prev_sibling()),
            );
            if let Some(first) = n.first_child() {
                let mut line = format!(
                    "     {} -first_child-> {}",
                    compact_label(t, id),
                                       compact_label(t, first)
                );
                let mut cur = t.get(first).and_then(|c| c.next_sibling());
                while let Some(sib) = cur {
                    line += &format!(" -next_sibling-> {}", compact_label(t, sib));
                    cur = t.get(sib).and_then(|c| c.next_sibling());
                }
                println!("{line} -next_sibling-> (none)");
            }
            if n.parent().is_some() {
                let mut line = format!("     {}", compact_label(t, id));
                let mut cur = n.parent();
                while let Some(p) = cur {
                    line += &format!(" -parent-> {}", compact_label(t, p));
                    cur = t.get(p).and_then(|c| c.parent());
                }
                println!("{line}");
            }
        }
    }

    /// Imprime, para cada nó da `ArenaTree`, o dado, o pai e a lista de filhos.
    fn dump_arena<T: Debug>(title: &str, t: &ArenaTree<T>) {
        println!("\n== {title} ==");
        for id in 0..t.nodes.len() {
            match t.get(id) {
                Some(n) => println!(
                    "[{id}] {:?}  parent={} children={:?}",
                    n.data,
                    show(n.parent()),
                                    n.children()
                ),
                None => println!("[{id}] (removed)"),
            }
        }
    }

    // ---- CompactArenaTree ----
    #[test]
    fn add_root() {
        let mut tree = CompactArenaTree::new();
        let root = tree.add(None, "root").unwrap();
        assert_eq!(root, 0);
        assert_eq!(tree.get(root).unwrap().parent(), None);
    }

    #[test]
    fn add_children_links_siblings() {
        let mut tree = CompactArenaTree::new();
        let root = tree.add(None, "root").unwrap();
        let a = tree.add(Some(root), "a").unwrap();
        let b = tree.add(Some(root), "b").unwrap();
        dump_compact("root with children a, b", &tree);

        assert_eq!(tree.get(root).unwrap().first_child(), Some(b));
        assert_eq!(tree.get(b).unwrap().next_sibling(), Some(a));
        assert_eq!(tree.get(a).unwrap().prev_sibling(), Some(b));
        assert_eq!(tree.get(a).unwrap().parent(), Some(root));
    }

    #[test]
    fn add_with_invalid_parent_returns_none() {
        let mut tree: CompactArenaTree<i32> = CompactArenaTree::new();
        assert_eq!(tree.add(Some(42), 1), None);
        assert!(tree.is_empty());
    }

    #[test]
    fn compact_multi_level_and_order() {
        let mut t = CompactArenaTree::new();
        let root = t.add(None, "root").unwrap();
        let a = t.add(Some(root), "a").unwrap();
        let b = t.add(Some(root), "b").unwrap();
        let c = t.add(Some(a), "c").unwrap();
        dump_compact("multi-level: root > (b, a), a > c", &t);
        // inserção como primeiro filho: ordem inversa (b, a)
        assert_eq!(t.get(root).unwrap().first_child(), Some(b));
        assert_eq!(t.get(b).unwrap().next_sibling(), Some(a));
        assert_eq!(t.get(a).unwrap().next_sibling(), None);
        assert_eq!(t.get(a).unwrap().first_child(), Some(c));
        assert_eq!(t.get(c).unwrap().first_child(), None);
        assert_eq!(t.get(c).unwrap().parent(), Some(a));
    }

    #[test]
    fn public_accessors() {
        let mut t = CompactArenaTree::new();
        assert!(t.is_empty());
        let root = t.add(None, "root").unwrap();
        let a = t.add(Some(root), "a").unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t.get(root).unwrap().first_child(), Some(a));
        assert_eq!(t.get(a).unwrap().parent(), Some(root));
        assert!(t.get(99).is_none());
    }

    #[test]
    fn compact_get_mut_changes_data() {
        let mut t = CompactArenaTree::new();
        let root = t.add(None, 0).unwrap();
        let a = t.add(Some(root), 1).unwrap();

        t.get_mut(a).unwrap().data = 10;

        assert_eq!(t.get(a).unwrap().data, 10);
        assert_eq!(t.get(a).unwrap().parent(), Some(root));
        assert!(t.get_mut(99).is_none());
    }

    #[test]
    fn compact_traversals_orders() {
        let mut t = CompactArenaTree::new();
        let root = t.add(None, "root").unwrap();
        let a = t.add(Some(root), "a").unwrap();
        let b = t.add(Some(root), "b").unwrap();
        let c = t.add(Some(a), "c").unwrap();
        dump_compact("traversals: root > (b, a), a > c", &t);

        // os filhos saem na ordem inversa à inserção
        assert_eq!(t.children(root).collect::<Vec<_>>(), vec![b, a]);
        assert_eq!(t.preorder(root).collect::<Vec<_>>(), vec![root, b, a, c]);
        assert_eq!(t.postorder(root).collect::<Vec<_>>(), vec![b, c, a, root]);
        assert_eq!(t.bfs(root).collect::<Vec<_>>(), vec![root, b, a, c]);
        assert_eq!(t.ancestors(c).collect::<Vec<_>>(), vec![a, root]);
        assert_eq!(t.ancestors(root).count(), 0);

        // começar de um nó interno percorre só a subárvore dele
        assert_eq!(t.preorder(a).collect::<Vec<_>>(), vec![a, c]);

        // id inválido: iteradores vazios
        assert_eq!(t.children(99).count(), 0);
        assert_eq!(t.preorder(99).count(), 0);
        assert_eq!(t.postorder(99).count(), 0);
        assert_eq!(t.bfs(99).count(), 0);
        assert_eq!(t.ancestors(99).count(), 0);
    }

    #[test]
    fn compact_remove_subtree() {
        let mut t = CompactArenaTree::new();
        let root = t.add(None, "root").unwrap();
        let a = t.add(Some(root), "a").unwrap();
        let b = t.add(Some(root), "b").unwrap();
        let c = t.add(Some(a), "c").unwrap();
        dump_compact("before remove(a)", &t);

        assert_eq!(t.remove(a), Some(vec!["a", "c"]));
        dump_compact("after remove(a)", &t);

        assert_eq!(t.len(), 2);
        assert_eq!(t.get(root).unwrap().first_child(), Some(b));
        assert_eq!(t.get(b).unwrap().next_sibling(), None);
        // ids removidos viram inválidos e não são reutilizados
        assert!(t.get(a).is_none());
        assert!(t.get(c).is_none());
        assert_eq!(t.add(Some(c), "x"), None);
        assert_eq!(t.remove(a), None);
        assert_eq!(t.remove(99), None);
    }

    #[test]
    fn compact_remove_siblings() {
        let mut t = CompactArenaTree::new();
        let root = t.add(None, "root").unwrap();
        let a = t.add(Some(root), "a").unwrap();
        let b = t.add(Some(root), "b").unwrap();
        let c = t.add(Some(root), "c").unwrap();
        // cadeia de irmãos: c -> b -> a
        dump_compact("siblings c -> b -> a", &t);

        t.remove(b); // irmão do meio
        dump_compact("after remove(b), the middle sibling", &t);
        assert_eq!(t.children(root).collect::<Vec<_>>(), vec![c, a]);
        assert_eq!(t.get(c).unwrap().next_sibling(), Some(a));
        assert_eq!(t.get(a).unwrap().prev_sibling(), Some(c));

        t.remove(c); // primeiro filho
        assert_eq!(t.get(root).unwrap().first_child(), Some(a));
        assert_eq!(t.get(a).unwrap().prev_sibling(), None);

        t.remove(a); // único filho
        assert_eq!(t.get(root).unwrap().first_child(), None);
        assert_eq!(t.len(), 1);
        assert!(t.get_mut(b).is_none());
    }

    // ---- ArenaTree ----
    #[test]
    fn arena_add_child_ok_and_order() {
        let mut t = ArenaTree::new();
        let root = t.new_node("root");
        let a = t.new_node("a");
        let b = t.new_node("b");
        t.add_child(root, a).unwrap();
        t.add_child(root, b).unwrap();
        dump_arena("arena: root > (a, b)", &t);
        assert_eq!(t.get(root).unwrap().children(), &[a, b]);
        assert_eq!(t.get(a).unwrap().parent(), Some(root));
    }

    #[test]
    fn arena_rejects_invalid_cases() {
        let mut t = ArenaTree::new();
        let root = t.new_node(0);
        let a = t.new_node(1);
        let b = t.new_node(2);
        assert_eq!(t.add_child(root, 99), Err(TreeError::InvalidNode));
        assert_eq!(t.add_child(root, root), Err(TreeError::SelfLink));
        t.add_child(root, a).unwrap();
        assert_eq!(t.add_child(b, a), Err(TreeError::AlreadyHasParent));
        assert_eq!(t.add_child(a, root), Err(TreeError::WouldCreateCycle));
        // nada foi alterado pelas chamadas que falharam
        assert_eq!(t.get(root).unwrap().children(), &[a]);
        assert!(t.get(b).unwrap().children().is_empty());
    }

    #[test]
    fn arena_traversals_orders() {
        let mut t = ArenaTree::new();
        let root = t.new_node("root");
        let a = t.new_node("a");
        let b = t.new_node("b");
        let c = t.new_node("c");
        t.add_child(root, a).unwrap();
        t.add_child(root, b).unwrap();
        t.add_child(a, c).unwrap();
        dump_arena("traversals: root > (a, b), a > c", &t);

        assert_eq!(t.preorder(root).collect::<Vec<_>>(), vec![root, a, c, b]);
        assert_eq!(t.postorder(root).collect::<Vec<_>>(), vec![c, a, b, root]);
        assert_eq!(t.bfs(root).collect::<Vec<_>>(), vec![root, a, b, c]);
        assert_eq!(t.ancestors(c).collect::<Vec<_>>(), vec![a, root]);
        assert_eq!(t.ancestors(root).count(), 0);

        // começar de um nó interno percorre só a subárvore dele
        assert_eq!(t.preorder(a).collect::<Vec<_>>(), vec![a, c]);

        // id inválido: iteradores vazios
        assert_eq!(t.preorder(99).count(), 0);
        assert_eq!(t.postorder(99).count(), 0);
        assert_eq!(t.bfs(99).count(), 0);
        assert_eq!(t.ancestors(99).count(), 0);
    }

    #[test]
    fn arena_remove_subtree() {
        let mut t = ArenaTree::new();
        let root = t.new_node("root");
        let a = t.new_node("a");
        let b = t.new_node("b");
        let c = t.new_node("c");
        t.add_child(root, a).unwrap();
        t.add_child(root, b).unwrap();
        t.add_child(a, c).unwrap();
        dump_arena("before remove(a)", &t);

        assert_eq!(t.remove(a), Some(vec!["a", "c"]));
        dump_arena("after remove(a)", &t);

        assert_eq!(t.len(), 2);
        assert_eq!(t.get(root).unwrap().children(), &[b]);
        // ids removidos viram inválidos e não são reutilizados
        assert!(t.get(a).is_none());
        assert!(t.get(c).is_none());
        assert_eq!(t.add_child(root, c), Err(TreeError::InvalidNode));
        assert_eq!(t.remove(a), None);
        assert_eq!(t.remove(99), None);

        // remover a raiz apaga o que sobrou
        assert_eq!(t.remove(root), Some(vec!["root", "b"]));
        assert!(t.is_empty());
    }
}
