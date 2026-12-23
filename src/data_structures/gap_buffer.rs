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
}
