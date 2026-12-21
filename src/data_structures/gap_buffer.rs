//! Buffer de texto com uma lacuna na posição do cursor.

pub struct GapBuffer {
    buffer: Vec<char>,
    start: usize,
    end: usize,
}

impl GapBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec!['\0'; capacity],
            start: 0,
            end: capacity,
        }
    }

    pub fn len(&self) -> usize {
        self.buffer.len() - (self.end - self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Move o cursor para uma posição em caracteres, contando a partir de zero.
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

    /// Remove o caractere anterior ao cursor.
    pub fn backspace(&mut self) -> Option<char> {
        if self.start == 0 {
            return None;
        }
        self.start -= 1;
        Some(self.buffer[self.start])
    }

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
        assert_eq!(b.backspace(), None);
        b.insert('a');
        assert!(!b.move_to(2));
        assert!(b.move_to(0));
        b.insert('b');
        assert_eq!(b.text(), "ba");
    }
}
