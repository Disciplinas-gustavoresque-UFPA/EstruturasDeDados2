//! Implementação de uma Árvore B (B-Tree) genérica em Rust.

/// Nó interno ou folha de uma Árvore B.
#[derive(Debug, Clone)]
struct BTreeNode<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
    children: Vec<BTreeNode<K, V>>,
    is_leaf: bool,
}

impl<K, V> BTreeNode<K, V> {
    fn new(is_leaf: bool) -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            children: Vec::new(),
            is_leaf,
        }
    }
}

/// Árvore B genérica com grau mínimo `min_degree` (`t >= 2`).
///
/// Cada nó (exceto a raiz) mantém entre `t - 1` e `2t - 1` chaves em ordem crescente.
#[derive(Debug, Clone)]
pub struct BTree<K, V> {
    root: BTreeNode<K, V>,
    min_degree: usize,
    len: usize,
}

impl<K: Ord, V> BTree<K, V> {
    /// Cria uma nova Árvore B vazia com grau mínimo `min_degree`.
    ///
    /// # Panics
    /// Entra em pânico se `min_degree < 2`.
    pub fn new(min_degree: usize) -> Self {
        assert!(
            min_degree >= 2,
            "o grau mínimo da B-Tree deve ser pelo menos 2"
        );
        Self {
            root: BTreeNode::new(true),
            min_degree,
            len: 0,
        }
    }

    /// Retorna o número de pares chave-valor armazenados na árvore.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore não contiver elementos.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Retorna uma referência ao valor associado a `key`, se existir.
    pub fn get(&self, key: &K) -> Option<&V> {
        Self::get_in_node(&self.root, key)
    }

    /// Retorna uma referência mutável ao valor associado a `key`, se existir.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        Self::get_mut_in_node(&mut self.root, key)
    }

    /// Retorna `true` se `key` estiver presente na árvore.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    fn get_in_node<'a>(node: &'a BTreeNode<K, V>, key: &K) -> Option<&'a V> {
        let mut i = 0;
        while i < node.keys.len() && *key > node.keys[i] {
            i += 1;
        }

        if i < node.keys.len() && *key == node.keys[i] {
            return Some(&node.values[i]);
        }

        if node.is_leaf {
            None
        } else {
            Self::get_in_node(&node.children[i], key)
        }
    }

    fn get_mut_in_node<'a>(node: &'a mut BTreeNode<K, V>, key: &K) -> Option<&'a mut V> {
        let mut i = 0;
        while i < node.keys.len() && *key > node.keys[i] {
            i += 1;
        }

        if i < node.keys.len() && *key == node.keys[i] {
            return Some(&mut node.values[i]);
        }

        if node.is_leaf {
            None
        } else {
            Self::get_mut_in_node(&mut node.children[i], key)
        }
    }

    /// Insere um par `(key, value)` na árvore.
    ///
    /// Se a chave já existir, substitui o valor e retorna o valor antigo (`Some(old_value)`).
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(existing) = self.get_mut(&key) {
            return Some(std::mem::replace(existing, value));
        }

        let t = self.min_degree;
        let max_keys = 2 * t - 1;

        if self.root.keys.len() == max_keys {
            let old_root = std::mem::replace(&mut self.root, BTreeNode::new(false));
            self.root.children.push(old_root);
            Self::split_child(&mut self.root, 0, t);
        }

        Self::insert_non_full(&mut self.root, key, value, t);
        self.len += 1;
        None
    }

    /// Divide o filho cheio `parent.children[child_idx]` (com `2t - 1` chaves) em dois nós
    /// com `t - 1` chaves cada, promovendo a chave mediana para `parent`.
    fn split_child(parent: &mut BTreeNode<K, V>, child_idx: usize, t: usize) {
        let mut full_child = parent.children.remove(child_idx);
        let mut right_node = BTreeNode::new(full_child.is_leaf);

        // Move as últimas `t - 1` chaves e valores para o novo nó direito.
        right_node.keys = full_child.keys.split_off(t);
        right_node.values = full_child.values.split_off(t);

        // A chave/valor na posição `t - 1` sobe para o nó pai.
        let median_key = full_child.keys.pop().expect("filho cheio deve ter mediana");
        let median_val = full_child
            .values
            .pop()
            .expect("filho cheio deve ter mediana");

        if !full_child.is_leaf {
            right_node.children = full_child.children.split_off(t);
        }

        parent.keys.insert(child_idx, median_key);
        parent.values.insert(child_idx, median_val);
        parent.children.insert(child_idx, full_child);
        parent.children.insert(child_idx + 1, right_node);
    }

    fn insert_non_full(node: &mut BTreeNode<K, V>, key: K, value: V, t: usize) {
        let max_keys = 2 * t - 1;
        let mut i = node.keys.len();

        if node.is_leaf {
            while i > 0 && key < node.keys[i - 1] {
                i -= 1;
            }
            node.keys.insert(i, key);
            node.values.insert(i, value);
        } else {
            while i > 0 && key < node.keys[i - 1] {
                i -= 1;
            }

            if node.children[i].keys.len() == max_keys {
                Self::split_child(node, i, t);
                if key > node.keys[i] {
                    i += 1;
                }
            }

            Self::insert_non_full(&mut node.children[i], key, value, t);
        }
    }

    /// Retorna todas as chaves em ordem crescente (percurso em ordem).
    pub fn in_order_keys(&self) -> Vec<&K> {
        let mut out = Vec::with_capacity(self.len);
        Self::collect_keys(&self.root, &mut out);
        out
    }

    fn collect_keys<'a>(node: &'a BTreeNode<K, V>, out: &mut Vec<&'a K>) {
        for i in 0..node.keys.len() {
            if !node.is_leaf {
                Self::collect_keys(&node.children[i], out);
            }
            out.push(&node.keys[i]);
        }
        if !node.is_leaf {
            if let Some(last) = node.children.last() {
                Self::collect_keys(last, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    #[should_panic]
    fn test_panic_invalid_min_degree() {
        let _tree: BTree<i32, i32> = BTree::new(1);
    }

    #[test]
    fn test_empty_and_basic_insert_get() {
        let mut tree = BTree::new(2);
        assert!(tree.is_empty());
        assert_eq!(tree.len(), 0);
        assert_eq!(tree.get(&10), None);

        assert_eq!(tree.insert(10, "dez"), None);
        assert_eq!(tree.insert(20, "vinte"), None);
        assert_eq!(tree.insert(5, "cinco"), None);

        assert_eq!(tree.len(), 3);
        assert!(tree.contains_key(&10));
        assert_eq!(tree.get(&5), Some(&"cinco"));
        assert_eq!(tree.get(&15), None);

        // Atualização de chave existente não altera `len`.
        assert_eq!(tree.insert(10, "DEZ"), Some("dez"));
        assert_eq!(tree.len(), 3);
        assert_eq!(tree.get(&10), Some(&"DEZ"));
    }

    #[test]
    fn test_multiple_splits_and_in_order() {
        let mut tree = BTree::new(2); // máx. 3 chaves por nó
        let keys = [10, 20, 5, 6, 12, 30, 7, 17, 3, 25, 1, 40, 15, 18];

        for &k in &keys {
            assert_eq!(tree.insert(k, k * 10), None);
        }

        let mut expected = keys.to_vec();
        expected.sort_unstable();
        let actual: Vec<i32> = tree.in_order_keys().into_iter().copied().collect();
        assert_eq!(actual, expected);

        for &k in &keys {
            assert_eq!(tree.get(&k), Some(&(k * 10)));
        }
    }

    #[test]
    fn test_compare_with_std_btree_map() {
        let mut my_tree = BTree::new(3);
        let mut std_map = BTreeMap::new();

        // Sequência determinística alternando inserções crescentes, decrescentes e sobrescritas
        for i in 0..200 {
            let key = (i * 37) % 100;
            let val = i * 3;
            assert_eq!(my_tree.insert(key, val), std_map.insert(key, val));
            assert_eq!(my_tree.len(), std_map.len());
        }

        for key in 0..120 {
            assert_eq!(my_tree.get(&key), std_map.get(&key));
        }

        let my_keys: Vec<i32> = my_tree.in_order_keys().into_iter().copied().collect();
        let std_keys: Vec<i32> = std_map.keys().copied().collect();
        assert_eq!(my_keys, std_keys);
    }
}
