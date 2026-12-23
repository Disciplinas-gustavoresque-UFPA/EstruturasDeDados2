pub struct DaryHeap<T> {
    dados: Vec<T>,
    d: usize,
}

impl<T: Ord> DaryHeap<T> {
    // cria uma nova Min-Heap d-ária vazia.
    // precisa ter fator de ramificação d >= 2
    pub fn new(d: usize) -> Self {
        assert!(d >= 2, "O fator de ramificação d deve ser pelo menos 2");
        DaryHeap {
            dados: Vec::new(),
            d,
        }
    }

    // retorna o índice do nó pai de i
    fn pai(&self, i: usize) -> usize {
        (i - 1) / self.d
    }

    // retorna o índice do filho k de i
    fn filho(&self, i: usize, k: usize) -> usize {
        self.d * i + k + 1
    }

    // retorna a quantidade de elementos na heap
    pub fn len(&self) -> usize {
        self.dados.len()
    }

    // vê se a heap está vazia
    pub fn is_empty(&self) -> bool {
        self.dados.is_empty()
    }

    // consulta o menor elemento (raiz) sem remover ele
    pub fn peek(&self) -> Option<&T> {
        self.dados.first()
    }
}