//! Método Simplex de duas fases com a regra de Dantzig.
//!
//! Autor: F Cabral (Fscript06)
//!
//! Resolve problemas de programação linear da forma:
//!
//! ```text
//! maximizar (ou minimizar)  c1*x1 + c2*x2 + ... + cn*xn
//! sujeito a                 a_i1*x1 + ... + a_in*xn  (<=, >=, =)  b_i
//!                           x1, ..., xn >= 0
//! ```
//!
//! # Como funciona
//! 1. As restrições são normalizadas para ter termo independente `b >= 0`.
//! 2. Restrições `<=` ganham uma variável de folga (já forma uma base viável).
//!    Restrições `>=` ganham uma variável de excesso e uma artificial.
//!    Restrições `=` ganham uma variável artificial.
//! 3. **Fase I**: minimiza a soma das variáveis artificiais. Se o mínimo for
//!    maior que zero, o problema é inviável. Caso contrário, as artificiais
//!    saem da base e sobra uma base viável do problema original.
//! 4. **Fase II**: a partir dessa base, otimiza a função objetivo original.
//!
//! # Regra de Dantzig
//! A variável que entra na base é a de **maior melhoria por unidade**, isto é,
//! a de custo reduzido mais negativo. Essa regra pode entrar em ciclo em
//! problemas degenerados. Para garantir término, depois de
//! [`LIMITE_DEGENERADAS`] pivôs degenerados seguidos o algoritmo passa a usar
//! a regra de Bland (menor índice) até sair da degeneração.
//!
//! # Complexidade
//! Seja `m` o número de restrições e `n` o de variáveis. O quadro (tableau)
//! tem `m` linhas e no máximo `n + 2m` colunas.
//!
//! | Item                         | Custo                          |
//! |------------------------------|--------------------------------|
//! | uma iteração (pivô)          | O(m * (n + m)) tempo           |
//! | memória                      | O(m * (n + m))                 |
//! | iterações, caso típico       | de O(m) a O(3m)                |
//! | iterações, pior caso         | exponencial (2^n - 1 pivôs)    |
//!
//! O pior caso da regra de Dantzig é demonstrado pelo cubo de Klee-Minty
//! (veja os testes), que força 2^n - 1 pivôs. Na prática o Simplex costuma
//! ser muito mais rápido que esse limite.
//!
//! # Precisão numérica
//! Usa `f64` com tolerância absoluta de `1e-9` para comparações com zero e
//! `1e-7` para decidir inviabilidade. Problemas muito mal condicionados
//! podem exigir outra escala.

/// Tolerância para tratar um número como zero.
const EPS: f64 = 1e-9;
/// Tolerância para aceitar a soma das artificiais como zero na fase I.
const TOL_VIABILIDADE: f64 = 1e-7;
/// Pivôs degenerados seguidos antes de trocar da regra de Dantzig para Bland.
pub const LIMITE_DEGENERADAS: usize = 50;
/// Segurança contra laços infinitos por erro numérico.
const MAX_ITERACOES: usize = 100_000;

/// Sentido da otimização.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sentido {
    Maximizar,
    Minimizar,
}

/// Tipo da restrição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relacao {
    MenorOuIgual,
    MaiorOuIgual,
    Igual,
}

/// Uma restrição linear: `coeficientes · x  (relação)  termo_independente`.
#[derive(Debug, Clone, PartialEq)]
pub struct Restricao {
    pub coeficientes: Vec<f64>,
    pub relacao: Relacao,
    pub termo_independente: f64,
}

impl Restricao {
    /// Cria uma restrição.
    pub fn new(coeficientes: Vec<f64>, relacao: Relacao, termo_independente: f64) -> Self {
        Self {
            coeficientes,
            relacao,
            termo_independente,
        }
    }
}

/// Problema de programação linear com variáveis `x >= 0`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProblemaLinear {
    pub sentido: Sentido,
    /// Coeficientes da função objetivo.
    pub custos: Vec<f64>,
    pub restricoes: Vec<Restricao>,
}

/// Resultado da resolução.
#[derive(Debug, Clone, PartialEq)]
pub enum Resultado {
    /// Solução ótima encontrada.
    Otimo {
        /// Valores das variáveis originais.
        x: Vec<f64>,
        /// Valor da função objetivo em `x`.
        valor: f64,
        /// Total de pivôs (fases I e II).
        iteracoes: usize,
    },
    /// Nenhum ponto satisfaz todas as restrições.
    Inviavel,
    /// A função objetivo melhora indefinidamente.
    Ilimitado,
}

/// Como terminou uma rodada do Simplex.
enum Fim {
    Otimo,
    Ilimitado,
}

/// Quadro do Simplex. Cada linha tem `colunas` coeficientes e, no final, o
/// termo independente.
struct Quadro {
    linhas: Vec<Vec<f64>>,
    /// Variável básica de cada linha.
    base: Vec<usize>,
    colunas: usize,
}

impl Quadro {
    /// Custo reduzido da coluna `j` para o vetor de custos dado.
    fn custo_reduzido(&self, custos: &[f64], j: usize) -> f64 {
        let da_base: f64 = self
            .base
            .iter()
            .zip(&self.linhas)
            .map(|(&b, linha)| custos[b] * linha[j])
            .sum();
        custos[j] - da_base
    }

    /// Operação de pivô na posição (`lin`, `col`).
    fn pivotar(&mut self, lin: usize, col: usize) {
        let pivo = self.linhas[lin][col];
        for v in &mut self.linhas[lin] {
            *v /= pivo;
        }
        self.linhas[lin][col] = 1.0;
        let linha_pivo = self.linhas[lin].clone();

        for (i, linha) in self.linhas.iter_mut().enumerate() {
            if i == lin {
                continue;
            }
            let fator = linha[col];
            if fator != 0.0 {
                for (v, p) in linha.iter_mut().zip(&linha_pivo) {
                    *v -= fator * p;
                }
                linha[col] = 0.0;
            }
        }
        self.base[lin] = col;
    }

    /// Tira as variáveis artificiais (colunas `>= primeira_artificial`) da
    /// base ao fim da fase I. Linhas redundantes são removidas.
    fn expulsar_artificiais(&mut self, primeira_artificial: usize) {
        let mut i = 0;
        while i < self.linhas.len() {
            if self.base[i] < primeira_artificial {
                i += 1;
                continue;
            }
            let coluna = self.linhas[i][..primeira_artificial]
                .iter()
                .position(|v| v.abs() > EPS);
            match coluna {
                Some(j) => {
                    self.pivotar(i, j);
                    i += 1;
                }
                None => {
                    // Linha combinação das outras: restrição redundante.
                    self.linhas.remove(i);
                    self.base.remove(i);
                }
            }
        }
    }
}

/// Roda o Simplex (minimização) sobre o quadro, considerando só as primeiras
/// `elegiveis` colunas como candidatas a entrar na base.
fn iterar(
    quadro: &mut Quadro,
    custos: &[f64],
    elegiveis: usize,
    iteracoes: &mut usize,
) -> Result<Fim, String> {
    let rhs = quadro.colunas;
    let mut degeneradas = 0usize;

    loop {
        if *iteracoes >= MAX_ITERACOES {
            return Err("limite de iterações excedido".to_string());
        }
        let usar_bland = degeneradas >= LIMITE_DEGENERADAS;

        // Variável que entra: Dantzig (mais negativa) ou Bland (primeira).
        let mut entrada: Option<usize> = None;
        let mut melhor = -EPS;
        for j in 0..elegiveis {
            let d = quadro.custo_reduzido(custos, j);
            if d < melhor {
                entrada = Some(j);
                melhor = d;
                if usar_bland {
                    break;
                }
            }
        }
        let Some(col) = entrada else {
            return Ok(Fim::Otimo);
        };

        // Teste da razão mínima: decide a variável que sai.
        let mut saida: Option<(usize, f64)> = None;
        for (i, linha) in quadro.linhas.iter().enumerate() {
            let coef = linha[col];
            if coef > EPS {
                let razao = linha[rhs].max(0.0) / coef;
                let melhor_saida = match saida {
                    None => true,
                    Some((k, r)) => {
                        razao < r - EPS
                            || ((razao - r).abs() <= EPS && quadro.base[i] < quadro.base[k])
                    }
                };
                if melhor_saida {
                    saida = Some((i, razao));
                }
            }
        }
        let Some((lin, razao)) = saida else {
            return Ok(Fim::Ilimitado);
        };

        if razao <= EPS {
            degeneradas += 1;
        } else {
            degeneradas = 0;
        }
        quadro.pivotar(lin, col);
        *iteracoes += 1;
    }
}

/// Confere se o problema está bem formado.
fn validar(p: &ProblemaLinear) -> Result<(), String> {
    let n = p.custos.len();
    if n == 0 {
        return Err("o problema precisa de pelo menos uma variável".to_string());
    }
    if p.custos.iter().any(|v| !v.is_finite()) {
        return Err("custos devem ser números finitos".to_string());
    }
    for (i, r) in p.restricoes.iter().enumerate() {
        if r.coeficientes.len() != n {
            return Err(format!(
                "a restrição {i} tem {} coeficientes, esperado {n}",
                r.coeficientes.len()
            ));
        }
        if r.coeficientes.iter().any(|v| !v.is_finite()) || !r.termo_independente.is_finite() {
            return Err(format!("a restrição {i} tem valores não finitos"));
        }
    }
    Ok(())
}

/// Resolve o problema pelo método Simplex de duas fases.
///
/// Retorna `Err` apenas para problemas malformados (dimensões erradas,
/// valores não finitos) ou falha numérica.
pub fn resolver(p: &ProblemaLinear) -> Result<Resultado, String> {
    validar(p)?;
    let n = p.custos.len();
    let m = p.restricoes.len();

    // Normaliza para termo independente >= 0.
    let normalizadas: Vec<Restricao> = p
        .restricoes
        .iter()
        .map(|r| {
            if r.termo_independente < 0.0 {
                let relacao = match r.relacao {
                    Relacao::MenorOuIgual => Relacao::MaiorOuIgual,
                    Relacao::MaiorOuIgual => Relacao::MenorOuIgual,
                    Relacao::Igual => Relacao::Igual,
                };
                Restricao::new(
                    r.coeficientes.iter().map(|v| -v).collect(),
                    relacao,
                    -r.termo_independente,
                )
            } else {
                r.clone()
            }
        })
        .collect();

    let n_folgas = normalizadas
        .iter()
        .filter(|r| r.relacao != Relacao::Igual)
        .count();
    let n_artificiais = normalizadas
        .iter()
        .filter(|r| r.relacao != Relacao::MenorOuIgual)
        .count();
    let primeira_artificial = n + n_folgas;
    let total = primeira_artificial + n_artificiais;

    // Monta o quadro inicial com a base trivial.
    let mut linhas = vec![vec![0.0; total + 1]; m];
    let mut base = vec![0usize; m];
    let mut prox_folga = n;
    let mut prox_artificial = primeira_artificial;
    for (i, r) in normalizadas.iter().enumerate() {
        linhas[i][..n].copy_from_slice(&r.coeficientes);
        linhas[i][total] = r.termo_independente;
        match r.relacao {
            Relacao::MenorOuIgual => {
                linhas[i][prox_folga] = 1.0;
                base[i] = prox_folga;
                prox_folga += 1;
            }
            Relacao::MaiorOuIgual => {
                linhas[i][prox_folga] = -1.0;
                prox_folga += 1;
                linhas[i][prox_artificial] = 1.0;
                base[i] = prox_artificial;
                prox_artificial += 1;
            }
            Relacao::Igual => {
                linhas[i][prox_artificial] = 1.0;
                base[i] = prox_artificial;
                prox_artificial += 1;
            }
        }
    }
    let mut quadro = Quadro {
        linhas,
        base,
        colunas: total,
    };
    let mut iteracoes = 0usize;

    // Fase I: minimizar a soma das artificiais.
    if n_artificiais > 0 {
        let mut custos1 = vec![0.0; total];
        for c in custos1.iter_mut().skip(primeira_artificial) {
            *c = 1.0;
        }
        if let Fim::Ilimitado = iterar(&mut quadro, &custos1, total, &mut iteracoes)? {
            return Err("fase I ilimitada (estado impossível)".to_string());
        }
        let soma_artificiais: f64 = quadro
            .base
            .iter()
            .zip(&quadro.linhas)
            .map(|(&b, linha)| custos1[b] * linha[total])
            .sum();
        if soma_artificiais > TOL_VIABILIDADE {
            return Ok(Resultado::Inviavel);
        }
        quadro.expulsar_artificiais(primeira_artificial);
    }

    // Fase II: objetivo original (sempre como minimização).
    let mut custos2 = vec![0.0; total];
    for (c, &original) in custos2.iter_mut().zip(&p.custos) {
        *c = match p.sentido {
            Sentido::Minimizar => original,
            Sentido::Maximizar => -original,
        };
    }
    match iterar(&mut quadro, &custos2, primeira_artificial, &mut iteracoes)? {
        Fim::Ilimitado => Ok(Resultado::Ilimitado),
        Fim::Otimo => {
            let mut x = vec![0.0; n];
            for (&b, linha) in quadro.base.iter().zip(&quadro.linhas) {
                if b < n {
                    x[b] = linha[total].max(0.0);
                }
            }
            let valor = p.custos.iter().zip(&x).map(|(c, v)| c * v).sum();
            Ok(Resultado::Otimo {
                x,
                valor,
                iteracoes,
            })
        }
    }
}

#[cfg(test)]
mod testes {
    use super::Relacao::{Igual, MaiorOuIgual, MenorOuIgual};
    use super::Sentido::{Maximizar, Minimizar};
    use super::*;

    fn perto(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    fn problema(sentido: Sentido, custos: &[f64], r: &[(&[f64], Relacao, f64)]) -> ProblemaLinear {
        ProblemaLinear {
            sentido,
            custos: custos.to_vec(),
            restricoes: r
                .iter()
                .map(|(c, rel, b)| Restricao::new(c.to_vec(), *rel, *b))
                .collect(),
        }
    }

    fn otimo(p: &ProblemaLinear) -> (Vec<f64>, f64, usize) {
        match resolver(p).unwrap() {
            Resultado::Otimo {
                x,
                valor,
                iteracoes,
            } => (x, valor, iteracoes),
            outro => panic!("esperava solução ótima, veio {outro:?}"),
        }
    }

    #[test]
    fn maximizacao_classica_so_com_menor_ou_igual() {
        // max 3x + 5y; x <= 4; 2y <= 12; 3x + 2y <= 18  ->  (2, 6), 36
        let p = problema(
            Maximizar,
            &[3.0, 5.0],
            &[
                (&[1.0, 0.0], MenorOuIgual, 4.0),
                (&[0.0, 2.0], MenorOuIgual, 12.0),
                (&[3.0, 2.0], MenorOuIgual, 18.0),
            ],
        );
        let (x, valor, _) = otimo(&p);
        assert!(perto(x[0], 2.0) && perto(x[1], 6.0));
        assert!(perto(valor, 36.0));
    }

    #[test]
    fn minimizacao_com_maior_ou_igual_usa_fase_um() {
        // min 2x + 3y; x + y >= 4; x + 3y >= 6  ->  (3, 1), 9
        let p = problema(
            Minimizar,
            &[2.0, 3.0],
            &[
                (&[1.0, 1.0], MaiorOuIgual, 4.0),
                (&[1.0, 3.0], MaiorOuIgual, 6.0),
            ],
        );
        let (x, valor, _) = otimo(&p);
        assert!(perto(x[0], 3.0) && perto(x[1], 1.0));
        assert!(perto(valor, 9.0));
    }

    #[test]
    fn restricao_de_igualdade() {
        // max x + 2y; x + y = 5; x <= 3  ->  (0, 5), 10
        let p = problema(
            Maximizar,
            &[1.0, 2.0],
            &[(&[1.0, 1.0], Igual, 5.0), (&[1.0, 0.0], MenorOuIgual, 3.0)],
        );
        let (x, valor, _) = otimo(&p);
        assert!(perto(x[0], 0.0) && perto(x[1], 5.0));
        assert!(perto(valor, 10.0));
    }

    #[test]
    fn termo_independente_negativo_e_normalizado() {
        // min x; -x <= -2 (equivale a x >= 2)  ->  x = 2
        let p = problema(Minimizar, &[1.0], &[(&[-1.0], MenorOuIgual, -2.0)]);
        let (x, valor, _) = otimo(&p);
        assert!(perto(x[0], 2.0) && perto(valor, 2.0));
    }

    #[test]
    fn problema_inviavel() {
        // x <= 1 e x >= 2
        let p = problema(
            Maximizar,
            &[1.0],
            &[(&[1.0], MenorOuIgual, 1.0), (&[1.0], MaiorOuIgual, 2.0)],
        );
        assert_eq!(resolver(&p).unwrap(), Resultado::Inviavel);
    }

    #[test]
    fn problema_ilimitado() {
        // max x + y; x - y <= 1
        let p = problema(Maximizar, &[1.0, 1.0], &[(&[1.0, -1.0], MenorOuIgual, 1.0)]);
        assert_eq!(resolver(&p).unwrap(), Resultado::Ilimitado);
    }

    #[test]
    fn sem_restricoes_minimizacao_com_custo_positivo() {
        let p = problema(Minimizar, &[1.0, 2.0], &[]);
        let (x, valor, iter) = otimo(&p);
        assert_eq!(x, vec![0.0, 0.0]);
        assert!(perto(valor, 0.0));
        assert_eq!(iter, 0);
    }

    #[test]
    fn sem_restricoes_maximizacao_e_ilimitada() {
        let p = problema(Maximizar, &[1.0], &[]);
        assert_eq!(resolver(&p).unwrap(), Resultado::Ilimitado);
    }

    #[test]
    fn restricoes_de_igualdade_redundantes() {
        // x + y = 2 e 2x + 2y = 4 (a segunda é redundante); max x -> 2
        let p = problema(
            Maximizar,
            &[1.0, 0.0],
            &[(&[1.0, 1.0], Igual, 2.0), (&[2.0, 2.0], Igual, 4.0)],
        );
        let (x, valor, _) = otimo(&p);
        assert!(perto(x[0], 2.0) && perto(x[1], 0.0));
        assert!(perto(valor, 2.0));
    }

    #[test]
    fn exemplo_de_beale_que_cicla_com_dantzig_puro_termina() {
        // Exemplo clássico de ciclagem; ótimo = -1/20 em (1/25, 0, 1, 0).
        let p = problema(
            Minimizar,
            &[-0.75, 150.0, -0.02, 6.0],
            &[
                (&[0.25, -60.0, -0.04, 9.0], MenorOuIgual, 0.0),
                (&[0.5, -90.0, -0.02, 3.0], MenorOuIgual, 0.0),
                (&[0.0, 0.0, 1.0, 0.0], MenorOuIgual, 1.0),
            ],
        );
        let (x, valor, _) = otimo(&p);
        assert!(perto(valor, -0.05));
        assert!(perto(x[0], 0.04) && perto(x[2], 1.0));
    }

    /// Cubo de Klee-Minty de dimensão `n`: o pior caso da regra de Dantzig.
    fn klee_minty(n: usize) -> ProblemaLinear {
        let custos: Vec<f64> = (0..n).map(|j| 2f64.powi((n - 1 - j) as i32)).collect();
        let restricoes = (0..n)
            .map(|i| {
                let mut coef = vec![0.0; n];
                for (j, c) in coef.iter_mut().enumerate().take(i) {
                    *c = 2f64.powi((i - j + 1) as i32);
                }
                coef[i] = 1.0;
                Restricao::new(coef, MenorOuIgual, 5f64.powi((i + 1) as i32))
            })
            .collect();
        ProblemaLinear {
            sentido: Maximizar,
            custos,
            restricoes,
        }
    }

    #[test]
    fn pior_caso_klee_minty_faz_dois_elevado_a_n_menos_um_pivos() {
        for n in 2..=6 {
            let (x, valor, iteracoes) = otimo(&klee_minty(n));
            let esperado = 5f64.powi(n as i32);
            assert!(perto(valor, esperado), "n = {n}: valor {valor}");
            assert!(perto(x[n - 1], esperado));
            assert_eq!(iteracoes, (1usize << n) - 1, "n = {n}");
        }
    }

    #[test]
    fn dimensao_errada_retorna_erro() {
        let p = problema(Maximizar, &[1.0, 1.0], &[(&[1.0], MenorOuIgual, 1.0)]);
        assert!(resolver(&p).is_err());
    }

    #[test]
    fn sem_variaveis_retorna_erro() {
        let p = problema(Maximizar, &[], &[]);
        assert!(resolver(&p).is_err());
    }

    #[test]
    fn valores_nao_finitos_retornam_erro() {
        let p = problema(Maximizar, &[f64::NAN], &[(&[1.0], MenorOuIgual, 1.0)]);
        assert!(resolver(&p).is_err());
        let q = problema(Maximizar, &[1.0], &[(&[1.0], MenorOuIgual, f64::INFINITY)]);
        assert!(resolver(&q).is_err());
    }

    // --- Teste de propriedade: compara com força bruta em 2 variáveis ---

    /// Gerador pseudoaleatório simples (sem bibliotecas externas).
    struct Lcg(u64);

    impl Lcg {
        fn inteiro(&mut self, min: i32, max: i32) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let faixa = (max - min + 1) as u64;
            f64::from(min) + ((self.0 >> 33) % faixa) as f64
        }
    }

    /// Enumera os vértices (interseções de duas retas) e devolve o melhor
    /// valor viável, ou `None` se não há ponto viável.
    fn forca_bruta(p: &ProblemaLinear) -> Option<f64> {
        let mut retas = vec![(1.0, 0.0, 0.0), (0.0, 1.0, 0.0)];
        for r in &p.restricoes {
            retas.push((r.coeficientes[0], r.coeficientes[1], r.termo_independente));
        }
        let viavel = |x: f64, y: f64| {
            x >= -1e-7
                && y >= -1e-7
                && p.restricoes.iter().all(|r| {
                    let lado = r.coeficientes[0] * x + r.coeficientes[1] * y;
                    match r.relacao {
                        MenorOuIgual => lado <= r.termo_independente + 1e-7,
                        MaiorOuIgual => lado >= r.termo_independente - 1e-7,
                        Igual => (lado - r.termo_independente).abs() <= 1e-7,
                    }
                })
        };
        let mut melhor: Option<f64> = None;
        for (i, &(a1, b1, c1)) in retas.iter().enumerate() {
            for &(a2, b2, c2) in retas.iter().skip(i + 1) {
                let det = a1 * b2 - a2 * b1;
                if det.abs() < 1e-12 {
                    continue;
                }
                let x = (c1 * b2 - c2 * b1) / det;
                let y = (a1 * c2 - a2 * c1) / det;
                if viavel(x, y) {
                    let v = p.custos[0] * x + p.custos[1] * y;
                    melhor = Some(match (melhor, p.sentido) {
                        (None, _) => v,
                        (Some(m), Maximizar) => m.max(v),
                        (Some(m), Minimizar) => m.min(v),
                    });
                }
            }
        }
        melhor
    }

    #[test]
    fn concorda_com_forca_bruta_em_problemas_aleatorios() {
        let mut sorteio = Lcg(42);
        for caso in 0..300 {
            let mut restricoes = Vec::new();
            for _ in 0..(1 + (sorteio.inteiro(0, 3) as usize)) {
                let relacao = if sorteio.inteiro(0, 1) == 0.0 {
                    MenorOuIgual
                } else {
                    MaiorOuIgual
                };
                restricoes.push(Restricao::new(
                    vec![sorteio.inteiro(-5, 5), sorteio.inteiro(-5, 5)],
                    relacao,
                    sorteio.inteiro(-10, 20),
                ));
            }
            // Caixa que garante região limitada.
            restricoes.push(Restricao::new(vec![1.0, 0.0], MenorOuIgual, 10.0));
            restricoes.push(Restricao::new(vec![0.0, 1.0], MenorOuIgual, 10.0));
            let p = ProblemaLinear {
                sentido: if sorteio.inteiro(0, 1) == 0.0 {
                    Maximizar
                } else {
                    Minimizar
                },
                custos: vec![sorteio.inteiro(-5, 5), sorteio.inteiro(-5, 5)],
                restricoes,
            };

            match (resolver(&p).unwrap(), forca_bruta(&p)) {
                (Resultado::Otimo { valor, .. }, Some(esperado)) => {
                    assert!(
                        perto(valor, esperado),
                        "caso {caso}: {valor} vs {esperado}\n{p:?}"
                    );
                }
                (Resultado::Inviavel, None) => {}
                (obtido, esperado) => {
                    panic!("caso {caso}: obtido {obtido:?}, esperado {esperado:?}\n{p:?}")
                }
            }
        }
    }
}
