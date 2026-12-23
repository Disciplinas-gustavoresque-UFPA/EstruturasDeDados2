use super::{prompt, read};
use estruturas_de_dados::trees::AvlTree;

pub fn run() {
    let mut tree: AvlTree<i64> = AvlTree::new();

    loop {
        println!("\n=== Árvore AVL ===");
        println!("1) Inserir  2) Remover  3) Buscar  4) Mostrar");
        println!("5) Demo: inserir de 1 a 1000  0) Voltar");
        let Some(option) = prompt("Opção: ") else {
            return;
        };

        match option.as_str() {
            "1" => {
                if let Some(value) = read("Número inteiro: ") {
                    let inserted = tree.insert(value);
                    println!("{}", if inserted { "Inserido." } else { "Já existe." });
                }
            }
            "2" => {
                if let Some(value) = read("Número inteiro: ") {
                    let removed = tree.remove(&value);
                    println!("{}", if removed { "Removido." } else { "Não existe." });
                }
            }
            "3" => {
                if let Some(value) = read("Número inteiro: ") {
                    let found = tree.contains(&value);
                    println!("{}", if found { "Encontrado." } else { "Não existe." });
                }
            }
            "4" => print!("{tree}"),
            "5" => demo(),
            "0" => return,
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
