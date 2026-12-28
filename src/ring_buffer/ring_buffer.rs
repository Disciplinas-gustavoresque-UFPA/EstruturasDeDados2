pub struct RingBuffer<T> {
    dados: Vec<Option<T>>,
    head: usize,    // indice do proximo elemento a ser removido (pop)
    tail: usize,    // indice da proxima posicao livre para insercao (push)
    tamanho: usize, // quantidade atual de elementos no buffer
}

impl<T> RingBuffer<T> {
    // cria um novo RingBuffer com a capacidade especificada.
    pub fn new(capacidade: usize) -> Self {
        assert!(capacidade > 0, "A capacidade deve ser maior que zero");

        let mut dados = Vec::with_capacity(capacidade);
        for _ in 0..capacidade {
            dados.push(None);
        }

        RingBuffer {
            dados,
            head: 0,
            tail: 0,
            tamanho: 0,
        }
    }

    // retorna a capacidade maxima do buffer.
    pub fn capacity(&self) -> usize {
        self.dados.len()
    }

    // retorna a quantidade atual de elementos armazenados.
    pub fn len(&self) -> usize {
        self.tamanho
    }

    // verifica se o buffer esta vazio.
    pub fn is_empty(&self) -> bool {
        self.tamanho == 0
    }

    // verifica se o buffer esta cheio.
    pub fn is_full(&self) -> bool {
        self.tamanho == self.capacity()
    }

    // insere um elemento no final do buffer
    // retorna Err(valor) se o buffer tiver cheio
    pub fn push(&mut self, valor: T) -> Result<(), T> {
        if self.is_full() {
            return Err(valor);
        }

        self.dados[self.tail] = Some(valor);
        self.tail = (self.tail + 1) % self.capacity();
        self.tamanho += 1;
        Ok(())
    }

    // remove e retorna o elemento mais antigo (FIFO), ou None se estiver vazio
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let valor = self.dados[self.head].take();
        self.head = (self.head + 1) % self.capacity();
        self.tamanho -= 1;
        valor
    }

    // retorna uma referencia ao elemento mais antigo sem remover ele
    pub fn peek(&self) -> Option<&T> {
        if self.is_empty() {
            return None;
        }

        self.dados[self.head].as_ref()
    }

    // remove todos os elementos do buffer sem alterar sua capacidade
    pub fn clear(&mut self) {
        for slot in &mut self.dados {
            *slot = None;
        }
        self.head = 0;
        self.tail = 0;
        self.tamanho = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estado_inicial() {
        let mut buf: RingBuffer<i32> = RingBuffer::new(3);
        assert_eq!(buf.capacity(), 3);
        assert_eq!(buf.len(), 0);
        assert!(buf.is_empty());
        assert!(!buf.is_full());
        assert_eq!(buf.peek(), None);
        assert_eq!(buf.pop(), None);
    }

    #[test]
    fn test_push_pop_fifo_e_peek() {
        let mut buf = RingBuffer::new(3);
        assert_eq!(buf.push(10), Ok(()));
        assert_eq!(buf.push(20), Ok(()));
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.peek(), Some(&10));

        assert_eq!(buf.pop(), Some(10));
        assert_eq!(buf.peek(), Some(&20));
        assert_eq!(buf.pop(), Some(20));
        assert!(buf.is_empty());
        assert_eq!(buf.peek(), None);
    }

    #[test]
    fn test_buffer_cheio() {
        let mut buf = RingBuffer::new(2);
        assert_eq!(buf.push(1), Ok(()));
        assert_eq!(buf.push(2), Ok(()));
        assert!(buf.is_full());

        // Ao tentar inserir com o buffer cheio, retorna Err(valor).
        assert_eq!(buf.push(3), Err(3));
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.peek(), Some(&1));
    }

    #[test]
    fn test_wrap_around_circular() {
        let mut buf = RingBuffer::new(3);
        assert_eq!(buf.push(1), Ok(()));
        assert_eq!(buf.push(2), Ok(()));
        assert_eq!(buf.push(3), Ok(()));

        // Remove os dois primeiros para liberar espaco no inicio do array.
        assert_eq!(buf.pop(), Some(1));
        assert_eq!(buf.pop(), Some(2));

        // Novas insercoes devem dar a volta (wrap-around) sem perder a ordem FIFO.
        assert_eq!(buf.push(4), Ok(()));
        assert_eq!(buf.push(5), Ok(()));
        assert!(buf.is_full());

        assert_eq!(buf.pop(), Some(3));
        assert_eq!(buf.pop(), Some(4));
        assert_eq!(buf.pop(), Some(5));
        assert!(buf.is_empty());
    }

    #[test]
    fn test_clear() {
        let mut buf = RingBuffer::new(3);
        let _ = buf.push(10);
        let _ = buf.push(20);

        buf.clear();
        assert!(buf.is_empty());
        assert_eq!(buf.len(), 0);
        assert_eq!(buf.capacity(), 3);
        assert_eq!(buf.pop(), None);

        // Deve continuar funcionando normalmente apos o clear.
        assert_eq!(buf.push(99), Ok(()));
        assert_eq!(buf.pop(), Some(99));
    }

    #[test]
    #[should_panic(expected = "A capacidade deve ser maior que zero")]
    fn test_capacidade_zero_panic() {
        let _buf: RingBuffer<i32> = RingBuffer::new(0);
    }
}
