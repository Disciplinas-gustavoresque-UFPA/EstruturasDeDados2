//! Casamento de múltiplos padrões com o algoritmo de Aho-Corasick.
//!
//! Procura vários padrões ao mesmo tempo, lendo o texto uma única vez.
//! Os padrões são guardados numa árvore de prefixos (trie). Cada nó ganha um
//! link de falha, que aponta para o maior sufixo do caminho até ele que também
//! é prefixo de algum padrão. Com isso o texto nunca precisa voltar atrás.
//!
//! Aqui o autômato é montado completo: cada nó já sabe para onde ir com cada
//! byte, então a busca faz um único acesso ao vetor por caractere do texto.
//! Cada nó também guarda um link de saída (dictionary suffix link), que aponta
//! para o próximo nó da cadeia de falha onde termina algum padrão. Assim os
//! padrões encontrados são listados sem copiar listas entre os nós.
//!
//! O texto e os padrões são tratados byte a byte. Com UTF-8 isso continua
//! correto: um padrão UTF-8 válido só casa a partir de uma fronteira de
//! caractere, então `&texto[inicio..fim]` nunca corta um caractere.
//!
//! Complexidade, com L = soma dos tamanhos dos padrões, n = tamanho do texto,
//! z = número de ocorrências e σ = 256:
//! - construção: O(L · σ) de tempo;
//! - memória: O(L · σ) para as transições (4 bytes cada, ou seja, 1 KiB por
//!   estado) mais O(L) para os links de falha e de saída;
//! - busca: O(n + z).

use std::collections::VecDeque;

/// Tamanho do alfabeto (todos os valores de um byte).
const ALFABETO: usize = 256;

/// Valor que indica "sem link de saída".
const SEM_SAIDA: u32 = u32::MAX;

/// Uma ocorrência de um padrão no texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ocorrencia {
    /// Índice do padrão, na ordem em que foi passado para [`AhoCorasick::new`].
    pub padrao: usize,
    /// Posição (em bytes) do primeiro caractere da ocorrência.
    pub inicio: usize,
    /// Posição (em bytes) logo depois do último caractere (intervalo `inicio..fim`).
    pub fim: usize,
}

/// Autômato de Aho-Corasick para buscar vários padrões de uma vez.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados_2::searching::aho_corasick::AhoCorasick;
///
/// let ac = AhoCorasick::new(&["ele", "ela", "la"]);
/// let encontrados: Vec<&str> = ac
///     .buscar("ela e ele")
///     .iter()
///     .map(|o| &"ela e ele"[o.inicio..o.fim])
///     .collect();
///
/// assert_eq!(encontrados, vec!["ela", "la", "ele"]);
/// ```
#[derive(Debug, Clone)]
pub struct AhoCorasick {
    /// transicoes[no][byte] = próximo nó. `u32` usa metade da memória de `usize`.
    transicoes: Vec<[u32; ALFABETO]>,
    /// Padrões que terminam exatamente em cada nó (sem os herdados).
    terminam_aqui: Vec<Vec<usize>>,
    /// Próximo nó da cadeia de falha que tem algum padrão terminando nele.
    link_saida: Vec<u32>,
    /// Tamanho de cada padrão, para calcular onde a ocorrência começa.
    tamanhos: Vec<usize>,
}

impl AhoCorasick {
    /// Monta o autômato a partir dos padrões. Padrões vazios são ignorados.
    ///
    /// # Panics
    ///
    /// Se a soma dos tamanhos dos padrões passar de `u32::MAX - 1` estados.
    pub fn new<P: AsRef<str>>(padroes: &[P]) -> Self {
        let mut ac = AhoCorasick {
            transicoes: vec![[0; ALFABETO]],
            terminam_aqui: vec![Vec::new()],
            link_saida: vec![SEM_SAIDA],
            tamanhos: padroes.iter().map(|p| p.as_ref().len()).collect(),
        };
        for (id, padrao) in padroes.iter().enumerate() {
            ac.inserir_na_trie(id, padrao.as_ref().as_bytes());
        }
        ac.construir_links();
        ac
    }

    /// Quantidade de padrões informados na construção.
    pub fn quantidade_padroes(&self) -> usize {
        self.tamanhos.len()
    }

    /// Quantidade de nós (estados) do autômato.
    pub fn quantidade_estados(&self) -> usize {
        self.transicoes.len()
    }

    /// Devolve todas as ocorrências dos padrões no texto, inclusive sobrepostas.
    ///
    /// A ordem é pela posição final; numa mesma posição final, do padrão mais
    /// longo para o mais curto (e padrões repetidos pela ordem de entrada).
    #[must_use]
    pub fn buscar(&self, texto: &str) -> Vec<Ocorrencia> {
        let mut ocorrencias = Vec::new();
        let mut estado = 0usize;
        for (i, &c) in texto.as_bytes().iter().enumerate() {
            estado = self.transicoes[estado][c as usize] as usize;
            // Percorre o próprio nó e depois só os nós da cadeia que têm saída.
            let mut no = if self.terminam_aqui[estado].is_empty() {
                self.link_saida[estado]
            } else {
                estado as u32
            };
            while no != SEM_SAIDA {
                for &padrao in &self.terminam_aqui[no as usize] {
                    ocorrencias.push(Ocorrencia {
                        padrao,
                        inicio: i + 1 - self.tamanhos[padrao],
                        fim: i + 1,
                    });
                }
                no = self.link_saida[no as usize];
            }
        }
        ocorrencias
    }

    /// Retorna `true` se algum padrão aparece no texto (para na primeira ocorrência).
    #[must_use]
    pub fn contem_algum(&self, texto: &str) -> bool {
        let mut estado = 0usize;
        texto.as_bytes().iter().any(|&c| {
            estado = self.transicoes[estado][c as usize] as usize;
            !self.terminam_aqui[estado].is_empty() || self.link_saida[estado] != SEM_SAIDA
        })
    }

    /// Insere um padrão na trie. Na trie, 0 em `transicoes` significa "sem filho",
    /// já que a raiz (nó 0) nunca é filha de ninguém.
    fn inserir_na_trie(&mut self, id: usize, padrao: &[u8]) {
        if padrao.is_empty() {
            return;
        }
        let mut no = 0usize;
        for &c in padrao {
            if self.transicoes[no][c as usize] == 0 {
                let novo = u32::try_from(self.transicoes.len())
                    .ok()
                    .filter(|&n| n != SEM_SAIDA)
                    .expect("número de estados maior que o suportado (u32)");
                self.transicoes.push([0; ALFABETO]);
                self.terminam_aqui.push(Vec::new());
                self.link_saida.push(SEM_SAIDA);
                self.transicoes[no][c as usize] = novo;
            }
            no = self.transicoes[no][c as usize] as usize;
        }
        self.terminam_aqui[no].push(id);
    }

    /// Percorre a trie em largura calculando os links de falha e de saída, e
    /// completa as transições que faltam, o que transforma a trie num autômato.
    fn construir_links(&mut self) {
        let mut falha = vec![0u32; self.transicoes.len()];
        let mut fila = VecDeque::new();

        // Filhos da raiz falham para a raiz; transições ausentes da raiz já valem 0,
        // ou seja, voltam para ela.
        fila.extend(
            self.transicoes[0]
                .iter()
                .copied()
                .filter(|&filho| filho != 0),
        );

        while let Some(no) = fila.pop_front() {
            let no = no as usize;
            let f = falha[no] as usize;
            // Link de saída: o próprio nó de falha, se algum padrão termina nele;
            // senão, o link de saída dele.
            self.link_saida[no] = if self.terminam_aqui[f].is_empty() {
                self.link_saida[f]
            } else {
                f as u32
            };
            if f == 0 {
                self.link_saida[no] = SEM_SAIDA; // a raiz não tem padrões
            }

            for c in 0..ALFABETO {
                let filho = self.transicoes[no][c];
                let destino_da_falha = self.transicoes[f][c];
                if filho != 0 {
                    falha[filho as usize] = destino_da_falha;
                    fila.push_back(filho);
                } else {
                    self.transicoes[no][c] = destino_da_falha;
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Referência ingênua: testa cada padrão em cada posição do texto, na mesma
    /// ordem da busca (posição final, depois do mais longo para o mais curto).
    fn referencia(padroes: &[&str], texto: &str) -> Vec<Ocorrencia> {
        let t = texto.as_bytes();
        let mut ocorrencias = Vec::new();
        for fim in 1..=t.len() {
            let mut nesta_posicao = Vec::new();
            for (padrao, p) in padroes.iter().enumerate() {
                let p = p.as_bytes();
                if !p.is_empty() && p.len() <= fim && &t[fim - p.len()..fim] == p {
                    nesta_posicao.push(Ocorrencia {
                        padrao,
                        inicio: fim - p.len(),
                        fim,
                    });
                }
            }
            nesta_posicao.sort_by_key(|o| (std::cmp::Reverse(o.fim - o.inicio), o.padrao));
            ocorrencias.extend(nesta_posicao);
        }
        ocorrencias
    }

    #[test]
    fn exemplo_classico_ushers() {
        let padroes = ["he", "she", "his", "hers"];
        let ac = AhoCorasick::new(&padroes);
        assert_eq!(
            ac.buscar("ushers"),
            vec![
                Ocorrencia {
                    padrao: 1,
                    inicio: 1,
                    fim: 4
                }, // she
                Ocorrencia {
                    padrao: 0,
                    inicio: 2,
                    fim: 4
                }, // he
                Ocorrencia {
                    padrao: 3,
                    inicio: 2,
                    fim: 6
                }, // hers
            ]
        );
    }

    #[test]
    fn ocorrencias_sobrepostas_e_padroes_repetidos() {
        let padroes = ["aba", "aba", "ba"];
        let ac = AhoCorasick::new(&padroes);
        assert_eq!(ac.buscar("ababa"), referencia(&padroes, "ababa"));
        assert_eq!(ac.buscar("ababa").len(), 6);
    }

    #[test]
    fn padroes_vazios_e_texto_vazio() {
        let ac = AhoCorasick::new(&["", "a"]);
        assert_eq!(ac.quantidade_padroes(), 2);
        assert!(ac.buscar("").is_empty());
        assert_eq!(ac.buscar("a").len(), 1);

        let sem_padroes: AhoCorasick = AhoCorasick::new::<&str>(&[]);
        assert!(sem_padroes.buscar("qualquer texto").is_empty());
    }

    #[test]
    fn contem_algum_para_na_primeira_ocorrencia() {
        let ac = AhoCorasick::new(&["virus", "spam", "am"]);
        assert!(ac.contem_algum("isso parece spam"));
        assert!(ac.contem_algum("programa")); // "am" encontrado pelo link de saída
        assert!(!ac.contem_algum("mensagem normal"));
    }

    #[test]
    fn textos_e_padroes_com_acentos_utf8() {
        let padroes = ["ção", "ão", "maçã", "é"];
        let texto = "a canção da maçã é boa, não é?";
        let ac = AhoCorasick::new(&padroes);
        let resultado = ac.buscar(texto);
        assert_eq!(resultado, referencia(&padroes, texto));
        for o in &resultado {
            // Os índices em bytes caem em fronteiras de caractere válidas.
            assert_eq!(&texto[o.inicio..o.fim], padroes[o.padrao]);
        }
        assert_eq!(resultado.len(), 6);
    }

    #[test]
    fn padroes_aninhados_nao_copiam_listas_de_saida() {
        // a, aa, ..., a^2000: antes cada nó copiava as saídas da falha (O(L²)).
        // Com o link de saída, cada padrão aparece em uma única lista.
        let padroes: Vec<String> = (1..=2_000).map(|k| "a".repeat(k)).collect();
        let ac = AhoCorasick::new(&padroes);
        let total_nas_listas: usize = ac.terminam_aqui.iter().map(Vec::len).sum();
        assert_eq!(total_nas_listas, 2_000);
        assert_eq!(ac.quantidade_estados(), 2_001);
        assert_eq!(ac.buscar("aaa").len(), 1 + 2 + 3);
    }

    #[test]
    fn muitos_padroes_usam_transicoes_de_4_bytes() {
        let padroes: Vec<String> = (0..2_000).map(|i| format!("padrao{i:05}")).collect();
        let ac = AhoCorasick::new(&padroes);
        assert_eq!(std::mem::size_of::<[u32; ALFABETO]>(), 1024);
        let texto = format!("xx{}yy{}zz", padroes[7], padroes[1999]);
        let encontrados: Vec<usize> = ac.buscar(&texto).iter().map(|o| o.padrao).collect();
        assert_eq!(encontrados, vec![7, 1999]);
    }

    #[test]
    fn melhor_caso_texto_sem_nenhum_caractere_dos_padroes() {
        let ac = AhoCorasick::new(&["abc", "bcd", "cde"]);
        let texto = "x".repeat(100_000);
        assert!(ac.buscar(&texto).is_empty());
    }

    #[test]
    fn pior_caso_muitas_ocorrencias_sobrepostas() {
        // Padrões "a", "aa", ..., "aaaaa" em um texto só de 'a':
        // quase toda posição termina 5 ocorrências.
        let padroes: Vec<String> = (1..=5).map(|k| "a".repeat(k)).collect();
        let refs: Vec<&str> = padroes.iter().map(String::as_str).collect();
        let ac = AhoCorasick::new(&padroes);
        let texto = "a".repeat(1_000);
        let resultado = ac.buscar(&texto);
        assert_eq!(resultado.len(), 5 * 1_000 - (1 + 2 + 3 + 4));
        assert_eq!(resultado, referencia(&refs, &texto));
    }

    #[test]
    fn concorda_com_a_busca_ingenua_em_casos_aleatorios() {
        let mut semente: u64 = 7;
        let mut proximo = move || {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) as usize
        };
        let mut aleatoria = |tamanho: usize| -> String {
            (0..tamanho)
                .map(|_| (b'a' + (proximo() % 3) as u8) as char)
                .collect()
        };
        for rodada in 0..300 {
            let padroes: Vec<String> = (0..1 + rodada % 6).map(|i| aleatoria(1 + i % 4)).collect();
            let texto = aleatoria(rodada % 50);
            let refs: Vec<&str> = padroes.iter().map(String::as_str).collect();
            let ac = AhoCorasick::new(&padroes);
            assert_eq!(
                ac.buscar(&texto),
                referencia(&refs, &texto),
                "padroes={padroes:?} texto={texto:?}"
            );
            assert_eq!(
                ac.contem_algum(&texto),
                !referencia(&refs, &texto).is_empty()
            );
        }
    }
}
