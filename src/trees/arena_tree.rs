pub type NodeId = usize;

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    InvalidNode,
    SelfLink,
    AlreadyHasParent,
    WouldCreateCycle,
}

// ---------------- ArenaTree ----------------

#[derive(Debug)]
pub struct Node<T> {
    pub data: T,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

impl<T> Node<T> {
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn children(&self) -> &[NodeId] {
        &self.children
    }
}

#[derive(Debug)]
pub struct ArenaTree<T> {
    nodes: Vec<Node<T>>,
}

impl<T> Default for ArenaTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ArenaTree<T> {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Cria um novo nó na arena e retorna seu índice.
    pub fn new_node(&mut self, data: T) -> NodeId {
        self.nodes.push(Node {
            data,
            parent: None,
            children: Vec::new(),
        });
        self.nodes.len() - 1

    }

    /// Conecta `child` a `parent`, validando os casos que corromperiam a árvore.
    pub fn add_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), TreeError> {
        if parent >= self.nodes.len() || child >= self.nodes.len() {
            return Err(TreeError::InvalidNode);
        }
        if parent == child {
            return Err(TreeError::SelfLink);
        }
        if self.nodes[child].parent.is_some() {
            return Err(TreeError::AlreadyHasParent);
        }
        // `child` é raiz; se for ancestral de `parent`, ligar criaria ciclo.
        let mut cur = Some(parent);
        while let Some(id) = cur {
            if id == child {
                return Err(TreeError::WouldCreateCycle);
            }
            cur = self.nodes[id].parent;
        }
        self.nodes[child].parent = Some(parent);
        self.nodes[parent].children.push(child);
        Ok(())
    }

    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Node<T>> {
        self.nodes.get_mut(id)
    }

    pub fn get(&self, id: NodeId) -> Option<&Node<T>> {
        self.nodes.get(id)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

// ---------------- CompactArenaTree ----------------

impl<T> Default for CompactArenaTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> CompactArenaTree<T> {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// O(1): insere o novo nó como PRIMEIRO filho do pai.
    /// Com `parent = None` cria uma raiz.
    /// Retorna `None` se `parent` for um índice inválido.
    pub fn add(&mut self, parent: Option<NodeId>, data: T) -> Option<NodeId> {
        if parent.is_some_and(|p| p >= self.nodes.len()) {
            return None;
        }

        let id = self.nodes.len();
        let old_first = parent.and_then(|p| self.nodes[p].first_child);

        self.nodes.push(CompactNode {
            data,
            parent,
            first_child: None,
            next_sibling: old_first,
            prev_sibling: None,
        });

        if let Some(p) = parent {
            if let Some(f) = old_first {
                self.nodes[f].prev_sibling = Some(id);
            }
            self.nodes[p].first_child = Some(id);
        }
        Some(id)
    }

    pub fn get(&self, id: NodeId) -> Option<&CompactNode<T>> {
        self.nodes.get(id)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}


impl<T> CompactNode<T> {
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn first_child(&self) -> Option<NodeId> {
        self.first_child
    }
    pub fn next_sibling(&self) -> Option<NodeId> {
        self.next_sibling
    }
    pub fn prev_sibling(&self) -> Option<NodeId> {
        self.prev_sibling
    }
}


#[derive(Debug)]
pub struct CompactArenaTree<T> {
    nodes: Vec<CompactNode<T>>,
}


#[derive(Debug)]
pub struct CompactNode<T> {
    pub data: T,
    parent: Option<NodeId>,
    first_child: Option<NodeId>,
    next_sibling: Option<NodeId>,
    prev_sibling: Option<NodeId>, // permite remoção O(1)
}

// ------------ Testes ------------

#[cfg(test)]
mod tests {
    use super::*;

    // ---- CompactArenaTree ----
    #[test]
    fn add_root() {
        let mut tree = CompactArenaTree::new();
        let root = tree.add(None, "raiz").unwrap();
        assert_eq!(root, 0);
        assert_eq!(tree.nodes[root].parent, None);
    }

    #[test]
    fn add_children_links_siblings() {
        let mut tree = CompactArenaTree::new();
        let root = tree.add(None, "raiz").unwrap();
        let a = tree.add(Some(root), "a").unwrap();
        let b = tree.add(Some(root), "b").unwrap();

        assert_eq!(tree.nodes[root].first_child, Some(b));
        assert_eq!(tree.nodes[b].next_sibling, Some(a));
        assert_eq!(tree.nodes[a].prev_sibling, Some(b));
        assert_eq!(tree.nodes[a].parent, Some(root));
    }

    #[test]
    fn add_with_invalid_parent_returns_none() {
        let mut tree: CompactArenaTree<i32> = CompactArenaTree::new();
        assert_eq!(tree.add(Some(42), 1), None);
        assert!(tree.nodes.is_empty());
    }

    #[test]
    fn compact_multi_level_and_order() {
        let mut t = CompactArenaTree::new();
        let r = t.add(None, "r").unwrap();
        let a = t.add(Some(r), "a").unwrap();
        let b = t.add(Some(r), "b").unwrap();
        let c = t.add(Some(a), "c").unwrap();
        // inserção como primeiro filho: ordem inversa (b, a)
        assert_eq!(t.nodes[r].first_child, Some(b));
        assert_eq!(t.nodes[b].next_sibling, Some(a));
        assert_eq!(t.nodes[a].next_sibling, None);
        assert_eq!(t.nodes[a].first_child, Some(c));
        assert_eq!(t.nodes[c].first_child, None);
        assert_eq!(t.nodes[c].parent, Some(a));
    }

    #[test]
    fn public_accessors() {
        let mut t = CompactArenaTree::new();
        assert!(t.is_empty());
        let r = t.add(None, "r").unwrap();
        let a = t.add(Some(r), "a").unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t.get(r).unwrap().first_child(), Some(a));
        assert_eq!(t.get(a).unwrap().parent(), Some(r));
        assert!(t.get(99).is_none());
    }

    // ---- ArenaTree ----
    #[test]
    fn arena_add_child_ok_and_order() {
        let mut t = ArenaTree::new();
        let r = t.new_node("r");
        let a = t.new_node("a");
        let b = t.new_node("b");
        t.add_child(r, a).unwrap();
        t.add_child(r, b).unwrap();
        assert_eq!(t.nodes[r].children, vec![a, b]);
        assert_eq!(t.nodes[a].parent, Some(r));
    }

    #[test]
    fn arena_rejects_invalid_cases() {
        let mut t = ArenaTree::new();
        let r = t.new_node(0);
        let a = t.new_node(1);
        let b = t.new_node(2);
        assert_eq!(t.add_child(r, 99), Err(TreeError::InvalidNode));
        assert_eq!(t.add_child(r, r), Err(TreeError::SelfLink));
        t.add_child(r, a).unwrap();
        assert_eq!(t.add_child(b, a), Err(TreeError::AlreadyHasParent));
        assert_eq!(t.add_child(a, r), Err(TreeError::WouldCreateCycle));
        // nada foi alterado pelas chamadas que falharam
        assert_eq!(t.nodes[r].children, vec![a]);
        assert!(t.nodes[b].children.is_empty());
    }
}
