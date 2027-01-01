//! Árvore Rubro-Negra (Red-Black Tree) com balanceamento na inserção.

use std::cmp::Ordering;
use std::fmt::{self, Display};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
    Black,
    Red,
}

#[derive(Debug, Clone, Copy)]
enum Side {
    Left,
    Right,
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
    color: Color,
}

impl<T> Node<T> {
    fn new(value: T) -> Self {
        Self {
            value,
            left: None,
            right: None,
            color: Color::Red,
        }
    }

    fn child(&self, side: Side) -> &Option<Box<Node<T>>> {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    fn child_mut(&mut self, side: Side) -> &mut Option<Box<Node<T>>> {
        match side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }
}

/// Árvore Rubro-Negra (Red-Black Tree).
#[derive(Debug)]
pub struct RedBlackTree<T> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> Default for RedBlackTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> RedBlackTree<T> {
    /// Cria uma árvore vazia.
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    /// Retorna a quantidade de elementos na árvore.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se a árvore estiver vazia.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T: Ord> RedBlackTree<T> {
    /// Insere um valor na árvore, ignorando duplicados.
    pub fn insert(&mut self, value: T) {
        let (root, inserted) = Self::insert_rec(self.root.take(), value);
        self.root = root;

        if inserted {
            self.len += 1;
        }

        // A raiz é sempre preta.
        if let Some(root) = self.root.as_mut() {
            root.color = Color::Black;
        }
    }

    /// Verifica se o valor está presente na árvore.
    pub fn contains(&self, value: &T) -> bool {
        let mut current = self.root.as_deref();
        while let Some(node) = current {
            match value.cmp(&node.value) {
                Ordering::Less => current = node.left.as_deref(),
                Ordering::Greater => current = node.right.as_deref(),
                Ordering::Equal => return true,
            }
        }
        false
    }

    fn is_red(node: &Option<Box<Node<T>>>) -> bool {
        matches!(node.as_deref(), Some(n) if n.color == Color::Red)
    }

    fn recolor(mut node: Box<Node<T>>) -> Box<Node<T>> {
        if let Some(left) = node.left.as_mut() {
            left.color = Color::Black;
        }
        if let Some(right) = node.right.as_mut() {
            right.color = Color::Black;
        }
        node.color = Color::Red;
        node
    }

    fn rotate(mut node: Box<Node<T>>, direction: Side) -> Box<Node<T>> {
        let opposite = direction.opposite();
        let mut new_root = node
            .child_mut(opposite)
            .take()
            .expect("opposite child required for rotation");
        *node.child_mut(opposite) = new_root.child_mut(direction).take();
        *new_root.child_mut(direction) = Some(node);
        new_root
    }

    fn has_red_red_violation(node: &Node<T>, side: Side) -> bool {
        Self::is_red(node.child(side))
            && node
                .child(side)
                .as_deref()
                .is_some_and(|child| Self::is_red(&child.left) || Self::is_red(&child.right))
    }

    fn fix_violation(mut node: Box<Node<T>>, side: Side) -> Box<Node<T>> {
        let opposite = side.opposite();
        if Self::is_red(node.child(opposite)) {
            return Self::recolor(node);
        }

        let mut child = node
            .child_mut(side)
            .take()
            .expect("child required during rebalancing");
        if Self::is_red(child.child(opposite)) {
            child = Self::rotate(child, side);
        }

        child.color = Color::Black;
        *node.child_mut(side) = Some(child);
        node.color = Color::Red;
        Self::rotate(node, opposite)
    }

    fn balance(node: Box<Node<T>>) -> Box<Node<T>> {
        if node.color == Color::Red {
            return node;
        }

        if Self::has_red_red_violation(&node, Side::Left) {
            return Self::fix_violation(node, Side::Left);
        }

        if Self::has_red_red_violation(&node, Side::Right) {
            return Self::fix_violation(node, Side::Right);
        }

        node
    }

    fn insert_rec(node: Option<Box<Node<T>>>, value: T) -> (Option<Box<Node<T>>>, bool) {
        match node {
            None => (Some(Box::new(Node::new(value))), true),
            Some(mut current) => {
                let inserted = match value.cmp(&current.value) {
                    Ordering::Less => {
                        let (left, inserted) = Self::insert_rec(current.left.take(), value);
                        current.left = left;
                        inserted
                    }
                    Ordering::Greater => {
                        let (right, inserted) = Self::insert_rec(current.right.take(), value);
                        current.right = right;
                        inserted
                    }
                    Ordering::Equal => return (Some(current), false),
                };

                let balanced = if inserted {
                    Self::balance(current)
                } else {
                    current
                };
                (Some(balanced), inserted)
            }
        }
    }
}

impl<T: Display> RedBlackTree<T> {
    /// Imprime a estrutura da árvore na saída padrão.
    pub fn print_tree(&self) {
        print!("{self}");
    }

    fn color_label(color: Color) -> &'static str {
        match color {
            Color::Black => "B",
            Color::Red => "R",
        }
    }

    fn write_tree(
        node: &Option<Box<Node<T>>>,
        prefix: &str,
        connector: &str,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        if let Some(n) = node {
            writeln!(
                f,
                "{prefix}{connector}{}({})",
                n.value,
                Self::color_label(n.color)
            )?;

            if n.left.is_some() || n.right.is_some() {
                let extension = match connector {
                    "" => "",
                    "└── " => "    ",
                    _ => "│   ",
                };
                let next_prefix = format!("{prefix}{extension}");

                Self::write_tree(&n.left, &next_prefix, "├── ", f)?;
                Self::write_tree(&n.right, &next_prefix, "└── ", f)?;
            }
        }
        Ok(())
    }
}

impl<T: Display> Display for RedBlackTree<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Self::write_tree(&self.root, "", "", f)
    }
}

#[cfg(test)]
#[path = "red_black_tree_tests.rs"]
mod tests;
