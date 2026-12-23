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
