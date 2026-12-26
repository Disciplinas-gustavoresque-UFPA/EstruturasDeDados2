#[derive(Debug, Clone)]
pub struct DisjointSet {
    // parent[i] guarda o "pai" do elemento i na árvore que representa o conjunto.
    // Quando parent[i] == i, significa que i é a raiz (representante) daquele grupo.
    parent: Vec<usize>,

    // size[r] guarda quantos elementos existem no conjunto cuja raiz é r.
    // Só faz sentido consultar size[r] quando r é uma raiz.
    size: Vec<usize>,

    // Quantidade total de conjuntos (grupos) separados no momento.
    components: usize,
}

impl DisjointSet {
    /// Cria n conjuntos separados: cada elemento de 0..n começa sozinho no seu próprio grupo.
    pub fn new(n: usize) -> Self {
        Self {
            // Ex.: para n = 4, parent começa como [0, 1, 2, 3]
            parent: (0..n).collect(),
            // Cada elemento começa com tamanho 1 no seu próprio conjunto
            size: vec![1; n],
            // Inicialmente há n grupos isolados
            components: n,
        }
    }

    /// Encontra a raiz (representante) do conjunto ao qual x pertence.
    /// Aplica "path compression" (compressão de caminho): durante a subida até a raiz,
    /// já aponta o pai direto para a raiz para deixar as próximas buscas bem mais rápidas.
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// Une os conjuntos que contêm `a` e `b`.
    /// Retorna `true` se houve união, ou `false` se `a` e `b` já estavam no mesmo conjunto.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let mut root_a = self.find(a);
        let mut root_b = self.find(b);

        // Se já têm a mesma raiz, já pertencem ao mesmo grupo: não faz nada.
        if root_a == root_b {
            return false;
        }

        // "Union by size": garante que `root_a` seja a raiz do conjunto MAIOR.
        // Pendurar a árvore menor na maior evita que a árvore fique alta demais.
        if self.size[root_a] < self.size[root_b] {
            std::mem::swap(&mut root_a, &mut root_b);
        }

        // `root_b` passa a ter `root_a` como pai
        self.parent[root_b] = root_a;
        // O tamanho do conjunto de `root_a` absorve o tamanho de `root_b`
        self.size[root_a] += self.size[root_b];
        // Como dois grupos viraram um, diminui 1 no total de componentes
        self.components -= 1;

        true
    }

    /// Verifica se `a` e `b` pertencem ao mesmo conjunto.
    pub fn connected(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    /// Retorna quantos elementos existem no conjunto de `x`.
    pub fn size_of(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }

    /// Retorna quantos conjuntos disjuntos existem atualmente.
    pub fn count(&self) -> usize {
        self.components
    }
}

fn main() {
    use std::io;
    // Começa com 6 elementos (0, 1, 2, 3, 4, 5), cada um no seu próprio grupo
    let mut dsu = DisjointSet::new(15);

    println!("Comandos disponíveis:");
    println!("  union <a> <b>     -> faz a união dos elementos ");
    println!("  connected <a> <b> -> verifica se a e b estão no mesmo conjunto");
    println!("  find <x>          -> mostra o representante (raiz) de x conjunto");
    println!("  size <x>          -> mostra o tamanho do conjunto de x contjunto");
    println!("  count             -> mostra a quantidade de conjuntos");
    println!("  sair              -> encerra o programa");

    loop {
        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler entrada");

        let partes: Vec<&str> = entrada.trim().split_whitespace().collect();
        match partes.as_slice() {
            ["union", a_str, b_str] => match (a_str.parse::<usize>(), b_str.parse::<usize>()) {
                (Ok(a), Ok(b)) => {
                    if dsu.union(a, b) {
                        println!("União realizada entre {a} e {b}.");
                    } else {
                        println!("{a} e {b} já pertencem ao mesmo conjunto.");
                    }
                }
                _ => println!("Erro: '{a_str}' ou '{b_str}' não é um índice (usize) válido."),
            },

            ["connected", a_str, b_str] => {
                match (a_str.parse::<usize>(), b_str.parse::<usize>()) {
                    (Ok(a), Ok(b)) => {
                        println!("Conectados ({a}, {b}): {}", dsu.connected(a, b));
                    }
                    _ => println!("Erro: '{a_str}' ou '{b_str}' não é um índice (usize) válido."),
                }
            }

            ["find", x_str] => match x_str.parse::<usize>() {
                Ok(x) => println!("Raiz de {x}: {}", dsu.find(x)),
                Err(_) => println!("Erro: '{x_str}' não é um índice (usize) válido."),
            },

            ["size", x_str] => match x_str.parse::<usize>() {
                Ok(x) => println!("Tamanho do conjunto de {x}: {}", dsu.size_of(x)),
                Err(_) => println!("Erro: '{x_str}' não é um índice (usize) válido."),
            },

            ["count"] => {
                println!("Total de conjuntos: {}", dsu.count());
            }

            ["sair"] => {
                println!("Encerrando...");
                break;
            }

            _ => println!(
                "Comando inválido. Use: union <a> <b>, connected <a> <b>, find <x>, size <x>, count ou sair"
            ),
        }
    }
}