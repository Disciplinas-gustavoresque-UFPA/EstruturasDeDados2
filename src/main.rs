use estruturas_de_dados::trees::AvlTree;
use std::io::{self, Write};

fn main() {
    let mut tree = AvlTree::new();

    loop {
        println!("\n=== Árvore AVL ===");
        println!("1) Inserir  2) Remover  3) Buscar  4) Mostrar");
        println!("5) Demo: inserir de 1 a 1000  0) Sair");
        let Some(option) = prompt("Opção: ") else {
            break;
        };

        match option.as_str() {
            "1" => {
                if let Some(value) = read_number() {
                    let inserted = tree.insert(value);
                    println!("{}", if inserted { "Inserido." } else { "Já existe." });
                }
            }
            "2" => {
                if let Some(value) = read_number() {
                    let removed = tree.remove(&value);
                    println!("{}", if removed { "Removido." } else { "Não existe." });
                }
            }
            "3" => {
                if let Some(value) = read_number() {
                    let found = tree.contains(&value);
                    println!("{}", if found { "Encontrado." } else { "Não existe." });
                }
            }
            "4" => print!("{tree}"),
            "5" => demo(),
            "0" => break,
            _ => println!("Opção inválida."),
        }
    }
}

/// Usa uma árvore separada, sem mexer na árvore do usuário.
fn demo() {
    let mut tree = AvlTree::new();
    for value in 1..=1000 {
        tree.insert(value);
    }
    println!("{} valores, altura {}.", tree.len(), tree.height());
}

/// Lê uma linha. Retorna `None` no fim da entrada ou em erro de leitura.
fn prompt(message: &str) -> Option<String> {
    print!("{message}");
    io::stdout().flush().ok()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line).ok()? == 0 {
        return None;
    }
    Some(line.trim().to_string())
}

fn read_number() -> Option<i64> {
    let text = prompt("Número inteiro: ")?;
    let number = text.parse().ok();
    if number.is_none() {
        println!("Entrada inválida.");
    }
    number
}
