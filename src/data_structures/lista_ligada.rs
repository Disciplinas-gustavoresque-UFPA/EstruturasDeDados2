struct Node<T> {
    elem: T,
    next: Option<Box<Node<T>>>,
}

pub struct List<T> {
    head: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        List { head: None }
    }
}

impl<T> Default for List<T> {
    // evita o aviso `new_without_default` do Clippy
    fn default() -> Self {
        Self::new()
    }
}

// funcoes basicas para lista ligada
impl<T> List<T> {
    pub fn push(&mut self, elem: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { elem, next }));
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.elem)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.elem)
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::successors(self.head.as_deref(), |node| node.next.as_deref())
        .map(|node| &node.elem)
    }

    // O(n)
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    // Inverte a lista no próprio lugar, em O(n).
    pub fn reverse(&mut self) {
        let mut prev = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        self.head = prev;
    }
}

// drop iterativo para evitar estouro de pilha
impl<T> Drop for List<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    fn items(list: &List<i32>) -> Vec<i32> {
        list.iter().copied().collect()
    }

    #[test]
    fn empty_list() {
        let mut list: List<i32> = List::default();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.pop(), None);
        assert_eq!(list.peek(), None);
        assert_eq!(list.peek_mut(), None);
        list.reverse(); // inverter lista vazia não faz nada
        assert!(list.is_empty());
    }

    #[test]
    fn push_pop_lifo_order() {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);
        assert_eq!(list.len(), 3);
        assert_eq!(list.peek(), Some(&3));
        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
        assert!(list.is_empty());
    }

    #[test]
    fn peek_mut_changes_top() {
        let mut list = List::new();
        list.push(1);
        if let Some(top) = list.peek_mut() {
            *top = 10;
        }
        assert_eq!(list.pop(), Some(10));
    }

    #[test]
    fn reverse_inverts_order() {
        let mut list = List::new();
        for i in 1..=3 {
            list.push(i);
        }
        assert_eq!(items(&list), vec![3, 2, 1]);
        list.reverse();
        assert_eq!(items(&list), vec![1, 2, 3]);
        // um elemento só: continua igual
        let mut single = List::new();
        single.push(7);
        single.reverse();
        assert_eq!(items(&single), vec![7]);
    }

    #[test]
    fn drop_releases_all_elements() {
        // `Rc::strong_count` mostra quantos donos o marcador tem: 1 + um por nó.
        let marker = Rc::new(());
        {
            let mut list = List::new();
            for _ in 0..10 {
                list.push(Rc::clone(&marker));
            }
            assert_eq!(Rc::strong_count(&marker), 11);
        }
        assert_eq!(Rc::strong_count(&marker), 1);
    }

    #[test]
    fn drop_long_list_does_not_overflow_stack() {
        // Com o drop recursivo padrão, 1 milhão de nós estoura a pilha.
        let mut list = List::new();
        for i in 0..1_000_000 {
            list.push(i);
        }
        drop(list);
    }
}
