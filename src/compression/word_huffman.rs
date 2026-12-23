// Compressão de Huffman Baseada em Palavras (Word-based Huffman)
// Aluno: Andrielson Lopes Estumano

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Token {
    Word(String),
    Separator(String),
}

#[derive(Debug, Clone)]
enum HuffmanNode {
    Leaf {
        token: Token,
        freq: usize,
    },
    Internal {
        freq: usize,
        left: Box<HuffmanNode>,
        right: Box<HuffmanNode>,
    },
}

impl HuffmanNode {
    fn freq(&self) -> usize {
        match self {
            Self::Leaf { freq, .. } | Self::Internal { freq, .. } => *freq,
        }
    }
}

// Fila de prioridade mínima (Min-Heap) manual para construir a árvore de Huffman
struct MinHeap {
    data: Vec<HuffmanNode>,
}

impl MinHeap {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn push(&mut self, node: HuffmanNode) {
        self.data.push(node);
        self.sift_up(self.data.len() - 1);
    }

    fn pop(&mut self) -> Option<HuffmanNode> {
        if self.data.is_empty() {
            return None;
        }
        let min = self.data.swap_remove(0);
        if !self.data.is_empty() {
            self.sift_down(0);
        }
        Some(min)
    }

    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.data[idx].freq() < self.data[parent].freq() {
                self.data.swap(idx, parent);
                idx = parent;
            } else {
                break;
            }
        }
    }

    fn sift_down(&mut self, mut idx: usize) {
        let len = self.data.len();
        loop {
            let left = 2 * idx + 1;
            let right = 2 * idx + 2;
            let mut smallest = idx;

            if left < len && self.data[left].freq() < self.data[smallest].freq() {
                smallest = left;
            }
            if right < len && self.data[right].freq() < self.data[smallest].freq() {
                smallest = right;
            }

            if smallest != idx {
                self.data.swap(idx, smallest);
                idx = smallest;
            } else {
                break;
            }
        }
    }
}

/// Resultado da compressão contendo a árvore de prefixo e os bits empacotados.
#[derive(Debug, Clone)]
pub struct CompressedText {
    root: Option<Box<HuffmanNode>>,
    bytes: Vec<u8>,
    bit_len: usize,
    vocabulary_size: usize,
}

impl CompressedText {
    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }

    pub fn vocabulary_len(&self) -> usize {
        self.vocabulary_size
    }

    /// Comprime um texto tratando palavras e separadores como símbolos (modelo spaceless).
    pub fn compress(text: &str) -> Self {
        let tokens = tokenize_spaceless(text);
        if tokens.is_empty() {
            return Self {
                root: None,
                bytes: Vec::new(),
                bit_len: 0,
                vocabulary_size: 0,
            };
        }

        // Conta frequências mantendo o vetor ordenado para busca binária
        let mut freqs: Vec<(Token, usize)> = Vec::new();
        for token in &tokens {
            match binary_search_token(&freqs, token) {
                Ok(idx) => freqs[idx].1 += 1,
                Err(pos) => freqs.insert(pos, (token.clone(), 1)),
            }
        }

        let vocabulary_size = freqs.len();

        let mut heap = MinHeap::new();
        for (token, freq) in freqs {
            heap.push(HuffmanNode::Leaf { token, freq });
        }

        while heap.len() > 1 {
            let left = Box::new(heap.pop().unwrap());
            let right = Box::new(heap.pop().unwrap());
            let freq = left.freq() + right.freq();
            heap.push(HuffmanNode::Internal { freq, left, right });
        }

        let root = Box::new(heap.pop().unwrap());

        // Gera a tabela de códigos (ordenada por token)
        let mut codes: Vec<(Token, Vec<bool>)> = Vec::with_capacity(vocabulary_size);
        let mut path = Vec::new();
        build_code_table(&root, &mut path, &mut codes);
        codes.sort_by(|a, b| a.0.cmp(&b.0));

        // Empacota os bits dos tokens em bytes
        let mut bytes = Vec::new();
        let mut current_byte = 0u8;
        let mut bit_count = 0usize;
        let mut total_bits = 0usize;

        for token in &tokens {
            let idx = binary_search_code(&codes, token).unwrap();
            for &bit in &codes[idx].1 {
                current_byte <<= 1;
                if bit {
                    current_byte |= 1;
                }
                bit_count += 1;
                total_bits += 1;
                if bit_count == 8 {
                    bytes.push(current_byte);
                    current_byte = 0;
                    bit_count = 0;
                }
            }
        }

        if bit_count > 0 {
            current_byte <<= 8 - bit_count;
            bytes.push(current_byte);
        }

        Self {
            root: Some(root),
            bytes,
            bit_len: total_bits,
            vocabulary_size,
        }
    }

    /// Descomprime os bits de volta para o texto original.
    pub fn decompress(&self) -> String {
        let Some(root) = &self.root else {
            return String::new();
        };

        let mut decoded_tokens: Vec<&Token> = Vec::new();

        if let HuffmanNode::Leaf { token, .. } = root.as_ref() {
            for _ in 0..self.bit_len {
                decoded_tokens.push(token);
            }
        } else {
            let mut current = root.as_ref();
            for bit_idx in 0..self.bit_len {
                let byte = self.bytes[bit_idx / 8];
                let bit = (byte >> (7 - (bit_idx % 8))) & 1 == 1;

                if let HuffmanNode::Internal { left, right, .. } = current {
                    current = if bit { right.as_ref() } else { left.as_ref() };
                }

                if let HuffmanNode::Leaf { token, .. } = current {
                    decoded_tokens.push(token);
                    current = root.as_ref();
                }
            }
        }

        // Reconstrói o texto inserindo espaço simples entre duas palavras consecutivas
        let mut output = String::new();
        for (i, token) in decoded_tokens.iter().enumerate() {
            match token {
                Token::Word(w) => {
                    output.push_str(w);
                    if let Some(Token::Word(_)) = decoded_tokens.get(i + 1) {
                        output.push(' ');
                    }
                }
                Token::Separator(s) => output.push_str(s),
            }
        }

        output
    }
}

// Divide o texto em palavras e separadores, omitindo espaços simples entre palavras
fn tokenize_spaceless(text: &str) -> Vec<Token> {
    let mut raw: Vec<Token> = Vec::new();
    let mut current = String::new();
    let mut in_word = false;

    for ch in text.chars() {
        let is_word_char = ch.is_alphanumeric();
        if current.is_empty() {
            in_word = is_word_char;
            current.push(ch);
        } else if is_word_char == in_word {
            current.push(ch);
        } else {
            let token = if in_word {
                Token::Word(std::mem::take(&mut current))
            } else {
                Token::Separator(std::mem::take(&mut current))
            };
            raw.push(token);
            in_word = is_word_char;
            current.push(ch);
        }
    }

    if !current.is_empty() {
        let token = if in_word {
            Token::Word(current)
        } else {
            Token::Separator(current)
        };
        raw.push(token);
    }

    let mut result = Vec::with_capacity(raw.len());
    for i in 0..raw.len() {
        let is_implicit_space = matches!(&raw[i], Token::Separator(s) if s == " ")
            && i > 0
            && i + 1 < raw.len()
            && matches!(raw[i - 1], Token::Word(_))
            && matches!(raw[i + 1], Token::Word(_));

        if !is_implicit_space {
            result.push(raw[i].clone());
        }
    }

    result
}

fn build_code_table(node: &HuffmanNode, path: &mut Vec<bool>, table: &mut Vec<(Token, Vec<bool>)>) {
    match node {
        HuffmanNode::Leaf { token, .. } => {
            if path.is_empty() {
                table.push((token.clone(), vec![false]));
            } else {
                table.push((token.clone(), path.clone()));
            }
        }
        HuffmanNode::Internal { left, right, .. } => {
            path.push(false);
            build_code_table(left, path, table);
            path.pop();

            path.push(true);
            build_code_table(right, path, table);
            path.pop();
        }
    }
}

fn binary_search_token(slice: &[(Token, usize)], target: &Token) -> Result<usize, usize> {
    let mut low = 0;
    let mut high = slice.len();
    while low < high {
        let mid = low + (high - low) / 2;
        if &slice[mid].0 == target {
            return Ok(mid);
        } else if &slice[mid].0 < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    Err(low)
}

fn binary_search_code(slice: &[(Token, Vec<bool>)], target: &Token) -> Result<usize, usize> {
    let mut low = 0;
    let mut high = slice.len();
    while low < high {
        let mid = low + (high - low) / 2;
        if &slice[mid].0 == target {
            return Ok(mid);
        } else if &slice[mid].0 < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    Err(low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slide_example_roundtrip() {
        let text = "para cada rosa rosa, uma rosa é uma rosa";
        let compressed = CompressedText::compress(text);

        // Vocabulário esperado: "para", "cada", "rosa", ", ", "uma", "é"
        assert_eq!(compressed.vocabulary_len(), 6);
        assert_eq!(compressed.decompress(), text);
        assert!(compressed.byte_len() < text.len());
    }

    #[test]
    fn test_single_word_and_repetition() {
        let text = "rust rust rust rust";
        let compressed = CompressedText::compress(text);

        assert_eq!(compressed.vocabulary_len(), 1);
        assert_eq!(compressed.bit_len(), 4);
        assert_eq!(compressed.decompress(), text);
    }

    #[test]
    fn test_empty_text() {
        let compressed = CompressedText::compress("");
        assert_eq!(compressed.vocabulary_len(), 0);
        assert_eq!(compressed.bit_len(), 0);
        assert_eq!(compressed.decompress(), "");
    }

    #[test]
    fn test_punctuation_and_extra_spaces() {
        let text = "  Olá,  mundo! Estruturas de Dados II: Rust. ";
        let compressed = CompressedText::compress(text);
        assert_eq!(compressed.decompress(), text);
    }
}
