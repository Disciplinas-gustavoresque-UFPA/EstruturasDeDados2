mod menu;

fn main() {
    loop {
        println!("\n=== Estruturas de Dados II ===");
        println!("1) Árvore AVL");
        println!("0) Sair");
        let Some(option) = menu::prompt("Opção: ") else {
            break;
        };

        match option.as_str() {
            "1" => menu::avl::run(),
            "0" => break,
            _ => println!("Opção inválida."),
        }
    }
}
