pub struct UnionFind {
    //declarar a struct da dsu
    pai: Vec<usize>, //vetor para guardar os índices dos nós pai de cada elemento
    tamanho: Vec<usize>,
    num_conjuntos: usize,
}

impl UnionFind {
    //tentar deixar esse construtor melhor depois
    pub fn new(n: usize) -> Self {
        //n é o numero de elementos que vamos trabalhar

        let pai: Vec<usize> = (0..n).collect(); //jeito mais enxuto de declarar o vetor pai

        UnionFind {
            pai,
            tamanho: vec![1; n],
            num_conjuntos: n,
        }
    }

    pub fn find(&mut self, i: usize) -> usize {
        if self.pai[i] != i {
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

    pub fn print_state(&self) {
        println!("estrutura:");

        for (i, pai) in self.pai.iter().enumerate() {
            println!(
                "elemento {}: pai - {}, tamanho - {}",
                i, pai, self.tamanho[i]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estado_inicial() {
        let mut dsu = UnionFind::new(5);
        for i in 0..5 {
            assert_eq!(dsu.find(i), i);
        }
        assert_eq!(dsu.count(), 5);
    }

    #[test]
    fn test_representantes_distintos() {
        let mut dsu = UnionFind::new(5);
        assert_ne!(dsu.find(0), dsu.find(1));
        assert!(!dsu.is_same_set(2, 4));
    }

    #[test]
    fn test_conexao_e_transitividade() {
        let mut dsu = UnionFind::new(5);
        assert!(dsu.union(0, 1));
        assert!(dsu.union(1, 2));

        assert_eq!(dsu.find(0), dsu.find(2));
        assert!(dsu.is_same_set(0, 2));
        assert!(!dsu.is_same_set(0, 3));
    }

    #[test]
    fn test_uniao_redundante() {
        let mut dsu = UnionFind::new(5);
        assert!(dsu.union(0, 1));
        assert!(!dsu.union(0, 1));
        assert!(!dsu.union(1, 0));
    }

    #[test]
    fn test_tamanho_dos_grupos() {
        let mut dsu = UnionFind::new(5);
        dsu.union(0, 1); // tamanho 2
        dsu.union(2, 3); // tamanho 2
        dsu.union(3, 4); // tamanho 3

        dsu.union(0, 2); // une grupo de 2 com grupo de 3 -> 5
        assert_eq!(dsu.set_size(0), 5);
        assert_eq!(dsu.set_size(4), 5);
    }

    #[test]
    fn test_path_compression() {
        let mut dsu = UnionFind::new(4);
        // cria uma estrutura com altura > 1 manualmente para testar o achatamento
        dsu.pai[1] = 0;
        dsu.pai[2] = 1;
        dsu.pai[3] = 2;

        // antes do find(3), o pai de 3 é 2
        assert_eq!(dsu.pai[3], 2);

        // executa find(3) para comprimir o caminho até a raiz (0)
        assert_eq!(dsu.find(3), 0);

        // agora todos os nós no caminho devem apontar diretamente para 0
        assert_eq!(dsu.pai[3], 0);
        assert_eq!(dsu.pai[2], 0);
        assert_eq!(dsu.pai[1], 0);
    }

    #[test]
    fn test_contagem_de_conjuntos() {
        let mut dsu = UnionFind::new(5);
        assert_eq!(dsu.count(), 5);

        assert!(dsu.union(0, 1));
        assert_eq!(dsu.count(), 4);

        // união redundante não altera a contagem
        assert!(!dsu.union(0, 1));
        assert_eq!(dsu.count(), 4);

        assert!(dsu.union(2, 3));
        assert_eq!(dsu.count(), 3);
    }
}
