//! Menu de terminal. Só lê a entrada e chama a biblioteca.

pub mod avl;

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
