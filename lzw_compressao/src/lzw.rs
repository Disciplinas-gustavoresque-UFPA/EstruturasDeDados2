use std::collections::HashMap;

pub const MAX_DICT_SIZE: u16 = 4096; // 12 bits

/// Comprime uma fatia de bytes usando LZW e retorna um vetor de códigos u16.
pub fn compress(data: &[u8]) -> Vec<u16> {
    if data.is_empty() {
        return Vec::new();
    }

    // Dicionário inicial com os 256 valores possíveis de um byte (0..=255)
    let mut dict: HashMap<Vec<u8>, u16> = HashMap::new();
    for i in 0..=255u16 {
        dict.insert(vec![i as u8], i);
    }

    let mut next_code: u16 = 256;
    let mut w: Vec<u8> = Vec::new();
    let mut result: Vec<u16> = Vec::new();

    for &byte in data {
        let mut wc = w.clone();
        wc.push(byte);

        if dict.contains_key(&wc) {
            w = wc;
        } else {
            if let Some(&code) = dict.get(&w) {
                result.push(code);
            }

            if next_code < MAX_DICT_SIZE {
                dict.insert(wc, next_code);
                next_code += 1;
            }

            w = vec![byte];
        }
    }

    // Emite o código do último prefixo restante
    if !w.is_empty() {
        if let Some(&code) = dict.get(&w) {
            result.push(code);
        }
    }

    result
}

/// Descomprime um vetor de códigos u16 de volta para os bytes originais.
pub fn decompress(codes: &[u16]) -> Result<Vec<u8>, String> {
    if codes.is_empty() {
        return Ok(Vec::new());
    }

    let mut dict: Vec<Vec<u8>> = (0..=255u8).map(|b| vec![b]).collect();

    let first_code = codes[0] as usize;
    if first_code >= dict.len() {
        return Err(format!("Primeiro código LZW inválido: {}", codes[0]));
    }

    let mut w = dict[first_code].clone();
    let mut result = w.clone();

    for &code in &codes[1..] {
        let entry: Vec<u8> = if (code as usize) < dict.len() {
            dict[code as usize].clone()
        } else if code as usize == dict.len() {
            // Caso especial KwKwK: entry = w + w[0]
            let mut tmp = w.clone();
            tmp.push(w[0]);
            tmp
        } else {
            return Err(format!("Código LZW inválido: {}", code));
        };

        result.extend_from_slice(&entry);

        if dict.len() < MAX_DICT_SIZE as usize {
            let mut new_entry = w;
            new_entry.push(entry[0]);
            dict.push(new_entry);
        }

        w = entry;
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_simples() {
        let input = b"TOBEORNOTTOBEORTOBEORNOT";
        let compressed = compress(input);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(input.to_vec(), decompressed);
    }

    #[test]
    fn test_caso_kwkwk() {
        let input = b"ABABABABA";
        let compressed = compress(input);
        let decompressed = decompress(&compressed).unwrap();
        assert_eq!(input.to_vec(), decompressed);
    }

    #[test]
    fn test_vazio() {
        let compressed = compress(&[]);
        assert!(compressed.is_empty());
        let decompressed = decompress(&compressed).unwrap();
        assert!(decompressed.is_empty());
    }
}