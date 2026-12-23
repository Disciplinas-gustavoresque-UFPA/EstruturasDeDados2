use super::{prompt, read};
use estruturas_de_dados::encryption::{
    Aes, Blowfish, Des, TripleDes, Twofish, caesar_cipher, rc4, vigenere_cipher, xor_encrypt,
};
use std::fmt::Display;

pub fn run() {
    loop {
        println!("\n=== Cifras ===");
        println!("1) César  2) Vigenère  3) XOR  4) RC4");
        println!("5) AES  6) Blowfish  7) DES  8) 3DES  9) Twofish");
        println!("0) Voltar");
        let Some(option) = prompt("Opção: ") else {
            return;
        };

        match option.as_str() {
            "0" => return,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                encrypt(&option);
            }
            _ => println!("Opção inválida."),
        }
    }
}

/// Retorna `None` se faltar alguma entrada válida.
fn encrypt(option: &str) -> Option<()> {
    let text = prompt("Texto: ")?;
    if option == "1" {
        let shift = read("Deslocamento: ")?;
        println!("Cifrado: {}", caesar_cipher(&text, shift));
        return Some(());
    }

    // XOR e RC4 entram em pânico com chave vazia.
    let key = prompt("Chave: ")?;
    if key.is_empty() {
        println!("A chave não pode ser vazia.");
        return None;
    }
    let key_bytes = key.as_bytes();

    match option {
        "2" => println!("Cifrado: {}", vigenere_cipher(&text, &key, true)),
        "3" => println!("Hex: {}", hex(&xor_encrypt(text.as_bytes(), key_bytes))),
        "4" => println!("Hex: {}", rc4(text.as_bytes(), key_bytes)),
        "5" => block(&text, Aes::new(key_bytes), Aes::encrypt_block),
        "6" => block(&text, Blowfish::new(key_bytes), Blowfish::encrypt_block),
        "7" => block(&text, Des::new(key_bytes), Des::encrypt_block),
        "8" => block(&text, TripleDes::new(key_bytes), TripleDes::encrypt_block),
        "9" => block(&text, Twofish::new(key_bytes), Twofish::encrypt_block),
        _ => {}
    }
    Some(())
}

/// Cifras de bloco: o texto precisa ter exatamente `N` bytes.
fn block<C, E: Display, const N: usize>(
    text: &str,
    cipher: Result<C, E>,
    encrypt: fn(&C, &[u8; N]) -> [u8; N],
) {
    match (cipher, text.as_bytes().try_into()) {
        (Err(error), _) => println!("{error}"),
        (_, Err(_)) => println!("O texto precisa ter exatamente {N} bytes."),
        (Ok(cipher), Ok(input)) => println!("Hex: {}", hex(&encrypt(&cipher, input))),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
