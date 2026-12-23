use super::{prompt, read, read_list};
use estruturas_de_dados::{searching, sorting};

pub fn run() {
    println!("\n=== Busca e ordenação ===");
    let Some(values) = read_list() else {
        return;
    };

    loop {
        println!("\n1) Buscar  2) Mínimo e máximo");
        println!("3) Bubble  4) Insertion  5) Selection  0) Voltar");
        let Some(option) = prompt("Opção: ") else {
            return;
        };

        match option.as_str() {
            "1" => {
                if let Some(target) = read::<i32>("Procurar: ") {
                    match searching::find(&values, &target) {
                        Some(index) => println!("Está na posição {index}."),
                        None => println!("Não existe."),
                    }
                }
            }
            "2" => {
                let min = searching::min(&values);
                let max = searching::max(&values);
                if let (Some(min), Some(max)) = (min, max) {
                    println!("Mínimo: {min}  Máximo: {max}");
                }
            }
            "3" => show(&values, sorting::bubble_sort),
            "4" => show(&values, sorting::insertion_sort),
            "5" => show(&values, sorting::selection_sort),
            "0" => return,
            _ => println!("Opção inválida."),
        }
    }
}

/// Ordena uma cópia, para a lista digitada continuar igual.
fn show(values: &[i32], sort: fn(&mut [i32])) {
    let mut copy = values.to_vec();
    sort(&mut copy);
    println!("{copy:?}");
}
