use std::collections::HashMap;

pub struct HeapMin{
    vec: Vec<HuffmanNode>
}

#[derive(Clone)]
pub struct HuffmanNode{
    value: u8,
    frequency: u32,
    ch: char,
    left: Option<Box<HuffmanNode>>,
    right: Option<Box<HuffmanNode>>
}

pub struct HuffmanTree{
    root: Option<HuffmanNode>
}

impl HeapMin{
    pub fn len(&self) -> usize {self.vec.len()}

    pub fn new(mut vec: Vec<HuffmanNode>) -> Self {
        let size = vec.len();
        for idx in (0..vec.len()/2).rev() {
            Self::heapify(&mut vec, idx, size);
        }
        Self { vec }
    }

    pub fn insert(&mut self, value: HuffmanNode) {
        self.vec.push(value);
        let mut idx = self.vec.len() - 1;
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.vec[idx].frequency < self.vec[parent].frequency {
                self.vec.swap(idx, parent);
                idx = parent;
            } else {
                break;
            }
        }
    }

    pub fn pop(&mut self) -> Option<HuffmanNode>{
        if self.vec.is_empty() {
            return None;
        }
        let min = self.vec.swap_remove(0);
        let size = self.vec.len();
        if size > 0 {
            Self::heapify(&mut self.vec, 0, size);
        }
        Some(min)
    }

    fn heapify(
        vec: &mut Vec<HuffmanNode>, 
        idx: usize, 
        size: usize
    ) {
        let mut smallest = idx;
        let left = idx * 2 + 1;
        let right = idx * 2 + 2;
        if left < size && vec[left].frequency < vec[smallest].frequency {smallest = left}
        if right < size && vec[right].frequency < vec[smallest].frequency {smallest = right}
        if smallest != idx {
            vec.swap(idx, smallest);
            Self::heapify(vec, smallest, size);
        }
    }

}

impl HuffmanNode {
    fn new_leaf(value: u8, frequency: u32, ch: char) -> Self{
        Self { value, frequency, ch, left: None, right: None }
    }

    fn new(
        value: u8, 
        frequency: u32, 
        ch: char,
        left: Option<Box<HuffmanNode>>, 
        right: Option<Box<HuffmanNode>>
    ) -> Self {
        Self { value, frequency, ch, left, right }
    }

    fn write_char_bits(&self, ch: char, bmap: &mut Vec<u32>, offset: usize) -> Option<usize> {
        if self.left.is_none() && self.right.is_none() {
            return (self.ch == ch).then_some(offset);
        }

        let prev_len = bmap.len();
        let word_idx = offset / 32;
        let bit_idx = offset % 32;
        let prev_word = if word_idx < prev_len { bmap[word_idx] } else { 0 };

        if word_idx >= bmap.len() {
            bmap.push(0);
        }

        if let Some(left) = &self.left {
            if left.value == 1 {
                bmap[word_idx] |= 1u32 << bit_idx;
            } else {
                bmap[word_idx] &= !(1u32 << bit_idx);
            }
            if let Some(new_offset) = left.write_char_bits(ch, bmap, offset + 1) {
                return Some(new_offset);
            }
        }

        if let Some(right) = &self.right {
            if right.value == 1 {
                bmap[word_idx] |= 1u32 << bit_idx;
            } else {
                bmap[word_idx] &= !(1u32 << bit_idx);
            }
            if let Some(new_offset) = right.write_char_bits(ch, bmap, offset + 1) {
                return Some(new_offset);
            }
        }

        if word_idx < prev_len {
            bmap[word_idx] = prev_word;
        }
        bmap.truncate(prev_len);
        None
    }

    // Essa função retorna o valor em binário correspondente e o seu offset
    fn get_bmap(&self, ch: char, mut current: (Vec<u32>, usize)) -> Option<(Vec<u32>, usize)>{
        let new_offset = self.write_char_bits(ch, &mut current.0, current.1)?;
        Some((current.0, new_offset))
    }

    fn get_char(&self, offset: usize, bmap: &Vec<u32>) -> Option<(char, usize)> {
        if self.left.is_none() && self.right.is_none() {return Some((self.ch, offset))}
        if offset/32 >= bmap.len() {return None}
        let curr = ((bmap[offset / 32] >> (offset % 32)) & 1) as u8;
        if 
            let Some(left) = &self.left &&
            curr == left.value
        {
            return left.get_char(offset + 1, bmap);
        }
        
        if 
            let Some(right) = &self.right &&
            curr == right.value
        {
            return right.get_char(offset + 1, bmap);
        }
        None
    }

}

impl HuffmanTree {
    pub fn new(txt: &String) -> Self{
        let mut ch_table: HashMap<char, u32> = HashMap::new();

        for ch in txt.chars() {
            if let Some(counter) = ch_table.get_mut(&ch) {
                *counter += 1;
            }
            else {
                ch_table.insert(ch, 1);
            }
        }
        
        let mut heap = vec![];
        for (ch, frequency) in ch_table {
            heap.push(HuffmanNode::new_leaf(0, frequency, ch));
        }

        let mut heap = HeapMin::new(heap);

        if heap.len() == 1 {
            let Some(mut only) = heap.pop() else {
                unreachable!()
            };
            only.value = 0;
            let root = HuffmanNode::new(
                0,
                only.frequency,
                '\0',
                Some(Box::new(only)),
                None,
            );
            return Self { root: Some(root) };
        }

        while heap.len() > 1 {
            let Some(mut left) = heap.pop() else {
                unreachable!()
            };
            left.value = 0;
            let Some(mut right) = heap.pop() else {
                unreachable!()
            };
            right.value = 1;

            let new_frequency = left.frequency + right.frequency;
            let node = HuffmanNode::new(
                0, 
                new_frequency, 
                '\0', 
                Some(Box::new(left)), 
                Some(Box::new(right))
            );

            heap.insert(node);
        }

        Self { root: heap.pop() }
    }

    pub fn encode(&self, txt: &String) -> Option<(Vec<u32>, usize)> {
        let mut res = vec![0];
        let mut offset = 0;
        for ch in txt.chars() {
            let root = self.root.as_ref()?;
            offset = root.write_char_bits(ch, &mut res, offset)?;
        }
        Some((res, offset))
    }

    pub fn decode(&self, txt: (&Vec<u32>, &usize)) -> Option<String>{
        if *txt.1 == 0 {
            return Some(String::new());
        }
        let root = self.root.as_ref()?;
        let mut res = String::new();
        let mut offset = 0;

        while offset < *txt.1 {
            let (ch, new_offset) = root.get_char(offset, txt.0)?;
            if new_offset > *txt.1 {
                return None;
            }
            res.push(ch);
            offset = new_offset;
        }

        Some(res)
    }

}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn heap_vazio() {
        let mut heap = HeapMin::new(vec![]);
        assert_eq!(heap.len(), 0);
        assert!(heap.pop().is_none());
    }

    #[test]
    fn heap_um_elemento() {
        let mut heap = HeapMin::new(vec![HuffmanNode::new_leaf(0, 10, 'a')]);
        assert_eq!(heap.len(), 1);

        let no = heap.pop().expect("esperava extrair o único elemento do heap");
        assert_eq!(no.frequency, 10);
        assert_eq!(no.ch, 'a');
        assert_eq!(heap.len(), 0);
        assert!(heap.pop().is_none());
    }

    #[test]
    fn heap_dois_elementos_em_ambas_as_ordens() {
        for entrada in [vec![(1, 'a'), (5, 'b')], vec![(5, 'b'), (1, 'a')]] {
            let nos = entrada
                .into_iter()
                .map(|(freq, ch)| HuffmanNode::new_leaf(0, freq, ch))
                .collect();
            let mut heap = HeapMin::new(nos);

            let primeiro = heap.pop().unwrap();
            let segundo = heap.pop().unwrap();
            assert_eq!(primeiro.frequency, 1);
            assert_eq!(segundo.frequency, 5);
            assert!(heap.pop().is_none());
        }
    }

    #[test]
    fn heap_extrai_em_ordem_crescente_de_frequencia() {
        let frequencias = [45, 5, 13, 12, 16, 9];
        let nos = frequencias
            .iter()
            .enumerate()
            .map(|(i, &f)| HuffmanNode::new_leaf(0, f, (b'a' + i as u8) as char))
            .collect();

        let mut heap = HeapMin::new(nos);
        let mut extraidos = Vec::new();
        while let Some(no) = heap.pop() {
            extraidos.push(no.frequency);
        }

        assert_eq!(extraidos, vec![5, 9, 12, 13, 16, 45]);
    }

    #[test]
    fn heap_insert_e_pop_intercalados() {
        // Simula as fusões do algoritmo de Huffman: extrai os 2 menores e reinsere a soma
        let frequencias = [45, 13, 12, 16, 9, 5];
        let nos = frequencias
            .iter()
            .enumerate()
            .map(|(i, &f)| HuffmanNode::new_leaf(0, f, (b'a' + i as u8) as char))
            .collect();

        let mut heap = HeapMin::new(nos);
        let pares_esperados = [(5, 9), (12, 13), (14, 16), (25, 30), (45, 55)];

        for (esp_esq, esp_dir) in pares_esperados {
            let esq = heap.pop().unwrap();
            let dir = heap.pop().unwrap();
            assert_eq!(
                (esq.frequency, dir.frequency),
                (esp_esq, esp_dir),
                "os dois menores extraídos não correspondem à ordem esperada"
            );
            let soma = HuffmanNode::new(
                0,
                esq.frequency + dir.frequency,
                '\0',
                Some(Box::new(esq)),
                Some(Box::new(dir)),
            );
            heap.insert(soma);
        }

        let raiz = heap.pop().unwrap();
        assert_eq!(raiz.frequency, 100);
        assert!(heap.pop().is_none());
    }

    #[test]
    fn heap_insert_preserva_invariante() {
        let mut heap = HeapMin::new(vec![]);
        for (i, freq) in [2, 10, 3, 11, 12, 4, 1].into_iter().enumerate() {
            heap.insert(HuffmanNode::new_leaf(0, freq, (b'a' + i as u8) as char));
        }

        let mut extraidos = Vec::new();
        while let Some(no) = heap.pop() {
            extraidos.push(no.frequency);
        }
        assert_eq!(extraidos, vec![1, 2, 3, 4, 10, 11, 12]);
    }

    // ── HuffmanNode (codificação e leitura de bits) ─────────────────────────

    #[test]
    fn no_huffman_get_bmap_e_get_char_avancam_offset() {
        let esq = HuffmanNode::new_leaf(0, 1, 'b');
        let dir = HuffmanNode::new_leaf(1, 3, 'a');
        let raiz = HuffmanNode::new(0, 4, '\0', Some(Box::new(esq)), Some(Box::new(dir)));

        // Codifica 'b' (ramo 0) seguido de 'a' (ramo 1)
        let (bmap, off1) = raiz
            .get_bmap('b', (vec![0], 0))
            .expect("deveria encontrar 'b' na subárvore esquerda");
        assert_eq!(off1, 1);

        let (bmap, off2) = raiz
            .get_bmap('a', (bmap, off1))
            .expect("deveria encontrar 'a' na subárvore direita");
        assert_eq!(off2, 2);

        // Decodifica na mesma ordem verificando o avanço do offset
        let (ch1, prox_off1) = raiz
            .get_char(0, &bmap)
            .expect("deveria decodificar o primeiro caractere");
        assert_eq!(ch1, 'b');
        assert_eq!(prox_off1, 1, "get_char deve avançar o offset após ler o bit");

        let (ch2, prox_off2) = raiz
            .get_char(prox_off1, &bmap)
            .expect("deveria decodificar o segundo caractere");
        assert_eq!(ch2, 'a');
        assert_eq!(prox_off2, 2, "get_char deve avançar o offset para o segundo símbolo");
    }

    // ── Casos de borda da árvore ────────────────────────────────────────────

    #[test]
    fn arvore_texto_vazio() {
        let vazio = String::new();
        let tree = HuffmanTree::new(&vazio);

        let (bits, offset) = tree
            .encode(&vazio)
            .expect("encode de string vazia deve retornar Some");
        assert_eq!(offset, 0);
        assert_eq!(tree.decode((&bits, &offset)), Some(String::new()));
    }

    #[test]
    fn arvore_um_unico_caractere_repetido() {
        for entrada in ["a", "aaaaaa"] {
            let txt = String::from(entrada);
            let tree = HuffmanTree::new(&txt);
            let (bits, offset) = tree
                .encode(&txt)
                .expect("encode com alfabeto de 1 caractere deve retornar Some");
            let decodificado = tree
                .decode((&bits, &offset))
                .expect("decode com alfabeto de 1 caractere deve retornar Some");
            assert_eq!(decodificado, txt);
        }
    }

    // ── Compressão e descompressão (round-trip) ─────────────────────────────

    #[test]
    fn roundtrip_dois_caracteres_distintos() {
        let txt = String::from("aaabbbba");
        let tree = HuffmanTree::new(&txt);

        let (bits, offset) = tree.encode(&txt).expect("encode falhou");
        // Com 2 símbolos distintos, cada caractere usa exatamente 1 bit
        assert_eq!(offset, txt.chars().count());
        assert_eq!(tree.decode((&bits, &offset)), Some(txt));
    }

    #[test]
    fn roundtrip_palavras_classicas() {
        for palavra in ["banana", "abracadabra", "mississippi", "araraquara"] {
            let txt = String::from(palavra);
            let tree = HuffmanTree::new(&txt);

            let (bits, offset) = tree
                .encode(&txt)
                .unwrap_or_else(|| panic!("encode falhou para '{palavra}'"));
            let decodificado = tree
                .decode((&bits, &offset))
                .unwrap_or_else(|| panic!("decode falhou para '{palavra}'"));

            assert_eq!(decodificado, txt, "round-trip incorreto para '{palavra}'");
        }
    }

    #[test]
    fn comprimento_otimo_de_bits_frequencias_potencias_de_dois() {
        // Frequências sem empates: 'a': 8, 'b': 4, 'c': 2, 'd': 1 (15 caracteres)
        // Profundidades ótimas de Huffman: a=1, b=2, c=3, d=3 -> 8*1 + 4*2 + 2*3 + 1*3 = 25 bits
        let txt = String::from("aaaaaaaabbbbccd");
        let tree = HuffmanTree::new(&txt);

        let (bits, offset) = tree.encode(&txt).expect("encode falhou");
        assert_eq!(offset, 25, "tamanho em bits deve ser o ótimo de Huffman");

        let (_, bits_a) = tree.encode(&String::from("a")).unwrap();
        let (_, bits_b) = tree.encode(&String::from("b")).unwrap();
        let (_, bits_c) = tree.encode(&String::from("c")).unwrap();
        let (_, bits_d) = tree.encode(&String::from("d")).unwrap();
        assert_eq!((bits_a, bits_b, bits_c, bits_d), (1, 2, 3, 3));

        assert_eq!(tree.decode((&bits, &offset)), Some(txt));
    }

    #[test]
    fn roundtrip_ultrapassando_multiplas_palavras_de_32_bits() {
        // Texto longo com maiúsculas, pontuação e Unicode para cruzar várias fronteiras de u32 (> 128 bits)
        let txt = String::from(
            "Estruturas de Dados 2 — Compressão de Huffman em Rust! \
             Árvore binária ótima de prefixos testando múltiplos blocos de 32 bits.",
        );
        let tree = HuffmanTree::new(&txt);

        let (bits, offset) = tree.encode(&txt).expect("encode de texto longo falhou");
        assert!(
            offset > 128,
            "esperava mais de 128 bits codificados para cruzar múltiplos u32, obteve {offset}"
        );
        assert!(
            bits.len() >= offset.div_ceil(32),
            "vetor de u32 menor que o necessário para armazenar {offset} bits"
        );

        let decodificado = tree
            .decode((&bits, &offset))
            .expect("decode de texto longo falhou");
        assert_eq!(decodificado, txt);
    }

    #[test]
    fn reutilizacao_da_arvore_para_substrings_do_mesmo_alfabeto() {
        let base = String::from("abcdef");
        let tree = HuffmanTree::new(&base);

        for amostra in ["fedcba", "cab", "f", "aaaa", "deed"] {
            let txt = String::from(amostra);
            let (bits, offset) = tree.encode(&txt).expect("encode da amostra falhou");
            assert_eq!(tree.decode((&bits, &offset)), Some(txt));
        }
    }


    #[test]
    fn encode_caractere_inexistente_na_arvore_retorna_none() {
        let base = String::from("abc");
        let tree = HuffmanTree::new(&base);

        let invalido = String::from("abd");
        assert!(
            tree.encode(&invalido).is_none(),
            "encode deve retornar None para caracteres ausentes na árvore"
        );
    }

    #[test]
    fn encode_texto_nao_vazio_em_arvore_vazia_retorna_none() {
        let vazio = String::new();
        let tree = HuffmanTree::new(&vazio);

        assert!(
            tree.encode(&String::from("a")).is_none(),
            "árvore vazia não deve codificar caracteres inexistentes"
        );
    }

    #[test]
    fn decode_offset_alem_do_buffer_retorna_none() {
        let base = String::from("ab");
        let tree = HuffmanTree::new(&base);
        let buffer_vazio: Vec<u32> = vec![];

        assert!(tree.decode((&buffer_vazio, &4)).is_none());
    }
}

