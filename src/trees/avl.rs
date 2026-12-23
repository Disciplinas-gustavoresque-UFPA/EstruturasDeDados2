//! Árvore AVL: árvore binária de busca que se rebalanceia a cada inserção.

use std::cmp::Ordering;
use std::fmt;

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

    /// Remove o valor; retorna `false` se ele não existia. O(log n).
    pub fn remove(&mut self, value: &T) -> bool {
        let removed = remove(&mut self.root, value);
        if removed {
            self.len -= 1;
        }
        removed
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

fn remove<T: Ord>(link: &mut Link<T>, value: &T) -> bool {
    let Some(node) = link else {
        return false;
    };
    let removed = match value.cmp(&node.value) {
        Ordering::Less => remove(&mut node.left, value),
        Ordering::Greater => remove(&mut node.right, value),
        Ordering::Equal => {
            match take_min(&mut node.right) {
                // O sucessor (menor valor da direita) ocupa o lugar.
                Some(successor) => node.value = successor,
                // Sem filho direito: o esquerdo (ou nada) sobe.
                None => {
                    *link = node.left.take();
                    return true;
                }
            }
            true
        }
    };
    if removed {
        rebalance(node);
    }
    removed
}

/// Retira o menor valor da subárvore, rebalanceando na volta.
fn take_min<T>(link: &mut Link<T>) -> Option<T> {
    let node = link.as_mut()?;
    if node.left.is_some() {
        let min = take_min(&mut node.left);
        rebalance(node);
        min
    } else {
        let node = link.take()?;
        *link = node.right;
        Some(node.value)
    }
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

impl<T: fmt::Display> fmt::Display for AvlTree<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.root.is_none() {
            return writeln!(f, "(árvore vazia)");
        }
        draw(&self.root, 0, f)
    }
}

/// Visita direita, nó e esquerda: a árvore sai deitada, raiz à esquerda.
fn draw<T: fmt::Display>(link: &Link<T>, depth: usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let Some(node) = link else {
        return Ok(());
    };
    draw(&node.right, depth + 1, f)?;
    writeln!(f, "{:indent$}{}", "", node.value, indent = 4 * depth)?;
    draw(&node.left, depth + 1, f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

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

    #[test]
    fn remocao_nos_tres_casos() {
        let mut tree = AvlTree::new();
        for value in [50, 30, 70, 20, 40, 60, 80] {
            tree.insert(value);
        }
        // Folha, nó com um filho e nó com dois filhos.
        for value in [20, 30, 50] {
            assert!(tree.remove(&value));
            assert!(!tree.contains(&value));
            assert_valid(&tree);
        }
        assert!(!tree.remove(&99));
        assert_eq!(tree.len(), 4);
    }

    #[test]
    fn operacoes_aleatorias_comparadas_com_btreeset() {
        // Xorshift com semente fixa: o teste se repete sempre igual.
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut tree = AvlTree::new();
        let mut reference = BTreeSet::new();
        for _ in 0..5_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = (state % 200) as i32;
            if (state >> 32).is_multiple_of(2) {
                assert_eq!(tree.insert(value), reference.insert(value));
            } else {
                assert_eq!(tree.remove(&value), reference.remove(&value));
            }
            assert_eq!(tree.contains(&value), reference.contains(&value));
            assert_valid(&tree);
        }
        let mut values = Vec::new();
        check(&tree.root, &mut values);
        assert!(values.into_iter().eq(reference.iter()));
    }

    #[test]
    fn desenho_deitado() {
        let mut tree = AvlTree::new();
        assert_eq!(tree.to_string(), "(árvore vazia)\n");
        for value in [1, 2, 3] {
            tree.insert(value);
        }
        assert_eq!(tree.to_string(), "    3\n2\n    1\n");
    }
}
