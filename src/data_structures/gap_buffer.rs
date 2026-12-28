//! Buffer de texto com uma lacuna na posição do cursor.
//! As posições e o tamanho são medidos em `char` (valores escalares Unicode).

pub struct GapBuffer {
    buffer: Vec<char>,
    start: usize,
    end: usize,
}

impl GapBuffer {
    /// Cria um buffer vazio em O(capacity).
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec!['\0'; capacity],
            start: 0,
            end: capacity,
        }
    }

    /// Retorna o tamanho do texto em O(1).
    pub fn len(&self) -> usize {
        self.buffer.len() - (self.end - self.start)
    }

    /// Verifica se o texto está vazio em O(1).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Move o cursor em O(d), sendo d a distância percorrida em `char`.
    /// Aceita posições de zero até `len()` e retorna false fora desse intervalo.
    pub fn move_to(&mut self, pos: usize) -> bool {
        if pos > self.len() {
            return false;
        }

        let gap = self.end - self.start;
        if pos < self.start {
            self.buffer.copy_within(pos..self.start, pos + gap);
        } else if pos > self.start {
            self.buffer.copy_within(self.end..pos + gap, self.start);
        }

        self.start = pos;
        self.end = pos + gap;
        true
    }

    /// Insere no cursor em O(1) amortizado. Expandir o buffer custa O(n).
    pub fn insert(&mut self, ch: char) {
        if self.start == self.end {
            // Abre espaço no cursor e desloca o restante do texto para a direita.
            let size = self.buffer.len();
            let extra = size.max(1);
            self.buffer.resize(size + extra, '\0');
            self.end += extra;
            self.buffer.copy_within(self.start..size, self.end);
        }

        self.buffer[self.start] = ch;
        self.start += 1;
    }

    /// Remove o caractere anterior ao cursor em O(1).
    pub fn backspace(&mut self) -> Option<char> {
        if self.start == 0 {
            return None;
        }
        self.start -= 1;
        Some(self.buffer[self.start])
    }

    /// Remove o caractere à frente do cursor em O(1).
    pub fn delete(&mut self) -> Option<char> {
        let ch = *self.buffer.get(self.end)?;
        self.end += 1;
        Some(ch)
    }

    // Contribuicao de Ingrid Noronha

    /// Remove ate `count` caracteres a frente do cursor em O(1).
    /// Retorna a quantidade de caracteres efetivamente removidos.
    /// Preserva a posicao do cursor e nao desloca os demais caracteres.
    pub fn delete_range(&mut self, count: usize) -> usize {
        let available = self.buffer.len() - self.end;
        let removed = count.min(available);

        self.end += removed;

        removed
    }

    /// Reconstrói o texto em O(n), sendo n a quantidade de `char`.
    pub fn text(&self) -> String {
        let mut text: String = self.buffer[..self.start].iter().collect();
        text.extend(&self.buffer[self.end..]);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::GapBuffer;

    #[test]
    fn edit_middle() {
        let mut b = GapBuffer::new(4);
        for ch in "café".chars() {
            b.insert(ch);
        }
        assert!(b.move_to(2));
        b.insert('x');
        assert_eq!(b.text(), "caxfé");
        assert_eq!(b.backspace(), Some('x'));
        assert!(b.move_to(4));
        assert_eq!(b.text(), "café");
        assert_eq!(b.len(), 4);
    }

    #[test]
    fn empty_and_limits() {
        let mut b = GapBuffer::new(0);
        assert!(b.is_empty());
        assert_eq!(b.delete(), None);
        assert_eq!(b.backspace(), None);
        b.insert('a');
        assert!(!b.move_to(2));
        assert!(b.move_to(0));
        b.insert('b');
        assert_eq!(b.text(), "ba");
    }

    #[test]
    fn compare_with_vec() {
        let mut b = GapBuffer::new(4);
        let mut model: Vec<char> = "aé🦀日".chars().collect();
        for &ch in &model {
            b.insert(ch);
        }
        assert_eq!(b.delete(), None);

        assert!(b.move_to(2));
        b.insert('x');
        model.insert(2, 'x');
        assert_eq!(b.text(), model.iter().collect::<String>());

        assert_eq!(b.delete(), Some(model.remove(3)));
        assert_eq!(b.backspace(), Some(model.remove(2)));
        assert_eq!(b.text(), model.iter().collect::<String>());

        assert!(b.move_to(0));
        while !model.is_empty() {
            assert_eq!(b.delete(), Some(model.remove(0)));
            assert_eq!(b.text(), model.iter().collect::<String>());
            assert_eq!(b.len(), model.len());
        }
        assert_eq!(b.delete(), None);
    }

    // Contribuicao da Ingrid Noronha
    // Testes da remocao de blocos de caracteres.

    #[test]
    fn delete_range_middle() {
        let mut b = GapBuffer::new(8);

        for ch in "abcdef".chars() {
            b.insert(ch);
        }

        assert!(b.move_to(2));
        assert_eq!(b.delete_range(2), 2);
        assert_eq!(b.text(), "abef");
        assert_eq!(b.len(), 4);

        // O cursor deve permanecer na mesma posicao.
        b.insert('X');
        assert_eq!(b.text(), "abXef");
    }

    #[test]
    fn delete_range_exceeds_available() {
        let mut b = GapBuffer::new(4);

        for ch in "abcdef".chars() {
            b.insert(ch);
        }

        assert!(b.move_to(3));
        assert_eq!(b.delete_range(100), 3);
        assert_eq!(b.text(), "abc");
        assert_eq!(b.len(), 3);
        assert_eq!(b.delete_range(1), 0);
    }

    #[test]
    fn delete_range_empty_and_zero() {
        let mut b = GapBuffer::new(0);

        assert_eq!(b.delete_range(10), 0);
        assert!(b.is_empty());

        b.insert('a');
        assert!(b.move_to(0));

        assert_eq!(b.delete_range(0), 0);
        assert_eq!(b.text(), "a");
        assert_eq!(b.len(), 1);
    }

    #[test]
    fn delete_range_unicode() {
        let mut b = GapBuffer::new(2);

        for ch in "aé🦀日z".chars() {
            b.insert(ch);
        }

        assert!(b.move_to(1));
        assert_eq!(b.delete_range(3), 3);
        assert_eq!(b.text(), "az");
        assert_eq!(b.len(), 2);
    }

    #[test]
    fn delete_range_maximum_count() {
        let mut b = GapBuffer::new(4);

        for ch in "abcdef".chars() {
            b.insert(ch);
        }

        assert!(b.move_to(0));
        assert_eq!(b.delete_range(usize::MAX), 6);
        assert!(b.is_empty());
        assert_eq!(b.text(), "");

        // O buffer deve continuar utilizavel.
        b.insert('X');
        assert_eq!(b.text(), "X");
    }

    #[test]
    fn delete_range_matches_repeated_delete() {
        let original = "abcé🦀日xyz";
        let length = original.chars().count();

        for pos in 0..=length {
            for count in 0..=length + 2 {
                let mut batch = GapBuffer::new(2);
                let mut individual = GapBuffer::new(2);

                for ch in original.chars() {
                    batch.insert(ch);
                    individual.insert(ch);
                }

                assert!(batch.move_to(pos));
                assert!(individual.move_to(pos));

                let removed = batch.delete_range(count);

                let mut expected = 0;
                for _ in 0..count {
                    if individual.delete().is_none() {
                        break;
                    }
                    expected += 1;
                }

                assert_eq!(removed, expected);
                assert_eq!(batch.text(), individual.text());
                assert_eq!(batch.len(), individual.len());
                assert_eq!(batch.start, individual.start);
                assert_eq!(batch.end, individual.end);
            }
        }
    }
}
