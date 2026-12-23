use super::{prompt, read, read_list};
use estruturas_de_dados::trees::SegmentTree;

pub fn run() {
    println!("\n=== Segment Tree ===");
    let Some(values) = read_list() else {
        return;
    };
    // A entrada é i32, então a soma não estoura o i64.
    let values: Vec<i64> = values.into_iter().map(i64::from).collect();
    let len = values.len();
    let mut tree = SegmentTree::build(&values);

    loop {
        println!("\nPosições de 0 a {}", len - 1);
        println!("1) Somar intervalo  2) Atualizar  0) Voltar");
        let Some(option) = prompt("Opção: ") else {
            return;
        };

        match option.as_str() {
            "1" => {
                let Some(start) = read::<usize>("Início: ") else {
                    continue;
                };
                let Some(end) = read::<usize>("Fim: ") else {
                    continue;
                };
                if start <= end && end < len {
                    println!("Soma: {}", tree.query(start, end));
                } else {
                    println!("Intervalo inválido.");
                }
            }
            "2" => {
                let Some(index) = read::<usize>("Posição: ") else {
                    continue;
                };
                let Some(value) = read::<i32>("Novo valor: ") else {
                    continue;
                };
                if index < len {
                    tree.update(index, i64::from(value));
                    println!("Atualizado.");
                } else {
                    println!("Posição inválida.");
                }
            }
            "0" => return,
            _ => println!("Opção inválida."),
        }
    }
}
