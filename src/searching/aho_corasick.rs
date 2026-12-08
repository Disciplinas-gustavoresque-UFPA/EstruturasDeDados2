use std::collections::VecDeque;

/// Tamanho do alfabeto (todos os valores de um byte).
const ALFABETO: usize = 256;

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
pub struct AhoCorasick {
    /// transicoes[no][byte] = próximo nó.
    transicoes: Vec<[usize; ALFABETO]>,
    /// Padrões que terminam em cada nó (já incluindo os alcançados pelos links de falha).
    saidas: Vec<Vec<usize>>,
    /// Tamanho de cada padrão, para calcular onde a ocorrência começa.
    tamanhos: Vec<usize>,
}

impl AhoCorasick {
    /// Monta o autômato a partir dos padrões. Padrões vazios são ignorados.
    pub fn new<P: AsRef<str>>(padroes: &[P]) -> Self {
        let mut ac = AhoCorasick {
            transicoes: vec![[0; ALFABETO]],
            saidas: vec![Vec::new()],
            tamanhos: padroes.iter().map(|p| p.as_ref().len()).collect(),
        };
        for (id, padrao) in padroes.iter().enumerate() {
            ac.inserir_na_trie(id, padrao.as_ref().as_bytes());
        }
        ac.construir_links_de_falha();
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

    /// Devolve todas as ocorrências dos padrões no texto, inclusive sobrepostas,
    /// ordenadas pela posição final e, depois, pelo índice do padrão.
    pub fn buscar(&self, texto: &str) -> Vec<Ocorrencia> {
        let mut ocorrencias = Vec::new();
        let mut estado = 0;
        for (i, &c) in texto.as_bytes().iter().enumerate() {
            estado = self.transicoes[estado][c as usize];
            for &padrao in &self.saidas[estado] {
                ocorrencias.push(Ocorrencia {
                    padrao,
                    inicio: i + 1 - self.tamanhos[padrao],
                    fim: i + 1,
                });
            }
        }
        ocorrencias
    }

    /// Retorna `true` se algum padrão aparece no texto (para na primeira ocorrência).
    pub fn contem_algum(&self, texto: &str) -> bool {
        let mut estado = 0;
        texto.as_bytes().iter().any(|&c| {
            estado = self.transicoes[estado][c as usize];
            !self.saidas[estado].is_empty()
        })
    }

    /// Insere um padrão na trie. Na trie, 0 em `transicoes` significa "sem filho",
    /// já que a raiz (nó 0) nunca é filha de ninguém.
    fn inserir_na_trie(&mut self, id: usize, padrao: &[u8]) {
        if padrao.is_empty() {
            return;
        }
        let mut no = 0;
        for &c in padrao {
            if self.transicoes[no][c as usize] == 0 {
                self.transicoes.push([0; ALFABETO]);
                self.saidas.push(Vec::new());
                self.transicoes[no][c as usize] = self.transicoes.len() - 1;
            }
            no = self.transicoes[no][c as usize];
        }
        self.saidas[no].push(id);
    }

    /// Percorre a trie em largura calculando os links de falha e completando as
    /// transições que faltam, o que transforma a trie num autômato.
    fn construir_links_de_falha(&mut self) {
        let mut falha = vec![0; self.transicoes.len()];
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
            // Herda as saídas do link de falha (padrões que são sufixos deste caminho).
            let herdadas = self.saidas[falha[no]].clone();
            self.saidas[no].extend(herdadas);
            self.saidas[no].sort_unstable();

            for c in 0..ALFABETO {
                let filho = self.transicoes[no][c];
                let destino_da_falha = self.transicoes[falha[no]][c];
                if filho != 0 {
                    falha[filho] = destino_da_falha;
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

    /// Referência ingênua: testa cada padrão em cada posição do texto.
    fn referencia(padroes: &[&str], texto: &str) -> Vec<Ocorrencia> {
        let t = texto.as_bytes();
        let mut ocorrencias = Vec::new();
        for fim in 1..=t.len() {
            for (padrao, p) in padroes.iter().enumerate() {
                let p = p.as_bytes();
                if !p.is_empty() && p.len() <= fim && &t[fim - p.len()..fim] == p {
                    ocorrencias.push(Ocorrencia {
                        padrao,
                        inicio: fim - p.len(),
                        fim,
                    });
                }
            }
        }
        ocorrencias
    }

    #[test]
    fn exemplo_classico_ushers() {
        let padroes = ["he", "she", "his", "hers"];
        let ac = AhoCorasick::new(&padroes);
        let resultado = ac.buscar("ushers");
        assert_eq!(
            resultado,
            vec![
                Ocorrencia {
                    padrao: 0,
                    inicio: 2,
                    fim: 4
                }, // he
                Ocorrencia {
                    padrao: 1,
                    inicio: 1,
                    fim: 4
                }, // she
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
        let ac = AhoCorasick::new(&["virus", "spam"]);
        assert!(ac.contem_algum("isso parece spam"));
        assert!(!ac.contem_algum("mensagem normal"));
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
            assert_eq!(
                AhoCorasick::new(&padroes).buscar(&texto),
                referencia(&refs, &texto),
                "padroes={padroes:?} texto={texto:?}"
            );
        }
    }
}
