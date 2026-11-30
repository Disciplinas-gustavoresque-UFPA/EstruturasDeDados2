#[derive(Debug)]
struct Node<K> {
    key: K,
    left: Option<usize>,
    right: Option<usize>,
}

#[derive(Debug)]
pub struct SplayTree<K> {
    arena: Vec<Node<K>>,
    root: Option<usize>,
    free_idx: Vec<usize>,
}

impl<K: Ord> Default for SplayTree<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> SplayTree<K> {
    pub fn new() -> Self {
        Self {
            arena: Vec::new(),
            root: None,
            free_idx: Vec::new(),
        }
    }

    fn new_node(&mut self, key: K) -> usize {
        let Some(idx) = self.free_idx.pop() else {
            let idx = self.arena.len();
            self.arena.push(Node {
                key,
                left: None,
                right: None,
            });
            return idx;
        };

        self.arena[idx] = Node {
            key,
            left: None,
            right: None,
        };
        idx
    }

    fn rot_right(&mut self, x: usize) -> usize {
        let y = self.arena[x].left.unwrap();
        self.arena[x].left = self.arena[y].right;
        self.arena[y].right = Some(x);
        y
    }

    fn rot_left(&mut self, x: usize) -> usize {
        let y = self.arena[x].right.unwrap();
        self.arena[x].right = self.arena[y].left;
        self.arena[y].left = Some(x);
        y
    }

    fn splay(&mut self, value: &K) {
        let Some(mut curr) = self.root else {
            return;
        };

        let mut l_root: Option<usize> = None;
        let mut r_root: Option<usize> = None;

        let mut l_attach: Option<usize> = None;
        let mut r_attach: Option<usize> = None;

        loop {
            if *value < self.arena[curr].key {
                let Some(left) = self.arena[curr].left else {
                    break;
                };

                // Zig-zig
                if *value < self.arena[left].key {
                    curr = self.rot_right(curr);
                    if self.arena[curr].left.is_none() {
                        break;
                    }
                }

                if let Some(r) = r_attach {
                    self.arena[r].left = Some(curr);
                } else {
                    r_root = Some(curr);
                }
                r_attach = Some(curr);
                curr = self.arena[curr].left.unwrap();
            } else if *value > self.arena[curr].key {
                let Some(right) = self.arena[curr].right else {
                    break;
                };

                // Zag-zag
                if *value > self.arena[right].key {
                    curr = self.rot_left(curr);
                    if self.arena[curr].right.is_none() {
                        break;
                    }
                }

                if let Some(l) = l_attach {
                    self.arena[l].right = Some(curr);
                } else {
                    l_root = Some(curr);
                }
                l_attach = Some(curr);
                curr = self.arena[curr].right.unwrap();
            } else {
                break;
            }
        }
        if let Some(l) = l_attach {
            self.arena[l].right = self.arena[curr].left;
        } else {
            l_root = self.arena[curr].left;
        }

        if let Some(r) = r_attach {
            self.arena[r].left = self.arena[curr].right;
        } else {
            r_root = self.arena[curr].right;
        }

        self.arena[curr].left = l_root;
        self.arena[curr].right = r_root;

        self.root = Some(curr);
    }

    pub fn search(&mut self, value: &K) -> bool {
        self.splay(value);

        let Some(root_idx) = self.root else {
            return false;
        };

        &self.arena[root_idx].key == value
    }

    pub fn insert(&mut self, value: K) {
        self.splay(&value);

        let Some(root_idx) = self.root else {
            self.root = Some(self.new_node(value));
            return;
        };

        if self.arena[root_idx].key == value {
            return;
        };

        let new_idx = self.new_node(value);

        let new_key = &self.arena[new_idx].key;
        let root_key = &self.arena[root_idx].key;

        if new_key < root_key {
            self.arena[new_idx].left = self.arena[root_idx].left;
            self.arena[new_idx].right = Some(root_idx);
            self.arena[root_idx].left = None;
        } else {
            self.arena[new_idx].right = self.arena[root_idx].right;
            self.arena[new_idx].left = Some(root_idx);
            self.arena[root_idx].right = None;
        }

        self.root = Some(new_idx);
    }

    pub fn delete(&mut self, value: &K) -> bool {
        self.splay(value);

        let Some(root_idx) = self.root else {
            return false;
        };

        if &self.arena[root_idx].key != value {
            return false;
        };

        let left_sub = self.arena[root_idx].left;
        let right_sub = self.arena[root_idx].right;

        self.arena[root_idx].left = None;
        self.arena[root_idx].right = None;

        self.free_idx.push(root_idx);

        if left_sub.is_none() {
            self.root = right_sub;
        } else {
            self.root = left_sub;
            self.splay(value);

            let new_root = self.root.unwrap();
            self.arena[new_root].right = right_sub;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::SplayTree;

    fn collect_inorder<K: Ord>(tree: &SplayTree<K>) -> Vec<&K> {
        fn dfs<'a, K: Ord>(tree: &'a SplayTree<K>, node: Option<usize>, out: &mut Vec<&'a K>) {
            if let Some(idx) = node {
                dfs(tree, tree.arena[idx].left, out);
                out.push(&tree.arena[idx].key);
                dfs(tree, tree.arena[idx].right, out);
            }
        }
        let mut out = Vec::new();
        dfs(tree, tree.root, &mut out);
        out
    }

    // --- structure implementation ---

    #[test]
    fn test_rot_right() {
        let mut tree = SplayTree::new();

        let root_id = tree.new_node(20);
        let left_id = tree.new_node(10);

        tree.arena[root_id].left = Some(left_id);
        tree.root = Some(root_id);

        let new_sub_root = tree.rot_right(root_id);

        assert_eq!(new_sub_root, left_id);
        assert_eq!(tree.arena[left_id].right, Some(root_id));
        assert_eq!(tree.arena[root_id].left, None);
    }

    #[test]
    fn test_rot_left() {
        let mut tree = SplayTree::new();

        let root_id = tree.new_node(10);
        let right_id = tree.new_node(20);

        tree.arena[root_id].right = Some(right_id);
        tree.root = Some(root_id);

        let new_sub_root = tree.rot_left(root_id);

        assert_eq!(new_sub_root, right_id);
        assert_eq!(tree.arena[right_id].left, Some(root_id));
        assert_eq!(tree.arena[root_id].right, None);
    }

    #[test]
    fn test_splay() {
        let mut tree = SplayTree::new();
        let n20 = tree.new_node(20);
        let n10 = tree.new_node(10);
        let n30 = tree.new_node(30);

        tree.arena[n20].left = Some(n10);
        tree.arena[n20].right = Some(n30);
        tree.root = Some(n20);

        tree.splay(&10);

        assert_eq!(tree.root, Some(n10));
        assert_eq!(tree.arena[n10].right, Some(n20));
        assert_eq!(tree.arena[n20].right, Some(n30));
        assert_eq!(tree.arena[n20].left, None);
    }

    #[test]
    fn test_splay_zig_zig() {
        let mut tree = SplayTree::new();
        let n30 = tree.new_node(30);
        let n20 = tree.new_node(20);
        let n10 = tree.new_node(10);

        tree.arena[n30].left = Some(n20);
        tree.arena[n20].left = Some(n10);
        tree.root = Some(n30);

        tree.splay(&10);

        assert_eq!(tree.root, Some(n10));
        assert_eq!(tree.arena[n10].right, Some(n20));
        assert_eq!(tree.arena[n20].right, Some(n30));
    }

    #[test]
    fn test_splay_none_value() {
        let mut tree = SplayTree::new();
        let n20 = tree.new_node(20);
        let n10 = tree.new_node(10);
        let n30 = tree.new_node(30);

        tree.arena[n20].left = Some(n10);
        tree.arena[n20].right = Some(n30);
        tree.root = Some(n20);

        tree.splay(&25);

        assert_eq!(tree.root, Some(n30));
        assert_eq!(tree.arena[n30].left, Some(n20));
        assert_eq!(tree.arena[n20].left, Some(n10));
    }

    // --- search, insert, delete, free_idx ---

    #[test]
    fn test_empty_tree() {
        let mut tree: SplayTree<i32> = SplayTree::new();

        assert!(!tree.search(&10));
        assert!(!tree.delete(&10));
        assert_eq!(tree.root, None);
    }

    #[test]
    fn test_insert_duplicates() {
        let mut tree = SplayTree::new();

        tree.insert(20);
        tree.insert(10);
        tree.insert(20);
        tree.insert(10);

        assert_eq!(collect_inorder(&tree), vec![&10, &20]);
        assert_eq!(tree.arena.len(), 2);
        assert_eq!(tree.arena[tree.root.unwrap()].key, 10);
    }

    #[test]
    fn test_accessed_element_becomes_root() {
        let mut tree = SplayTree::new();

        tree.insert(20);
        assert_eq!(tree.arena[tree.root.unwrap()].key, 20);

        tree.insert(10);
        assert_eq!(tree.arena[tree.root.unwrap()].key, 10);

        tree.insert(30);
        assert_eq!(tree.arena[tree.root.unwrap()].key, 30);

        assert!(tree.search(&10));
        assert_eq!(tree.arena[tree.root.unwrap()].key, 10);

        assert!(tree.search(&20));
        assert_eq!(tree.arena[tree.root.unwrap()].key, 20);
    }

    #[test]
    fn test_inorder_after_insert_and_delete() {
        let mut tree = SplayTree::new();

        for v in [40, 20, 60, 10, 30, 50, 70] {
            tree.insert(v);
        }

        assert_eq!(
            collect_inorder(&tree),
            vec![&10, &20, &30, &40, &50, &60, &70]
        );

        assert!(tree.delete(&20));
        assert!(tree.delete(&60));
        tree.insert(25);
        assert!(tree.delete(&40));

        assert_eq!(collect_inorder(&tree), vec![&10, &25, &30, &50, &70]);
    }

    #[test]
    fn test_delete_root_leaf_and_nonexistent() {
        let mut tree = SplayTree::new();

        for v in [20, 10, 30] {
            tree.insert(v);
        }

        assert!(!tree.delete(&99));

        assert!(tree.delete(&10));
        assert!(!tree.search(&10));
        assert_eq!(collect_inorder(&tree), vec![&20, &30]);

        let current_root = tree.arena[tree.root.unwrap()].key;
        assert!(tree.delete(&current_root));
        assert!(!tree.search(&current_root));

        let last_root = tree.arena[tree.root.unwrap()].key;
        assert!(tree.delete(&last_root));
        assert_eq!(tree.root, None);
    }

    #[test]
    fn test_arena_reuse_after_delete() {
        let mut tree = SplayTree::new();

        tree.insert(10);
        tree.insert(20);
        tree.insert(30);

        assert_eq!(tree.arena.len(), 3);

        assert!(tree.delete(&20));
        assert_eq!(tree.free_idx, vec![1]);

        tree.insert(25);
        assert_eq!(tree.arena.len(), 3);
        assert!(tree.free_idx.is_empty());
        assert_eq!(tree.root, Some(1));
        assert_eq!(collect_inorder(&tree), vec![&10, &25, &30]);
    }
}
