use estruturas_de_dados2::sorting::{insertion_sort, merge_sort, shell_sort};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug)]
struct Registro {
    chave: i32,
    origem: char,
}
impl PartialEq for Registro {
    fn eq(&self, other: &Self) -> bool {
        self.chave == other.chave
    }
}
impl Eq for Registro {}
impl PartialOrd for Registro {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Registro {
    fn cmp(&self, other: &Self) -> Ordering {
        self.chave.cmp(&other.chave)
    }
}

fn main() {
    let mut nomes = ["uva", "abacate", "banana", "uva"].map(String::from);
    shell_sort(&mut nomes);
    assert_eq!(nomes, ["abacate", "banana", "uva", "uva"]);
    let mut registros = [
        Registro {
            chave: 2,
            origem: 'a',
        },
        Registro {
            chave: 1,
            origem: 'b',
        },
        Registro {
            chave: 2,
            origem: 'c',
        },
    ];
    insertion_sort(&mut registros);
    assert_eq!(registros.map(|r| r.origem), ['b', 'a', 'c']);
    let mut inteiros = [i64::MAX, 0, i64::MIN, -1, 0];
    merge_sort(&mut inteiros);
    assert_eq!(inteiros, [i64::MIN, -1, 0, 0, i64::MAX]);
    let nan_positivo = f64::from_bits(0x7ff8_0000_0000_0000);
    let mut reais = [nan_positivo, 0.0, -0.0, f64::NEG_INFINITY, 2.0];
    reais.sort_by(f64::total_cmp);
    assert_eq!(reais[0], f64::NEG_INFINITY);
    assert!(reais[1].is_sign_negative() && !reais[2].is_sign_negative());
    assert!(reais[4].is_nan());
    println!("String: {nomes:?}");
    println!(
        "Origens apos insercao estavel: {:?}",
        registros.map(|r| r.origem)
    );
    println!("Inteiros: {inteiros:?}");
    println!("Floats em ordem total: {reais:?}");
    println!("Conferencias concluidas.");
}
