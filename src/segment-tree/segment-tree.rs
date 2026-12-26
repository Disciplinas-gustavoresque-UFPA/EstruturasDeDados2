use std::io::{self, Write};

pub struct SegmentTree<T, F> {
    n: usize,
    tree: Vec<T>,
    identity: T,
    op: F,
}

impl<T, F> SegmentTree<T, F>
where
    T: Copy,
    F: Fn(T, T) -> T,
{
    pub fn new(arr: &[T], identity: T, op: F) -> Self {
        let n = arr.len();
        let tree = vec![identity; 4 * n.max(1)];
        let mut st = Self {
            n,
            tree,
            identity,
            op,
        };
        if n > 0 {
            st.build(arr, 1, 0, n - 1);
        }
        st
    }

    fn build(&mut self, arr: &[T], node: usize, start: usize, end: usize) {
        if start == end {
            self.tree[node] = arr[start];
            return;
        }
        let mid = start + (end - start) / 2;
        self.build(arr, 2 * node, start, mid);
        self.build(arr, 2 * node + 1, mid + 1, end);
        self.tree[node] = (self.op)(self.tree[2 * node], self.tree[2 * node + 1]);
    }

    pub fn update(&mut self, idx: usize, val: T) {
        assert!(idx < self.n, "Índice fora dos limites");
        self.update_rec(1, 0, self.n - 1, idx, val);
    }

    fn update_rec(&mut self, node: usize, start: usize, end: usize, idx: usize, val: T) {
        if start == end {
            self.tree[node] = val;
            return;
        }
        let mid = start + (end - start) / 2;
        if idx <= mid {
            self.update_rec(2 * node, start, mid, idx, val);
        } else {
            self.update_rec(2 * node + 1, mid + 1, end, idx, val);
        }
        self.tree[node] = (self.op)(self.tree[2 * node], self.tree[2 * node + 1]);
    }

    pub fn query(&self, l: usize, r: usize) -> T {
        assert!(l <= r && r < self.n, "Intervalo de consulta inválido");
        self.query_rec(1, 0, self.n - 1, l, r)
    }

    fn query_rec(&self, node: usize, start: usize, end: usize, l: usize, r: usize) -> T {
        if r < start || end < l {
            return self.identity;
        }
        if l <= start && end <= r {
            return self.tree[node];
        }
        let mid = start + (end - start) / 2;
        let p1 = self.query_rec(2 * node, start, mid, l, r);
        let p2 = self.query_rec(2 * node + 1, mid + 1, end, l, r);
        (self.op)(p1, p2)
    }
}

fn main() {
    let tamanho = 15;
    let mut dados = vec![0_i64; tamanho];
    let mut seg = SegmentTree::new(&dados, 0_i64, |a, b| a + b);

    println!("Segment Tree inicializada com {tamanho} posições (índices 0..{}), todas com 0.", tamanho - 1);
    println!("Comandos disponíveis:");
    println!("  set <idx> <val>   -> define/adiciona o valor <val> na posição <idx>");
    println!("  add <idx> <delta> -> soma <delta> ao valor atual na posição <idx>");
    println!("  query <l> <r>     -> consulta a soma no intervalo inclusivo [l, r]");
    println!("  show              -> exibe os valores atuais do array");
    println!("  sair              -> encerra o programa");

    loop {
        print!("> ");
        io::stdout().flush().ok();

        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler entrada");

        let partes: Vec<&str> = entrada.trim().split_whitespace().collect();
        match partes.as_slice() {
            ["set", idx_str, val_str] => {
                match (idx_str.parse::<usize>(), val_str.parse::<i64>()) {
                    (Ok(idx), Ok(val)) if idx < tamanho => {
                        dados[idx] = val;
                        seg.update(idx, val);
                        println!("Posição {idx} definida para {val}.");
                    }
                    _ => println!(
                        "Erro: use 'set <idx> <val>' com idx entre 0 e {} e val inteiro (i64).",
                        tamanho - 1
                    ),
                }
            }

            ["add", idx_str, delta_str] => {
                match (idx_str.parse::<usize>(), delta_str.parse::<i64>()) {
                    (Ok(idx), Ok(delta)) if idx < tamanho => {
                        dados[idx] += delta;
                        seg.update(idx, dados[idx]);
                        println!("Posição {idx} atualizada para {}.", dados[idx]);
                    }
                    _ => println!(
                        "Erro: use 'add <idx> <delta>' com idx entre 0 e {} e delta inteiro (i64).",
                        tamanho - 1
                    ),
                }
            }

            ["query", l_str, r_str] => {
                match (l_str.parse::<usize>(), r_str.parse::<usize>()) {
                    (Ok(l), Ok(r)) if l <= r && r < tamanho => {
                        println!("Soma em [{l}, {r}]: {}", seg.query(l, r));
                    }
                    _ => println!(
                        "Erro: use 'query <l> <r>' com 0 <= l <= r < {tamanho}."
                    ),
                }
            }

            ["show"] => {
                println!("Array atual: {:?}", dados);
            }

            ["sair"] => {
                println!("Encerrando...");
                break;
            }

            _ => println!(
                "Comando inválido. Use: set <idx> <val>, add <idx> <delta>, query <l> <r>, show ou sair"
            ),
        }
    }
}