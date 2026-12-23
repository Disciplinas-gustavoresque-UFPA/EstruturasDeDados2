mod menu;

fn main() {
    loop {
        println!("\n=== Estruturas de Dados II ===");
        println!("1) Árvore AVL");
        println!("2) Segment Tree");
        println!("3) Patricia Trie");
        println!("0) Sair");
        let Some(option) = menu::prompt("Opção: ") else {
            break;
        };

        match option.as_str() {
            "1" => menu::avl::run(),
            "2" => menu::segment::run(),
            "3" => menu::patricia::run(),
            "0" => break,
            _ => println!("Opção inválida."),
        }
    }
}
