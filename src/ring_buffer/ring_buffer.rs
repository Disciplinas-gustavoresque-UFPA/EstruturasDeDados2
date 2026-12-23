pub struct RingBuffer<T> {
    dados: Vec<Option<T>>,
    head: usize,     // indice do proximo elemento a ser removido (pop)
    tail: usize,     // indice da proxima posicao livre para insercao (push)
    tamanho: usize,  // quantidade atual de elementos no buffer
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

}
