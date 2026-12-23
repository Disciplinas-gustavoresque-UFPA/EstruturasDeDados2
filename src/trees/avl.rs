//! Árvore AVL: árvore binária de busca que se rebalanceia a cada inserção.

use std::cmp::Ordering;

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    value: T,
    height: usize,
    left: Link<T>,
    right: Link<T>,
}

/// Conjunto ordenado, sem valores repetidos.
pub struct AvlTree<T> {
    root: Link<T>,
    len: usize,
}

impl<T: Ord> Default for AvlTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> AvlTree<T> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    /// Insere o valor; retorna `false` se ele já existia. O(log n).
    pub fn insert(&mut self, value: T) -> bool {
        let inserted = insert(&mut self.root, value);
        if inserted {
            self.len += 1;
        }
        inserted
    }

    /// Informa se o valor está na árvore. O(log n).
    pub fn contains(&self, value: &T) -> bool {
        let mut current = &self.root;
        while let Some(node) = current {
            match value.cmp(&node.value) {
                Ordering::Less => current = &node.left,
                Ordering::Greater => current = &node.right,
                Ordering::Equal => return true,
            }
        }
        false
    }

    /// Altura em nós: árvore vazia = 0, só a raiz = 1.
    pub fn height(&self) -> usize {
        height(&self.root)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

fn height<T>(link: &Link<T>) -> usize {
    link.as_ref().map_or(0, |node| node.height)
}

fn update_height<T>(node: &mut Node<T>) {
    node.height = 1 + height(&node.left).max(height(&node.right));
}

fn insert<T: Ord>(link: &mut Link<T>, value: T) -> bool {
    let Some(node) = link else {
        *link = Some(Box::new(Node {
            value,
            height: 1,
            left: None,
            right: None,
        }));
        return true;
    };
    let inserted = match value.cmp(&node.value) {
        Ordering::Less => insert(&mut node.left, value),
        Ordering::Greater => insert(&mut node.right, value),
        Ordering::Equal => false,
    };
    if inserted {
        rebalance(node);
    }
    inserted
}

/// Atualiza a altura e, se os lados diferirem em mais de 1, rotaciona.
fn rebalance<T>(node: &mut Box<Node<T>>) {
    update_height(node);
    let left = height(&node.left);
    let right = height(&node.right);

    if left > right + 1 {
        // Caso LR: gira o filho antes, transformando-o em LL.
        if let Some(child) = &mut node.left
            && height(&child.left) < height(&child.right)
        {
            rotate_left(child);
        }
        rotate_right(node);
    } else if right > left + 1 {
        // Caso RL: gira o filho antes, transformando-o em RR.
        if let Some(child) = &mut node.right
            && height(&child.right) < height(&child.left)
        {
            rotate_right(child);
        }
        rotate_left(node);
    }
}

/// O filho esquerdo sobe e a raiz atual vira seu filho direito.
fn rotate_right<T>(node: &mut Box<Node<T>>) {
    let Some(mut pivot) = node.left.take() else {
        return;
    };
    node.left = pivot.right.take();
    update_height(node);
    std::mem::swap(node, &mut pivot);
    node.right = Some(pivot);
    update_height(node);
}

/// O filho direito sobe e a raiz atual vira seu filho esquerdo.
fn rotate_left<T>(node: &mut Box<Node<T>>) {
    let Some(mut pivot) = node.right.take() else {
        return;
    };
    node.right = pivot.left.take();
    update_height(node);
    std::mem::swap(node, &mut pivot);
    node.left = Some(pivot);
    update_height(node);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Confere alturas e balanceamento, coletando os valores em ordem.
    fn check<'a, T>(link: &'a Link<T>, values: &mut Vec<&'a T>) -> usize {
        let Some(node) = link else {
            return 0;
        };
        let left = check(&node.left, values);
        values.push(&node.value);
        let right = check(&node.right, values);
        assert!(left.abs_diff(right) <= 1, "nó desbalanceado");
        assert_eq!(node.height, 1 + left.max(right));
        node.height
    }

    fn assert_valid(tree: &AvlTree<i32>) {
        let mut values = Vec::new();
        check(&tree.root, &mut values);
        assert!(values.is_sorted_by(|a, b| a < b));
        assert_eq!(values.len(), tree.len());
    }

    #[test]
    fn arvore_vazia() {
        let tree: AvlTree<i32> = AvlTree::new();
        assert!(tree.is_empty());
        assert_eq!(tree.height(), 0);
        assert!(!tree.contains(&1));
    }

    #[test]
    fn quatro_casos_de_rotacao() {
        // LL, RR, LR e RL, nesta ordem.
        for values in [[3, 2, 1], [1, 2, 3], [3, 1, 2], [1, 3, 2]] {
            let mut tree = AvlTree::new();
            for value in values {
                assert!(tree.insert(value));
                assert_valid(&tree);
            }
            assert_eq!(tree.height(), 2);
            assert_eq!(tree.root.as_ref().map(|node| node.value), Some(2));
        }
    }

    #[test]
    fn ignora_repetidos() {
        let mut tree = AvlTree::new();
        assert!(tree.insert(10));
        assert!(!tree.insert(10));
        assert_eq!(tree.len(), 1);
    }

    #[test]
    fn insercao_em_ordem_continua_balanceada() {
        let mut tree = AvlTree::new();
        for value in 1..=1000 {
            tree.insert(value);
        }
        assert_valid(&tree);
        assert_eq!(tree.height(), 10);
        assert!((1..=1000).all(|value| tree.contains(&value)));
        assert!(!tree.contains(&1001));
    }
}
