// Algoritmo de Compressão Lempel-Ziv 77 (LZ77)
// Autor: Juan Carlo Teles Martins
// Disciplina: Estrutura de Dados 2 - UFPA

/// Palavra de código gerada pelo compressor LZ77 no formato `(p, l, c)`.
/// - `offset` (`p`): recuo no dicionário a partir do início do buffer.
/// - `length` (`l`): comprimento da subsequência casada.
/// - `next_symbol` (`c`): próximo byte após a subsequência (`None` se atingir o fim da entrada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lz77Token {
    pub offset: usize,
    pub length: usize,
    pub next_symbol: Option<u8>,
}

impl Lz77Token {
    pub const fn new(offset: usize, length: usize, next_symbol: Option<u8>) -> Self {
        Self {
            offset,
            length,
            next_symbol,
        }
    }
}

/// Erros possíveis durante a descompressão LZ77.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lz77Error {
    /// O recuo `offset` ultrapassa a quantidade de bytes já decodificados.
    InvalidOffset {
        token_position: usize,
        offset: usize,
        decoded_len: usize,
    },
}

/// Compressor e descompressor baseado no algoritmo Lempel-Ziv 77 (janelas deslizantes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lz77 {
    dictionary_size: usize,
    buffer_size: usize,
}

impl Default for Lz77 {
    fn default() -> Self {
        Self::new()
    }
}

impl Lz77 {
    /// Cria uma instância com tamanhos padrão de janela (4096 bytes de dicionário e 32 de buffer).
    pub const fn new() -> Self {
        Self {
            dictionary_size: 4096,
            buffer_size: 32,
        }
    }

    /// Cria uma instância com dimensões personalizadas para o dicionário (`Nd`) e o buffer (`Nb`).
    pub fn with_windows(dictionary_size: usize, buffer_size: usize) -> Self {
        assert!(
            buffer_size > 0,
            "O tamanho do buffer deve ser maior que zero"
        );
        Self {
            dictionary_size,
            buffer_size,
        }
    }

    /// Comprime uma fatia de bytes deslocando as janelas contíguas de dicionário e buffer.
    pub fn compress(&self, input: &[u8]) -> Vec<Lz77Token> {
        if input.is_empty() {
            return Vec::new();
        }

        let mut tokens = Vec::new();
        let mut cursor = 0;

        while cursor < input.len() {
            let dict_start = cursor.saturating_sub(self.dictionary_size);
            let lookahead_end = (cursor + self.buffer_size).min(input.len());
            let max_match_len = lookahead_end - cursor;

            let mut best_offset = 0;
            let mut best_length = 0;

            // Busca no dicionário a maior subsequência que casa com o início do buffer.
            for candidate_start in dict_start..cursor {
                let mut length = 0;
                while length < max_match_len
                    && input[candidate_start + length] == input[cursor + length]
                {
                    length += 1;
                }

                // Em caso de empate de comprimento, mantém o menor recuo `p` mais recente.
                if length >= best_length && length > 0 {
                    best_length = length;
                    best_offset = cursor - candidate_start;
                }
            }

            if best_length == 0 {
                tokens.push(Lz77Token::new(0, 0, Some(input[cursor])));
                cursor += 1;
            } else {
                let next_symbol = input.get(cursor + best_length).copied();
                tokens.push(Lz77Token::new(best_offset, best_length, next_symbol));
                cursor += best_length + 1;
            }
        }

        tokens
    }

    /// Reconstrói os bytes originais a partir das tuplas `(p, l, c)`.
    pub fn decompress(&self, tokens: &[Lz77Token]) -> Result<Vec<u8>, Lz77Error> {
        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let mut output = Vec::new();

        for (pos, &token) in tokens.iter().enumerate() {
            if token.offset > output.len() {
                return Err(Lz77Error::InvalidOffset {
                    token_position: pos,
                    offset: token.offset,
                    decoded_len: output.len(),
                });
            }

            // Copia byte a byte para suportar casamentos sobrepostos (quando `length > offset`).
            let start = output.len() - token.offset;
            for i in 0..token.length {
                let byte = output[start + i];
                output.push(byte);
            }

            if let Some(byte) = token.next_symbol {
                output.push(byte);
            }
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_codificacao_exemplo_bananabanabofana() {
        let lz77 = Lz77::with_windows(6, 4);
        let entrada = b"bananabanabofana";
        let tokens = lz77.compress(entrada);

        let esperado = vec![
            Lz77Token::new(0, 0, Some(b'b')),
            Lz77Token::new(0, 0, Some(b'a')),
            Lz77Token::new(0, 0, Some(b'n')),
            Lz77Token::new(2, 3, Some(b'b')),
            Lz77Token::new(4, 4, Some(b'o')),
            Lz77Token::new(0, 0, Some(b'f')),
            Lz77Token::new(6, 3, None),
        ];

        assert_eq!(tokens, esperado);
        let decodificado = lz77.decompress(&tokens).unwrap();
        assert_eq!(decodificado, entrada);
    }

    #[test]
    fn testa_decodificacao_exemplo_papaiapaiabofaias() {
        let lz77 = Lz77::default();
        let tokens = vec![
            Lz77Token::new(0, 0, Some(b'p')),
            Lz77Token::new(0, 0, Some(b'a')),
            Lz77Token::new(2, 2, Some(b'i')),
            Lz77Token::new(4, 5, Some(b'b')),
            Lz77Token::new(0, 0, Some(b'o')),
            Lz77Token::new(0, 0, Some(b'f')),
            Lz77Token::new(6, 3, Some(b's')),
        ];

        let decodificado = lz77.decompress(&tokens).unwrap();
        assert_eq!(decodificado, b"papaiapaiabofaias");
    }

    #[test]
    fn testa_entrada_vazia_e_utf8() {
        let lz77 = Lz77::new();

        assert!(lz77.compress(b"").is_empty());
        assert_eq!(lz77.decompress(&[]).unwrap(), b"");

        let texto = "compressão deslizante LZ77 em Rust: abababbbbbbbaba".as_bytes();
        let comprimido = lz77.compress(texto);
        let restaurado = lz77.decompress(&comprimido).unwrap();
        assert_eq!(restaurado, texto);
    }

    #[test]
    fn testa_dados_binarios_e_dicionario_zero() {
        let dados: Vec<u8> = (0..=255).cycle().take(1024).collect();

        let lz77 = Lz77::new();
        let comprimido = lz77.compress(&dados);
        assert_eq!(lz77.decompress(&comprimido).unwrap(), dados);

        let sem_dicionario = Lz77::with_windows(0, 8);
        let tokens_literais = sem_dicionario.compress(b"abc");
        assert_eq!(
            tokens_literais,
            vec![
                Lz77Token::new(0, 0, Some(b'a')),
                Lz77Token::new(0, 0, Some(b'b')),
                Lz77Token::new(0, 0, Some(b'c')),
            ]
        );
        assert_eq!(sem_dicionario.decompress(&tokens_literais).unwrap(), b"abc");
    }

    #[test]
    fn testa_erro_offset_invalido_na_descompressao() {
        let lz77 = Lz77::new();
        let tokens_invalidos = vec![
            Lz77Token::new(0, 0, Some(b'a')),
            Lz77Token::new(3, 1, Some(b'b')),
        ];

        let erro = lz77.decompress(&tokens_invalidos).unwrap_err();
        assert_eq!(
            erro,
            Lz77Error::InvalidOffset {
                token_position: 1,
                offset: 3,
                decoded_len: 1,
            }
        );
    }

    #[test]
    fn testa_rastreamento_visual_lz77() {
        let lz77 = Lz77::with_windows(6, 4);
        let entrada = b"bananabanabofana";
        let tokens = lz77.compress(entrada);

        println!("\n--- Rastreamento Visual LZ77 (Nd=6, Nb=4) ---");
        println!("Entrada: {:?}", std::str::from_utf8(entrada).unwrap());
        for (passo, token) in tokens.iter().enumerate() {
            let simbolo = token
                .next_symbol
                .map(|b| format!("'{}'", b as char))
                .unwrap_or_else(|| "Null".to_string());
            println!(
                "Passo {:02}: ({}, {}, {})",
                passo + 1,
                token.offset,
                token.length,
                simbolo
            );
        }

        let restaurado = lz77.decompress(&tokens).unwrap();
        println!(
            "Saída decodificada: {:?}",
            std::str::from_utf8(&restaurado).unwrap()
        );
        assert_eq!(restaurado, entrada);
    }
}
