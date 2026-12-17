// SKEW HEAP (HEAP ASSIMETRICA AUTO-AJUSTAVEL) - ESTRUTURA NAO LINEAR

// No da arvore binaria alocado na heap via Box para permitir estrutura recursiva com tamanho conhecido em tempo de compilação.
#[derive(Debug)]
struct Node<T> {
    valor: T,
    esquerda: Option<Box<Node<T>>>,
    direita: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    // Cria um novo no folha sem filhos com o valor fornecido.
    fn new(valor: T) -> Box<Self> {
        Box::new(Self {
            valor,
            esquerda: None,
            direita: None,
        })
    }
}

// Fila de prioridade minima auto-ajustavel baseada em nos (nao linear).
// Nao armazena rank/npl/altura nos nos: o balanceamento amortizado O(log n)
// vem da fusao recursiva a direita seguida da troca dos filhos esquerdo e direito.
#[derive(Debug, Default)]
pub struct SkewHeap<T: Ord> {
    raiz: Option<Box<Node<T>>>,
    tamanho: usize,
}

impl<T: Ord> SkewHeap<T> {
    // Inicializa uma SkewHeap vazia com tamanho 0.
    pub fn new() -> Self {
        Self {
            raiz: None,
            tamanho: 0,
        }
    }

    // Retorna a quantidade atual de elementos armazenados na heap.
    pub fn len(&self) -> usize {
        self.tamanho
    }

    // Informa se a heap nao contem elementos (`true` quando vazia; nao indica erro).
    pub fn is_empty(&self) -> bool {
        self.tamanho == 0
    }

    // Retorna uma referencia imutavel ao menor elemento (na raiz), ou `None` se a heap estiver vazia.
    pub fn peek(&self) -> Option<&T> {
        self.raiz.as_deref().map(|no| &no.valor)
    }

    // Insere um novo elemento fundindo um no unitario com a raiz atual.
    // Incrementa `self.tamanho` em 1.
    pub fn insert(&mut self, valor: T) {
        let novo_no = Some(Node::new(valor));
        // Retira temporariamente a posse da raiz para fundir sem violar o borrow checker.
        let raiz_atual = self.raiz.take();
        self.raiz = Self::meld_nodes(raiz_atual, novo_no);
        self.tamanho += 1;
    }

    // Funde outra `SkewHeap` nesta instancia e esvazia `outra` (`outra.len()` passa a ser 0).
    // Se `outra` estiver vazia, a heap atual permanece inalterada.
    pub fn merge(&mut self, mut outra: Self) {
        let raiz_a = self.raiz.take();
        let raiz_b = outra.raiz.take();
        self.raiz = Self::meld_nodes(raiz_a, raiz_b);
        self.tamanho += outra.tamanho;
        // Zera o contador da heap consumida para manter consistencia apos mover sua raiz.
        outra.tamanho = 0;
    }

    // Remove e retorna o menor elemento (raiz), ou `None` se a heap estiver vazia.
    // Quando ha elementos, funde as subarvores esquerda e direita para formar a nova raiz.
    pub fn pop(&mut self) -> Option<T> {
        // Retorna `None` imediatamente se a heap estiver vazia.
        let raiz = self.raiz.take()?;
        let Node {
            valor,
            esquerda,
            direita,
        } = *raiz;

        // Reconstroi a heap fundindo os dois filhos da raiz removida.
        self.raiz = Self::meld_nodes(esquerda, direita);
        self.tamanho -= 1;
        Some(valor)
    }

    // Funde duas subarvores mantendo a invariante de min-heap (pai <= filhos).
    // Condicao de parada: quando uma ou ambas as subarvores sao `None`.
    fn meld_nodes(
        a: Option<Box<Node<T>>>,
        b: Option<Box<Node<T>>>,
    ) -> Option<Box<Node<T>>> {
        match (a, b) {
            (None, None) => None,
            (Some(no), None) | (None, Some(no)) => Some(no),
            (Some(mut menor), Some(mut maior)) => {
                // Garante que `menor` seja sempre a raiz de menor chave para 
                // preservar a min-heap.
                if maior.valor < menor.valor {
                    std::mem::swap(&mut menor, &mut maior);
                }

                // Funde recursivamente a subarvore direita de `menor` com `maior`.
                let direita_fundida = Self::meld_nodes(menor.direita.take(), Some(maior));

                // Troca os filhos (skew): a antiga esquerda vai para a direita e 
                // o resultado da fusao vai para a esquerda.
                menor.direita = menor.esquerda.take();
                menor.esquerda = direita_fundida;

                Some(menor)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifica recursivamente se todo no respeita `pai.valor <= filho.valor` 
    // em ambas as subarvores.
    fn verifica_invariante_min_heap<T: Ord>(no: &Option<Box<Node<T>>>) -> bool {
        match no {
            None => true,
            Some(atual) => {
                let ok_esq = match &atual.esquerda {
                    Some(esq) => {
                        atual.valor <= esq.valor && verifica_invariante_min_heap(&atual.esquerda)
                    }
                    None => true,
                };
                let ok_dir = match &atual.direita {
                    Some(dir) => {
                        atual.valor <= dir.valor && verifica_invariante_min_heap(&atual.direita)
                    }
                    None => true,
                };
                ok_esq && ok_dir
            }
        }
    }

    #[test]
    fn testa_heap_vazia_e_limites() {
        let mut heap: SkewHeap<i32> = SkewHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);

        // Fundir com uma heap vazia nao deve alterar a heap original.
        heap.insert(10);
        let vazia: SkewHeap<i32> = SkewHeap::new();
        heap.merge(vazia);
        assert_eq!(heap.len(), 1);
        assert_eq!(heap.peek(), Some(&10));
        assert!(verifica_invariante_min_heap(&heap.raiz));
    }

    #[test]
    fn testa_melhor_e_pior_caso_insercao_e_remocao() {
        // Caso crescente (elementos ja em ordem): cada nova insercao vira o novo minimo.
        let mut crescente = SkewHeap::new();
        for x in 1..=20 {
            crescente.insert(x);
            assert!(verifica_invariante_min_heap(&crescente.raiz));
            assert_eq!(crescente.peek(), Some(&1));
        }
        assert_eq!(crescente.len(), 20);

        let mut saida_cresc = Vec::new();
        while let Some(v) = crescente.pop() {
            assert!(verifica_invariante_min_heap(&crescente.raiz));
            saida_cresc.push(v);
        }
        assert_eq!(saida_cresc, (1..=20).collect::<Vec<_>>());
        assert!(crescente.is_empty());

        // Caso decrescente com duplicatas: exercita trocas frequentes na raiz e
        //  valores repetidos.
        let mut decrescente = SkewHeap::new();
        let entradas = [50, 40, 40, 30, 20, 10, 10, 5, 1];
        for &x in &entradas {
            decrescente.insert(x);
            assert!(verifica_invariante_min_heap(&decrescente.raiz));
        }
        assert_eq!(decrescente.len(), entradas.len());
        assert_eq!(decrescente.peek(), Some(&1));

        let mut saida_decr = Vec::new();
        while let Some(v) = decrescente.pop() {
            assert!(verifica_invariante_min_heap(&decrescente.raiz));
            saida_decr.push(v);
        }
        let mut esperado = entradas.to_vec();
        esperado.sort_unstable();
        assert_eq!(saida_decr, esperado);
    }

    #[test]
    fn testa_merge_de_duas_heaps_nao_vazias() {
        let mut h1 = SkewHeap::new();
        let mut h2 = SkewHeap::new();

        for x in [20, 5, 30, 12, 5] {
            h1.insert(x);
        }
        for x in [8, 2, 15, 25, 1, 8] {
            h2.insert(x);
        }

        h1.merge(h2);
        assert_eq!(h1.len(), 11);
        assert_eq!(h1.peek(), Some(&1));
        assert!(verifica_invariante_min_heap(&h1.raiz));

        let mut ordenado = Vec::new();
        while let Some(v) = h1.pop() {
            assert!(verifica_invariante_min_heap(&h1.raiz));
            ordenado.push(v);
        }
        assert_eq!(ordenado, vec![1, 2, 5, 5, 8, 8, 12, 15, 20, 25, 30]);
    }
}
