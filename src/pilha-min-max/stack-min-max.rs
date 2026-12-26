use std::io::{self,Write};
struct SpecialStack {
    st: Vec<(i32, i32, i32)>,
}

impl SpecialStack {
    // construtor
    fn new() -> Self {
        Self { st: Vec::new() }
    }

    // Adiciona um elemento no topo da pilha
    fn push(&mut self, x: i32) {
        let (new_min, new_max) = match self.st.last() {//pega o ultimo elem do topo
            Some(&(_, current_min,current_max)) =>{ //compara os elementos com o minimo e maximo atual 
                (x.min(current_min), x.max(current_max))
            }
            None => (x, x),
        };
        self.st.push((x, new_min,new_max));
    }

    // Remove o elemento do topo da pilha
    fn pop(&mut self) {
        if self.st.pop().is_some(){//verifica se tem algum elemento no topo 
            println!("topo removido");
        }else{
            println!("pilha vazia");
        }
    }

    // Retorna o elemento do topo
    fn peek(&self) -> i32 {
        match self.st.last() {
            Some(&(top, _,_)) => top,
            None => -1,
        }
    }

    // Retorna o menor elemento da pilha
    fn get_min(&self) -> i32 {
        match self.st.last() {
            Some(&(_, min,_)) => min,
            None => -1,
        }
    }
    fn get_max(&self) -> i32 {
        match self.st.last() {
            Some(&(_,_,max)) => max,
            None => -1,
        }
    }
}




fn main() {
    let mut st = SpecialStack::new();
    println!("Comandos: adicionar numero 'add num' | pop | max | min | topo | status | sair");
    loop{
        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler entrada");

        let partes: Vec<&str> = entrada.trim().split_whitespace().collect();
        match partes.as_slice(){
            ["add", num_str] => {
                // Tenta converter o texto para inteiro (i32)
                match num_str.parse::<i32>() {
                    Ok(num) => {
                        st.push(num);
                        println!("Adicionado: {num}");
                    }
                    Err(_) => println!("Erro: '{num_str}' não é um número válido."),
                }
            }
            ["pop"] => st.pop(),

            ["max"] => {
                println!(
                    "Máximo: {}",
                    st.get_max()
                );
            }
            ["min"] => {
                println!(
                    "Mínimo: {} ",
                    st.get_min(),
                );
            }
            ["topo"] => {
                println!(
                    "Topo: {}",
                    st.peek(),
                );
            }
            ["status"] => {
                println!(
                    "Topo: {} | Mínimo: {} | Máximo: {}",
                    st.peek(),
                    st.get_min(),
                    st.get_max()
                );
            }
            ["sair"] => {
                println!("Encerrando...");
                break;
            }
            _ => println!("Comando inválido. Use: add <numero>, pop, status ou sair"),   
        }
    }
}