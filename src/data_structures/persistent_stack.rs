use std::fmt;
use std::iter::FusedIterator;
use std::rc::Rc;

type Link<T> = Option<Rc<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

/// Pilha persistente imutável com compartilhamento estrutural via `Rc`.
pub struct PersistentStack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> PersistentStack<T> {
    #[must_use]
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::new()
    }

    /// Cria uma nova versão com `elem` no topo, compartilhando os nós da versão atual.
    #[must_use]
    pub fn push(&self, elem: T) -> Self {
        let new_node = Rc::new(Node {
            elem,
            next: self.head.clone(),
        });
        Self {
            head: Some(new_node),
            len: self.len + 1,
        }
    }

    /// Retorna referência ao elemento no topo sem alterar a pilha.
    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        self.head.as_deref().map(|node| &node.elem)
    }

    /// Retorna referência ao topo e a nova versão sem ele (não exige `T: Clone`).
    #[must_use]
    pub fn pop_ref(&self) -> Option<(&T, Self)> {
        self.head.as_deref().map(|node| {
            let next_stack = Self {
                head: node.next.clone(),
                len: self.len - 1,
            };
            (&node.elem, next_stack)
        })
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
            remaining: self.len,
        }
    }
}

impl<T: Clone> PersistentStack<T> {
    /// Retorna uma cópia do topo e a nova versão sem ele, preservando a versão atual.
    #[must_use]
    pub fn pop(&self) -> Option<(T, Self)> {
        self.head.as_deref().map(|node| {
            let next_stack = Self {
                head: node.next.clone(),
                len: self.len - 1,
            };
            (node.elem.clone(), next_stack)
        })
    }
}

impl<T> Default for PersistentStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for PersistentStack<T> {
    // Implementado manualmente para não exigir `T: Clone`, já que apenas o `Rc` do topo é clonado.
    fn clone(&self) -> Self {
        Self {
            head: self.head.clone(),
            len: self.len,
        }
    }
}

impl<T> Drop for PersistentStack<T> {
    // Desaloca iterativamente para evitar stack overflow em pilhas profundas,
    // parando assim que encontrar um nó ainda referenciado por outra versão.
    fn drop(&mut self) {
        let mut head = self.head.take();
        while let Some(node) = head {
            if let Ok(mut inner) = Rc::try_unwrap(node) {
                head = inner.next.take();
            } else {
                break;
            }
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for PersistentStack<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq> PartialEq for PersistentStack<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for PersistentStack<T> {}

impl<T> FromIterator<T> for PersistentStack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut stack = Self::new();
        for elem in iter {
            stack = stack.push(elem);
        }
        stack
    }
}

/// Iterador sobre os elementos de uma [`PersistentStack`] do topo até a base.
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
    remaining: usize,
}

impl<T> Clone for Iter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            next: self.next,
            remaining: self.remaining,
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Iter<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            self.remaining -= 1;
            &node.elem
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<T> FusedIterator for Iter<'_, T> {}

impl<'a, T> IntoIterator for &'a PersistentStack<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
#[path = "persistent_stack_tests.rs"]
mod tests;
