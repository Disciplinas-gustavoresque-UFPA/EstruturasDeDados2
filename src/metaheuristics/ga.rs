use rand::Rng;

/// Configuração do Algoritmo Genético para evolução de strings.
#[derive(Debug, Clone)]
pub struct GaConfig {
    pub alvo: String,
    pub alfabeto: Vec<u8>,
    pub tam_populacao: usize,
    pub taxa_mutacao: f64,
    pub tam_torneio: usize,
    pub elitismo: usize,
    pub max_geracoes: usize,
}

impl Default for GaConfig {
    fn default() -> Self {
        Self {
            alvo: "Algoritmo Genetico em Rust!".to_string(),
            alfabeto: b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ !".to_vec(),
            tam_populacao: 200,
            taxa_mutacao: 0.05,
            tam_torneio: 5,
            elitismo: 2,
            max_geracoes: 1_000,
        }
    }
}

/// Resultado da execução do Algoritmo Genético.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GaResult {
    pub melhor_texto: String,
    pub melhor_fitness: usize,
    pub geracoes: usize,
    pub atingiu_alvo: bool,
}

#[derive(Clone)]
struct Individuo {
    genes: Vec<u8>,
    fitness: usize,
}

impl Individuo {
    fn novo_aleatorio<R: Rng>(rng: &mut R, alvo: &[u8], alfabeto: &[u8]) -> Self {
        let genes: Vec<u8> = (0..alvo.len())
            .map(|_| alfabeto[rng.gen_range(0..alfabeto.len())])
            .collect();
        Self::de_genes(genes, alvo)
    }

    fn de_genes(genes: Vec<u8>, alvo: &[u8]) -> Self {
        let fitness = calcular_fitness(&genes, alvo);
        Self { genes, fitness }
    }

    fn texto(&self) -> String {
        String::from_utf8_lossy(&self.genes).into_owned()
    }
}

/// Conta quantos caracteres coincidem na posição exata com o alvo.
fn calcular_fitness(genes: &[u8], alvo: &[u8]) -> usize {
    genes
        .iter()
        .zip(alvo.iter())
        .filter(|(g, a)| g == a)
        .count()
}

/// Escolhe `tam_torneio` indivíduos aleatórios e retorna o melhor entre eles.
fn selecao_torneio<'a, R: Rng>(
    populacao: &'a [Individuo],
    tam_torneio: usize,
    rng: &mut R,
) -> &'a Individuo {
    (0..tam_torneio)
        .map(|_| &populacao[rng.gen_range(0..populacao.len())])
        .max_by_key(|ind| ind.fitness)
        .expect("A população não pode estar vazia")
}

/// Cruzamento uniforme: cada gene do filho vem aleatoriamente do pai 1 ou do pai 2.
fn cruzamento<R: Rng>(pai1: &Individuo, pai2: &Individuo, rng: &mut R) -> Vec<u8> {
    pai1.genes
        .iter()
        .zip(pai2.genes.iter())
        .map(|(&g1, &g2)| if rng.gen_bool(0.5) { g1 } else { g2 })
        .collect()
}

/// Altera cada gene com probabilidade igual a `taxa_mutacao`.
fn mutar<R: Rng>(genes: &mut [u8], alfabeto: &[u8], taxa_mutacao: f64, rng: &mut R) {
    for gene in genes.iter_mut() {
        if rng.gen_range(0.0..1.0) < taxa_mutacao {
            *gene = alfabeto[rng.gen_range(0..alfabeto.len())];
        }
    }
}

/// Executa o Algoritmo Genético utilizando o gerador aleatório padrão da thread.
pub fn optimize(config: &GaConfig) -> GaResult {
    let mut rng = rand::thread_rng();
    optimize_with_rng(config, &mut rng)
}

/// Executa o Algoritmo Genético com um gerador aleatório explícito (útil para testes determinísticos).
pub fn optimize_with_rng<R: Rng>(config: &GaConfig, rng: &mut R) -> GaResult {
    assert!(
        config.tam_populacao > 0,
        "tam_populacao deve ser maior que zero"
    );
    assert!(
        !config.alfabeto.is_empty(),
        "alfabeto não pode estar vazio"
    );
    assert!(
        config.tam_torneio > 0,
        "tam_torneio deve ser maior que zero"
    );
    assert!(
        config.elitismo <= config.tam_populacao,
        "elitismo não pode ser maior que tam_populacao"
    );

    let alvo_bytes = config.alvo.as_bytes();

    // 1. Inicialização da população
    let mut populacao: Vec<Individuo> = (0..config.tam_populacao)
        .map(|_| Individuo::novo_aleatorio(rng, alvo_bytes, &config.alfabeto))
        .collect();

    let mut geracao = 0;

    loop {
        // 2. Ordena do maior fitness para o menor
        populacao.sort_by(|a, b| b.fitness.cmp(&a.fitness));

        let melhor = &populacao[0];
        let atingiu_alvo = melhor.fitness == alvo_bytes.len();

        // 3. Critério de parada (alvo atingido ou limite de gerações)
        if atingiu_alvo || geracao >= config.max_geracoes {
            return GaResult {
                melhor_texto: melhor.texto(),
                melhor_fitness: melhor.fitness,
                geracoes: geracao,
                atingiu_alvo,
            };
        }

        // 4. Construção da próxima geração
        let mut nova_populacao = Vec::with_capacity(config.tam_populacao);

        // Elitismo: preserva os melhores indivíduos intactos
        nova_populacao.extend_from_slice(&populacao[..config.elitismo]);

        // Reprodução até completar o tamanho da população
        while nova_populacao.len() < config.tam_populacao {
            let pai1 = selecao_torneio(&populacao, config.tam_torneio, rng);
            let pai2 = selecao_torneio(&populacao, config.tam_torneio, rng);

            let mut filho_genes = cruzamento(pai1, pai2, rng);
            mutar(&mut filho_genes, &config.alfabeto, config.taxa_mutacao, rng);

            nova_populacao.push(Individuo::de_genes(filho_genes, alvo_bytes));
        }

        populacao = nova_populacao;
        geracao += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn test_calcular_fitness() {
        assert_eq!(calcular_fitness(b"Rust!", b"Rust!"), 5);
        assert_eq!(calcular_fitness(b"Rast?", b"Rust!"), 3);
        assert_eq!(calcular_fitness(b"xxxxx", b"Rust!"), 0);
    }

    #[test]
    fn test_operadores_cruzamento_e_mutacao() {
        let mut rng = StdRng::seed_from_u64(42);
        let alvo = b"ABCD";
        let pai1 = Individuo::de_genes(b"AAAA".to_vec(), alvo);
        let pai2 = Individuo::de_genes(b"BBBB".to_vec(), alvo);

        let mut filho = cruzamento(&pai1, &pai2, &mut rng);
        assert_eq!(filho.len(), 4);
        assert!(filho.iter().all(|&g| g == b'A' || g == b'B'));

        // Taxa de mutação 1.0 deve substituir todos os genes por caracteres do alfabeto
        let alfabeto = b"Z";
        mutar(&mut filho, alfabeto, 1.0, &mut rng);
        assert_eq!(filho, b"ZZZZ");
    }

    #[test]
    fn test_selecao_torneio_retorna_melhor_quando_populacao_homogenea() {
        let mut rng = StdRng::seed_from_u64(7);
        let alvo = b"Rust";
        let populacao = vec![
            Individuo::de_genes(b"xxxx".to_vec(), alvo),
            Individuo::de_genes(b"Rust".to_vec(), alvo),
        ];

        // Com torneio grande, a probabilidade de selecionar o melhor é praticamente certa
        let escolhido = selecao_torneio(&populacao, 20, &mut rng);
        assert_eq!(escolhido.fitness, 4);
    }

    #[test]
    fn test_convergencia_alvo_simples() {
        let mut rng = StdRng::seed_from_u64(42);
        let config = GaConfig {
            alvo: "Rust!".to_string(),
            alfabeto: b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ !".to_vec(),
            tam_populacao: 100,
            taxa_mutacao: 0.05,
            tam_torneio: 5,
            elitismo: 2,
            max_geracoes: 500,
        };

        let resultado = optimize_with_rng(&config, &mut rng);

        assert!(resultado.atingiu_alvo);
        assert_eq!(resultado.melhor_texto, "Rust!");
        assert_eq!(resultado.melhor_fitness, 5);
        assert!(resultado.geracoes <= config.max_geracoes);
    }

    #[test]
    fn test_parada_por_max_geracoes() {
        let mut rng = StdRng::seed_from_u64(42);
        // Alvo contém '9', que não existe no alfabeto, forçando parada por max_geracoes
        let config = GaConfig {
            alvo: "Rust9".to_string(),
            alfabeto: b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".to_vec(),
            tam_populacao: 50,
            taxa_mutacao: 0.05,
            tam_torneio: 3,
            elitismo: 2,
            max_geracoes: 25,
        };

        let resultado = optimize_with_rng(&config, &mut rng);

        assert!(!resultado.atingiu_alvo);
        assert_eq!(resultado.geracoes, 25);
        assert!(resultado.melhor_fitness < config.alvo.len());
    }

    #[test]
    #[should_panic(expected = "elitismo não pode ser maior que tam_populacao")]
    fn test_elitismo_maior_que_populacao_gera_panic() {
        let mut rng = StdRng::seed_from_u64(42);
        let config = GaConfig {
            tam_populacao: 5,
            elitismo: 6,
            ..GaConfig::default()
        };

        let _ = optimize_with_rng(&config, &mut rng);
    }
}