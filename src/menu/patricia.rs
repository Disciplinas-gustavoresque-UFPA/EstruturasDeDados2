use super::prompt;
use estruturas_de_dados::data_structures::patricia_trie::PatriciaTrie;

pub fn run() {
    let mut trie = PatriciaTrie::new();

    loop {
        println!("\n=== Patricia Trie ===");
        println!("1) Inserir palavra  2) Buscar palavra  0) Voltar");
        let Some(option) = prompt("Opção: ") else {
            return;
        };

        match option.as_str() {
            "1" | "2" => {
                let Some(word) = prompt("Palavra: ") else {
                    return;
                };
                if word.is_empty() {
                    println!("Palavra vazia.");
                } else if option == "1" {
                    trie.insert(&word);
                    println!("Inserida.");
                } else {
                    let found = trie.search(&word);
                    println!("{}", if found { "Encontrada." } else { "Não existe." });
                }
            }
            "0" => return,
            _ => println!("Opção inválida."),
        }
    }
}
