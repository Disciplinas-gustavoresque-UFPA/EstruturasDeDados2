//! Casamento aproximado de cadeias com o algoritmo Shift-And (Wu e Manber).
//!
//! Encontra as ocorrências de um padrão num texto permitindo até `k` erros,
//! onde cada erro é uma inserção, uma remoção ou uma troca de caractere.
//! Com `k = 0`, o resultado é o mesmo do casamento exato.
//!
//! O algoritmo guarda o estado da busca em bits de um `u64` (um bit por
//! posição do padrão), por isso o padrão pode ter no máximo 64 caracteres.
//! O texto e o padrão são tratados byte a byte (adequado para ASCII).
//!
//! Complexidade: O(m + σ) para montar as máscaras e O(k · n) para varrer o
//! texto, com n = tamanho do texto, m = tamanho do padrão e σ = 256.

/// Tamanho máximo do padrão (quantidade de bits de um `u64`).
pub const TAMANHO_MAXIMO_PADRAO: usize = 64;

/// Procura `padrao` em `texto` permitindo até `k` erros.
///
/// Devolve as posições (índices em bytes) do **último caractere** de cada
/// ocorrência encontrada no texto, em ordem crescente.
///
/// O uso esperado é com `k` menor que o tamanho do padrão. Com `k` maior ou
/// igual ao tamanho do padrão, toda posição do texto é uma ocorrência (basta
/// apagar o padrão inteiro); por isso valores maiores de `k` são tratados
/// como `k = padrao.len()`, sem custo extra de memória.
///
/// # Panics
///
/// Se o padrão tiver mais de [`TAMANHO_MAXIMO_PADRAO`] caracteres.
///
/// # Exemplo
///
/// ```
/// use estruturas_de_dados_2::searching::shift_and_aproximado::shift_and_aproximado;
///
/// // Exato: "casa" termina na posição 5 de "a casa".
/// assert_eq!(shift_and_aproximado("a casa", "casa", 0), vec![5]);
///
/// // Com 1 erro, "cassa" também casa com "casa".
/// assert!(shift_and_aproximado("cassa", "casa", 1).contains(&4));
/// ```
#[must_use]
pub fn shift_and_aproximado(texto: &str, padrao: &str, k: usize) -> Vec<usize> {
    let padrao = padrao.as_bytes();
    let m = padrao.len();
    assert!(
        m <= TAMANHO_MAXIMO_PADRAO,
        "o padrão pode ter no máximo {TAMANHO_MAXIMO_PADRAO} caracteres"
    );
    if m == 0 {
        return Vec::new();
    }
    // Com k >= m o resultado já é "todas as posições": limitar k evita alocar
    // k + 1 estados à toa (e o estouro de `0..=k` com k = usize::MAX).
    let k = k.min(m);

    let mascaras = montar_mascaras(padrao);
    let bit_final = 1u64 << (m - 1);

    // r[j] = prefixos do padrão que casam com até j erros terminando no caractere atual.
    // Começa com os j primeiros bits ligados: até j caracteres do padrão podem ser "pulados".
    let mut r: Vec<u64> = (0..=k).map(|j| mascara_inicial(j, m)).collect();
    let mut ocorrencias = Vec::new();

    for (i, &c) in texto.as_bytes().iter().enumerate() {
        let mascara = mascaras[c as usize];
        let mut anterior = r[0]; // r[j-1] antes de ler o caractere
        r[0] = ((r[0] << 1) | 1) & mascara;

        for j in 1..=k {
            let atual = r[j];
            r[j] = (((atual << 1) | 1) & mascara) // casamento
                | anterior // inserção no texto
                | (anterior << 1) // troca
                | (r[j - 1] << 1) // remoção do padrão
                | 1;
            anterior = atual;
        }

        if r[k] & bit_final != 0 {
            ocorrencias.push(i);
        }
    }

    ocorrencias
}

/// Máscara de cada caractere: o bit `j` fica ligado se `padrao[j]` for aquele caractere.
fn montar_mascaras(padrao: &[u8]) -> [u64; 256] {
    let mut mascaras = [0u64; 256];
    for (j, &c) in padrao.iter().enumerate() {
        mascaras[c as usize] |= 1 << j;
    }
    mascaras
}

/// Estado inicial com `j` erros: os `j` primeiros bits ligados (limitado a `m` bits).
fn mascara_inicial(j: usize, m: usize) -> u64 {
    let bits = j.min(m);
    if bits == 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Referência ingênua por programação dinâmica (algoritmo de Sellers).
    fn referencia(texto: &str, padrao: &str, k: usize) -> Vec<usize> {
        let (t, p) = (texto.as_bytes(), padrao.as_bytes());
        if p.is_empty() {
            return Vec::new();
        }
        let mut coluna: Vec<usize> = (0..=p.len()).collect();
        let mut ocorrencias = Vec::new();
        for (i, &c) in t.iter().enumerate() {
            let mut diagonal = coluna[0];
            coluna[0] = 0;
            for j in 1..=p.len() {
                let custo = usize::from(p[j - 1] != c);
                let novo = (diagonal + custo).min(coluna[j] + 1).min(coluna[j - 1] + 1);
                diagonal = coluna[j];
                coluna[j] = novo;
            }
            if coluna[p.len()] <= k {
                ocorrencias.push(i);
            }
        }
        ocorrencias
    }

    #[test]
    fn exato_com_zero_erros() {
        assert_eq!(shift_and_aproximado("abracadabra", "abra", 0), vec![3, 10]);
        assert_eq!(
            shift_and_aproximado("abracadabra", "xyz", 0),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn um_erro_de_troca_insercao_e_remocao() {
        assert!(shift_and_aproximado("cata", "casa", 1).contains(&3)); // troca
        assert!(shift_and_aproximado("cassa", "casa", 1).contains(&4)); // inserção
        assert!(shift_and_aproximado("caa", "casa", 1).contains(&2)); // remoção
        assert!(!shift_and_aproximado("cxxa", "casa", 1).contains(&3));
    }

    #[test]
    fn padrao_vazio_nao_tem_ocorrencias() {
        assert!(shift_and_aproximado("texto", "", 1).is_empty());
    }

    #[test]
    #[should_panic(expected = "no máximo 64")]
    fn padrao_maior_que_64_entra_em_panico() {
        let padrao = "a".repeat(65);
        shift_and_aproximado("aaaa", &padrao, 0);
    }

    #[test]
    fn k_muito_grande_nao_estoura_e_casa_em_todas_as_posicoes() {
        assert!(shift_and_aproximado("", "a", usize::MAX).is_empty());
        assert_eq!(shift_and_aproximado("xyz", "ab", usize::MAX), vec![0, 1, 2]);
        for k in 2..6 {
            assert_eq!(
                shift_and_aproximado("abracadabra", "abra", k),
                referencia("abracadabra", "abra", k)
            );
        }
        assert_eq!(
            shift_and_aproximado("abracadabra", "abra", usize::MAX),
            shift_and_aproximado("abracadabra", "abra", 4)
        );
    }

    #[test]
    fn melhor_caso_padrao_sem_ocorrencias() {
        // Nenhum caractere do padrão aparece no texto: os estados ficam vazios.
        let texto = "x".repeat(10_000);
        assert!(shift_and_aproximado(&texto, "abc", 0).is_empty());
    }

    #[test]
    fn pior_caso_muitos_erros_casam_em_quase_todo_lugar() {
        // Com k = m - 1, quase qualquer posição do texto é ocorrência.
        let texto = "abcd".repeat(2_500);
        let resultado = shift_and_aproximado(&texto, "abcz", 3);
        assert_eq!(resultado, referencia(&texto, "abcz", 3));
        assert_eq!(resultado.len(), texto.len());
    }

    #[test]
    fn padrao_com_64_caracteres() {
        let padrao: String = (0..64).map(|i| (b'a' + (i % 26) as u8) as char).collect();
        let texto = format!("xx{padrao}yy");
        assert_eq!(shift_and_aproximado(&texto, &padrao, 0), vec![65]);
        assert_eq!(
            shift_and_aproximado(&texto, &padrao, 2),
            referencia(&texto, &padrao, 2)
        );
    }

    #[test]
    fn concorda_com_a_programacao_dinamica_em_casos_aleatorios() {
        // Gerador pseudoaleatório simples para não depender de bibliotecas.
        let mut semente: u64 = 42;
        let mut proximo = move || {
            semente = semente
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (semente >> 33) as usize
        };
        for _ in 0..500 {
            let texto: String = (0..proximo() % 40)
                .map(|_| (b'a' + (proximo() % 3) as u8) as char)
                .collect();
            let padrao: String = (0..1 + proximo() % 8)
                .map(|_| (b'a' + (proximo() % 3) as u8) as char)
                .collect();
            let k = proximo() % 4;
            assert_eq!(
                shift_and_aproximado(&texto, &padrao, k),
                referencia(&texto, &padrao, k),
                "texto={texto:?} padrao={padrao:?} k={k}"
            );
        }
    }
}
