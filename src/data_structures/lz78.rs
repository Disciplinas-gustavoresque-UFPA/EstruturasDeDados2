// Algoritmo de Compressão Lempel-Ziv 78 (LZ78)
// Autor: Juan Carlo Teles Martins
// Disciplina: Estrutura de Dados 2 - UFPA

/// Token de saída no formato `(índice, símbolo)`.
/// `symbol` é `None` quando a entrada termina em um prefixo já existente no dicionário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lz78Token {
    pub index: usize,
    pub symbol: Option<u8>,
}

impl Lz78Token {
    pub const fn new(index: usize, symbol: Option<u8>) -> Self {
        Self { index, symbol }
    }
}

/// Política de limite para evitar crescimento ilimitado do dicionário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DictionaryPolicy {
    #[default]
    Unlimited,
    Freeze(usize),
    Reset(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lz78Error {
    InvalidDictionaryIndex {
        token_position: usize,
        index: usize,
        dictionary_len: usize,
    },
}

/// Nó da Trie indexada usada pelo codificador para buscar prefixos em O(log k) sem `HashMap`.
#[derive(Debug, Clone)]
struct TrieNode {
    children: Vec<(u8, usize)>,
}

impl TrieNode {
    fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    fn find_child(&self, byte: u8) -> Option<usize> {
        self.children
            .binary_search_by_key(&byte, |&(b, _)| b)
            .ok()
            .map(|pos| self.children[pos].1)
    }

    fn insert_child(&mut self, byte: u8, node_index: usize) {
        if let Err(pos) = self.children.binary_search_by_key(&byte, |&(b, _)| b) {
            self.children.insert(pos, (byte, node_index));
        }
    }
}

#[derive(Debug, Clone)]
pub struct Lz78 {
    policy: DictionaryPolicy,
}

impl Default for Lz78 {
    fn default() -> Self {
        Self::new()
    }
}

impl Lz78 {
    pub fn new() -> Self {
        Self {
            policy: DictionaryPolicy::Unlimited,
        }
    }

    pub fn with_policy(policy: DictionaryPolicy) -> Self {
        Self { policy }
    }

    /// Comprime uma fatia de bytes gerando pares `(índice_do_prefixo, próximo_byte)`.
    pub fn compress(&self, input: &[u8]) -> Vec<Lz78Token> {
        if input.is_empty() {
            return Vec::new();
        }

        // Índice 0 representa a raiz (cadeia vazia).
        let mut trie = vec![TrieNode::new()];
        let mut tokens = Vec::new();
        let mut current_node = 0;

        for &byte in input {
            if let Some(next_node) = trie[current_node].find_child(byte) {
                // Avança na Trie enquanto o prefixo existir no dicionário.
                current_node = next_node;
            } else {
                // Emite o par (índice atual, novo byte), registra a nova cadeia e volta à raiz.
                tokens.push(Lz78Token::new(current_node, Some(byte)));
                self.register_encoder_entry(&mut trie, current_node, byte);
                current_node = 0;
            }
        }

        // Trata o caso em que o texto acaba exatamente no meio de um prefixo conhecido.
        if current_node != 0 {
            tokens.push(Lz78Token::new(current_node, None));
        }

        tokens
    }

    /// Reconstrói os bytes originais recriando o dicionário dinamicamente a partir dos tokens.
    pub fn decompress(&self, tokens: &[Lz78Token]) -> Result<Vec<u8>, Lz78Error> {
        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let mut dictionary: Vec<Vec<u8>> = vec![Vec::new()];
        let mut output = Vec::new();

        for (pos, &token) in tokens.iter().enumerate() {
            if token.index >= dictionary.len() {
                return Err(Lz78Error::InvalidDictionaryIndex {
                    token_position: pos,
                    index: token.index,
                    dictionary_len: dictionary.len(),
                });
            }

            // Concatena o prefixo referenciado pelo índice com o novo byte (se houver).
            let mut phrase = dictionary[token.index].clone();
            if let Some(byte) = token.symbol {
                phrase.push(byte);
                output.extend_from_slice(&phrase);
                self.register_decoder_entry(&mut dictionary, phrase);
            } else {
                output.extend_from_slice(&phrase);
            }
        }

        Ok(output)
    }

    /// Aplica a política de capacidade (ilimitado, congelamento ou reset) no codificador.
    fn register_encoder_entry(&self, trie: &mut Vec<TrieNode>, parent: usize, byte: u8) {
        let active_entries = trie.len() - 1;

        match self.policy {
            DictionaryPolicy::Unlimited => {
                let new_index = trie.len();
                trie.push(TrieNode::new());
                trie[parent].insert_child(byte, new_index);
            }
            DictionaryPolicy::Freeze(max_entries) => {
                if active_entries < max_entries {
                    let new_index = trie.len();
                    trie.push(TrieNode::new());
                    trie[parent].insert_child(byte, new_index);
                }
            }
            DictionaryPolicy::Reset(max_entries) => {
                if max_entries == 0 {
                    return;
                }
                if active_entries + 1 >= max_entries {
                    trie.clear();
                    trie.push(TrieNode::new());
                } else {
                    let new_index = trie.len();
                    trie.push(TrieNode::new());
                    trie[parent].insert_child(byte, new_index);
                }
            }
        }
    }

    /// Mantém a sincronização da política de capacidade no decodificador.
    fn register_decoder_entry(&self, dictionary: &mut Vec<Vec<u8>>, phrase: Vec<u8>) {
        let active_entries = dictionary.len() - 1;

        match self.policy {
            DictionaryPolicy::Unlimited => {
                dictionary.push(phrase);
            }
            DictionaryPolicy::Freeze(max_entries) => {
                if active_entries < max_entries {
                    dictionary.push(phrase);
                }
            }
            DictionaryPolicy::Reset(max_entries) => {
                if max_entries == 0 {
                    return;
                }
                if active_entries + 1 >= max_entries {
                    dictionary.clear();
                    dictionary.push(Vec::new());
                } else {
                    dictionary.push(phrase);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_codificacao_e_decodificacao_bananabanabofana() {
        let lz78 = Lz78::default();
        let entrada = b"bananabanabofana";
        let tokens = lz78.compress(entrada);

        let esperado = vec![
            Lz78Token::new(0, Some(b'b')),
            Lz78Token::new(0, Some(b'a')),
            Lz78Token::new(0, Some(b'n')),
            Lz78Token::new(2, Some(b'n')),
            Lz78Token::new(2, Some(b'b')),
            Lz78Token::new(4, Some(b'a')),
            Lz78Token::new(1, Some(b'o')),
            Lz78Token::new(0, Some(b'f')),
            Lz78Token::new(6, None),
        ];

        assert_eq!(tokens, esperado);
        let decodificado = lz78.decompress(&tokens).unwrap();
        assert_eq!(decodificado, entrada);
    }

    #[test]
    fn testa_decodificacao_sequencia_tokens() {
        let lz78 = Lz78::new();
        let tokens = vec![
            Lz78Token::new(0, Some(b'p')),
            Lz78Token::new(0, Some(b'a')),
            Lz78Token::new(1, Some(b'a')),
            Lz78Token::new(0, Some(b'i')),
            Lz78Token::new(2, Some(b'p')),
            Lz78Token::new(2, Some(b'i')),
            Lz78Token::new(2, Some(b'b')),
            Lz78Token::new(0, Some(b'o')),
            Lz78Token::new(0, Some(b'f')),
            Lz78Token::new(6, Some(b'a')),
        ];

        let decodificado = lz78.decompress(&tokens).unwrap();
        assert_eq!(decodificado, b"papaiapaiabofaia");
    }

    #[test]
    fn testa_entrada_vazia_e_utf8() {
        let lz78 = Lz78::new();

        assert!(lz78.compress(b"").is_empty());
        assert_eq!(lz78.decompress(&[]).unwrap(), b"");

        let texto = "compressão de dados: abababbbbbbbaba".as_bytes();
        let comprimido = lz78.compress(texto);
        let restaurado = lz78.decompress(&comprimido).unwrap();
        assert_eq!(restaurado, texto);
    }

    #[test]
    fn testa_dados_binarios_arbitrarios() {
        let lz78 = Lz78::new();
        let dados: Vec<u8> = (0..=255).cycle().take(1024).collect();

        let comprimido = lz78.compress(&dados);
        let restaurado = lz78.decompress(&comprimido).unwrap();
        assert_eq!(restaurado, dados);
    }

    #[test]
    fn testa_politicas_freeze_e_reset() {
        let texto = b"abababbbbbbbabaabababbbbbbbaba";

        let freeze = Lz78::with_policy(DictionaryPolicy::Freeze(4));
        let tokens_freeze = freeze.compress(texto);
        assert!(tokens_freeze.iter().all(|t| t.index <= 4));
        assert_eq!(freeze.decompress(&tokens_freeze).unwrap(), texto);

        let reset = Lz78::with_policy(DictionaryPolicy::Reset(4));
        let tokens_reset = reset.compress(texto);
        assert!(tokens_reset.iter().all(|t| t.index <= 3));
        assert_eq!(reset.decompress(&tokens_reset).unwrap(), texto);
    }

    #[test]
    fn testa_erro_indice_invalido_na_descompressao() {
        let lz78 = Lz78::new();
        let tokens_invalidos = vec![Lz78Token::new(0, Some(b'a')), Lz78Token::new(5, Some(b'b'))];

        let erro = lz78.decompress(&tokens_invalidos).unwrap_err();
        assert_eq!(
            erro,
            Lz78Error::InvalidDictionaryIndex {
                token_position: 1,
                index: 5,
                dictionary_len: 2,
            }
        );
    }

    #[test]
    fn testa_rastreamento_visual_lz78() {
        let lz78 = Lz78::new();
        let entrada = b"bananabanabofana";
        let tokens = lz78.compress(entrada);

        println!("\n--- Rastreamento Visual LZ78 ---");
        println!("Entrada: {:?}", std::str::from_utf8(entrada).unwrap());
        for (passo, token) in tokens.iter().enumerate() {
            let simbolo = token
                .symbol
                .map(|b| format!("'{}'", b as char))
                .unwrap_or_else(|| "Null".to_string());
            println!("Passo {:02}: ({}, {})", passo + 1, token.index, simbolo);
        }

        let restaurado = lz78.decompress(&tokens).unwrap();
        println!(
            "Saída decodificada: {:?}",
            std::str::from_utf8(&restaurado).unwrap()
        );
        assert_eq!(restaurado, entrada);
    }
}
