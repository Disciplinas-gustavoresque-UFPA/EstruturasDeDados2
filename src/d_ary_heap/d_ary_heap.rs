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

    // insere um novo elemento na heap mantendo o min-heap
    pub fn push(&mut self, valor: T) {
        self.dados.push(valor);
        let ultimo = self.dados.len() - 1;
        self.sift_up(ultimo);
    }

    // remove e retorna o menor elemento (raiz) da heap, ou none se vazia
    pub fn pop(&mut self) -> Option<T> {
        if self.dados.is_empty() {
            return None;
        }

        let ultimo = self.dados.len() - 1;
        self.dados.swap(0, ultimo);
        let minimo = self.dados.pop();

        if !self.dados.is_empty() {
            self.sift_down(0);
        }

        minimo
    }

    // move o elemento em idx para cima até restaurar a propriedade de heap
    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let p = self.pai(idx);
            if self.dados[idx] < self.dados[p] {
                self.dados.swap(idx, p);
                idx = p;
            } else {
                break;
            }
        }
    }

    // move o elemento em idx para baixo
    fn sift_down(&mut self, mut idx: usize) {
        let n = self.dados.len();

        loop {
            let mut menor = idx;

            for k in 0..self.d {
                let f = self.filho(idx, k);
                if f < n && self.dados[f] < self.dados[menor] {
                    menor = f;
                }
            }

            if menor != idx {
                self.dados.swap(idx, menor);
                idx = menor;
            } else {
                break;
            }
        }
    }
}
