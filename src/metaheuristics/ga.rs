use rand::Rng;

const ALVO: &str = "Algoritmo Genetico em Rust!";
const ALFABETO: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ !";

const TAM_POPULACAO: usize = 200;
const TAXA_MUTACAO: f64 = 0.05;
const TAM_TORNEIO: usize = 5;
const ELITISMO: usize = 2;

#[derive(Clone)]
struct Individuo {
    genes: Vec<u8>,
    fitness: usize,
}

impl Individuo {
    fn novo_aleatorio<R: Rng>(rng: &mut R, alvo: &[u8]) -> Self {
        let genes: Vec<u8> = (0..alvo.len())
            .map(|_| ALFABETO[rng.gen_range(0..ALFABETO.len())])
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

/// Escolhe `TAM_TORNEIO` indivíduos aleatórios e retorna o melhor entre eles.
fn selecao_torneio<'a, R: Rng>(populacao: &'a [Individuo], rng: &mut R) -> &'a Individuo {
    (0..TAM_TORNEIO)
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

/// Altera cada gene com probabilidade igual a `TAXA_MUTACAO`.
fn mutar<R: Rng>(genes: &mut [u8], rng: &mut R) {
    for gene in genes.iter_mut() {
        if rng.gen::<f64>() < TAXA_MUTACAO {
            *gene = ALFABETO[rng.gen_range(0..ALFABETO.len())];
        }
    }
}

fn main() {
    let mut rng = rand::thread_rng();
    let alvo_bytes = ALVO.as_bytes();

    // 1. Inicialização da população
    let mut populacao: Vec<Individuo> = (0..TAM_POPULACAO)
        .map(|_| Individuo::novo_aleatorio(&mut rng, alvo_bytes))
        .collect();

    let mut geracao = 0;

    loop {
        // 2. Ordena do maior fitness para o menor
        populacao.sort_by(|a, b| b.fitness.cmp(&a.fitness));

        let melhor = &populacao[0];
        println!(
            "Geração {:>3} | Fitness: {:>2}/{} | Melhor: {}",
            geracao,
            melhor.fitness,
            alvo_bytes.len(),
            melhor.texto()
        );

        // 3. Critério de parada
        if melhor.fitness == alvo_bytes.len() {
            println!("\nAlvo atingido na geração {}!", geracao);
            break;
        }

        // 4. Construção da próxima geração
        let mut nova_populacao = Vec::with_capacity(TAM_POPULACAO);

        // Elitismo: preserva os melhores indivíduos intactos
        nova_populacao.extend_from_slice(&populacao[..ELITISMO]);

        // Reprodução até completar o tamanho da população
        while nova_populacao.len() < TAM_POPULACAO {
            let pai1 = selecao_torneio(&populacao, &mut rng);
            let pai2 = selecao_torneio(&populacao, &mut rng);

            let mut filho_genes = cruzamento(pai1, pai2, &mut rng);
            mutar(&mut filho_genes, &mut rng);

            nova_populacao.push(Individuo::de_genes(filho_genes, alvo_bytes));
        }

        populacao = nova_populacao;
        geracao += 1;
    }
}