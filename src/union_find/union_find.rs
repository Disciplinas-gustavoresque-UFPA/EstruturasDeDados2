pub struct UnionFind{ //declarar a struct da dsu
    pai: Vec<usize>,  //vetor para guardar os índices dos nós pai de cada elemento
    tamanho: Vec<usize>,
    num_conjuntos: usize,
}

impl UnionFind{

    //tentar deixar esse construtor melhor depois
    pub fn new(n: usize) -> Self{ //n é o numero de elementos que vamos trabalhar

        let mut pai = Vec::with_capacity(n);

        //incializar cada elemento como seu próprio pai
        for i in 0..n{
            pai.push(i); 
        }

        UnionFind{
            pai, 
            tamanho: vec![1; n],
            num_conjuntos: n,
        }

    }

    pub fn find(&mut self, i: usize) -> usize{
        if self.pai[i] != i{ 
            let raiz = self.find(self.pai[i]);
            self.pai[i] = raiz; // path compression
        }

        self.pai[i]
    }

    pub fn union(&mut self, x: usize, y: usize) -> bool {
        //encontrar as raizes dos elementos:
        let raiz_x = self.find(x);
        let raiz_y = self.find(y);

        // se já têm a mesma raiz a união é redundante
        if raiz_x == raiz_y {
            return false;
        }

        // union by size: anexa a árvore menor na raiz da árvore maior
        // para manter a altura da estrutura a menor possível
        if self.tamanho[raiz_x] < self.tamanho[raiz_y] {

            self.pai[raiz_x] = raiz_y;
            self.tamanho[raiz_y] += self.tamanho[raiz_x]; // atualiza o tamanho do conjunto resultante

        } else {

            self.pai[raiz_y] = raiz_x;
            self.tamanho[raiz_x] += self.tamanho[raiz_y]; 
        }

        // como dois conjuntos viraram um, diminui a contagem total
        self.num_conjuntos -= 1;
        true
    }

    pub fn is_same_set(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }

    // retorna o número de elementos do conjunto que x pertence
    pub fn set_size(&mut self, x: usize) -> usize {
        // acha a raiz do conjunto (é nela que o tamanho total fica armazenado)
        let raiz = self.find(x);
        self.tamanho[raiz]
    }

    // retorna a quantidade atual de conjuntos disjuntos 
    pub fn count(&self) -> usize {
        self.num_conjuntos
    }

    pub fn print_state(&self){
        println!("estrutura:");

        for i in 0..self.pai.len(){
            println!("elemento {}: pai - {}", i, self.pai[i]);
        }
    }
}



