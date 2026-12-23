//! Menu de terminal. Só lê a entrada e chama a biblioteca.

pub mod avl;
pub mod cifras;
pub mod listas;
pub mod patricia;
pub mod segment;

use std::io::{self, Write};
use std::str::FromStr;

/// Lê uma linha. Retorna `None` no fim da entrada ou em erro de leitura.
pub fn prompt(message: &str) -> Option<String> {
    print!("{message}");
    io::stdout().flush().ok()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line).ok()? == 0 {
        return None;
    }
    Some(line.trim().to_string())
}

/// Lê um valor, como um número, avisando se for inválido.
pub fn read<T: FromStr>(message: &str) -> Option<T> {
    let value = prompt(message)?.parse().ok();
    if value.is_none() {
        println!("Entrada inválida.");
    }
    value
}

/// Lê inteiros separados por espaço.
pub fn read_list() -> Option<Vec<i32>> {
    let line = prompt("Inteiros separados por espaço: ")?;
    let list: Result<Vec<i32>, _> = line.split_whitespace().map(str::parse).collect();
    match list {
        Ok(list) if !list.is_empty() => Some(list),
        _ => {
            println!("Entrada inválida.");
            None
        }
    }
}
