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

    // constroi uma min-heap d-aria a partir de um vettor existente
    pub fn heapify(d: usize, dados: Vec<T>) -> Self {
        assert!(d >= 2, "O fator de ramificacao d deve ser pelo menos 2");

        let mut heap = DaryHeap { dados, d };

        if heap.dados.len() > 1 {
            // comeca no pai do ultimo elemento e desce ate a raiz (id 0)
            let ultimo_pai = heap.pai(heap.dados.len() - 1);
            for idx in (0..=ultimo_pai).rev() {
                heap.sift_down(idx);
            }
        }

        heap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estado_inicial() {
        let heap: DaryHeap<i32> = DaryHeap::new(3);
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.peek(), None);
    }

    #[test]
    fn test_insercao_e_ordenacao() {
        let mut heap = DaryHeap::new(3);
        let valores = [15, 3, 9, 1, 20, 7, 4, 12];
        for v in valores {
            heap.push(v);
        }

        let mut resultado = Vec::new();
        while let Some(min) = heap.pop() {
            resultado.push(min);
        }

        assert_eq!(resultado, vec![1, 3, 4, 7, 9, 12, 15, 20]);
    }

    #[test]
    fn test_diferentes_fatores_d() {
        for d in [2, 3, 4, 5] {
            let mut heap = DaryHeap::new(d);
            let valores = [42, 10, 55, 2, 18, 7, 99, 1, 23];
            for v in valores {
                heap.push(v);
            }

            let mut ordenado = Vec::new();
            while let Some(min) = heap.pop() {
                ordenado.push(min);
            }

            assert_eq!(ordenado, vec![1, 2, 7, 10, 18, 23, 42, 55, 99]);
        }
    }

    #[test]
    fn test_peek_nao_remove() {
        let mut heap = DaryHeap::new(4);
        heap.push(10);
        heap.push(2);
        heap.push(8);

        assert_eq!(heap.peek(), Some(&2));
        assert_eq!(heap.len(), 3);
        assert_eq!(heap.pop(), Some(2));
        assert_eq!(heap.peek(), Some(&8));
        assert_eq!(heap.len(), 2);
    }

    #[test]
    fn test_duplicados_e_pop_vazio() {
        let mut heap = DaryHeap::new(3);
        assert_eq!(heap.pop(), None);

        for v in [5, 1, 5, 1, 3, 3] {
            heap.push(v);
        }

        let mut resultado = Vec::new();
        while let Some(min) = heap.pop() {
            resultado.push(min);
        }

        assert_eq!(resultado, vec![1, 1, 3, 3, 5, 5]);
        assert_eq!(heap.pop(), None);
    }

    #[test]
    #[should_panic]
    fn test_fator_d_invalido() {
        let _heap: DaryHeap<i32> = DaryHeap::new(1);
    }

    #[test]
    fn test_heapify() {
        let vazio: DaryHeap<i32> = DaryHeap::heapify(3, vec![]);
        assert!(vazio.is_empty());

        let mut heap = DaryHeap::heapify(3, vec![15, 3, 9, 1, 20, 7, 4, 12]);
        let mut resultado = Vec::new();
        while let Some(min) = heap.pop() {
            resultado.push(min);
        }

        assert_eq!(resultado, vec![1, 3, 4, 7, 9, 12, 15, 20]);
    }
}
