use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// Configuração para o algoritmo Differential Evolution (DE/rand/1/bin).
#[derive(Debug, Clone)]
pub struct DeConfig {
    /// Número de indivíduos na população (mínimo: 4).
    pub population_size: usize,
    /// Dimensão do espaço de busca.
    pub dimensions: usize,
    /// Número exato de gerações a executar.
    pub max_generations: usize,
    /// Limite inferior do domínio de busca.
    pub lower_bound: f64,
    /// Limite superior do domínio de busca.
    pub upper_bound: f64,
    /// Fator de escala de mutação (F), tipicamente em [0.4, 1.0].
    pub mutation_factor: f64,
    /// Taxa de cruzamento (CR), em [0.0, 1.0].
    pub crossover_rate: f64,
    /// Seed opcional para execução determinística.
    pub seed: Option<u64>,
}

impl Default for DeConfig {
    fn default() -> Self {
        Self {
            population_size: 50,
            dimensions: 5,
            max_generations: 500,
            lower_bound: -5.12,
            upper_bound: 5.12,
            mutation_factor: 0.8,
            crossover_rate: 0.9,
            seed: None,
        }
    }
}

/// Resultado retornado pela otimização via Differential Evolution.
#[derive(Debug, Clone)]
pub struct DeResult {
    /// Melhor vetor solução encontrado.
    pub best_position: Vec<f64>,
    /// Valor da função objetivo no melhor vetor encontrado.
    pub best_fitness: f64,
    /// Número de gerações executadas.
    pub generations: usize,
}

/// Minimiza uma função objetivo contínua utilizando Differential Evolution (DE/rand/1/bin).
///
/// # Panics
/// Entra em pânico se:
/// - `population_size < 4` (necessário para selecionar `r1`, `r2`, `r3` distintos de `i`)
/// - `dimensions == 0`
/// - `lower_bound >= upper_bound`
/// - `crossover_rate` fora de `[0.0, 1.0]`
/// - `mutation_factor <= 0.0`
pub fn optimize<F>(objective: F, config: &DeConfig) -> DeResult
where
    F: Fn(&[f64]) -> f64,
{
    assert!(
        config.population_size >= 4,
        "population_size deve ser >= 4 para mutação DE/rand/1"
    );
    assert!(config.dimensions > 0, "dimensions deve ser > 0");
    assert!(
        config.lower_bound < config.upper_bound,
        "lower_bound deve ser estritamente menor que upper_bound"
    );
    assert!(
        (0.0..=1.0).contains(&config.crossover_rate),
        "crossover_rate deve estar em [0.0, 1.0]"
    );
    assert!(
        config.mutation_factor > 0.0,
        "mutation_factor deve ser > 0.0"
    );

    let mut rng = match config.seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => StdRng::from_entropy(),
    };

    // Inicialização da população dentro de [lower_bound, upper_bound]
    let mut population: Vec<Vec<f64>> = (0..config.population_size)
        .map(|_| {
            (0..config.dimensions)
                .map(|_| rng.gen_range(config.lower_bound..=config.upper_bound))
                .collect()
        })
        .collect();

    let mut fitness: Vec<f64> = population.iter().map(|ind| objective(ind)).collect();

    let mut best_idx = find_best_index(&fitness);
    let mut trial = vec![0.0; config.dimensions];

    // Executa exatamente `max_generations` iterações (0..max_generations)
    for _ in 0..config.max_generations {
        let mut next_population = population.clone();
        let mut next_fitness = fitness.clone();

        for i in 0..config.population_size {
            let (r1, r2, r3) = select_distinct_indices(config.population_size, i, &mut rng);
            let j_rand = rng.gen_range(0..config.dimensions);

            // Mutação (DE/rand/1) + Cruzamento Binomial (bin)
            for j in 0..config.dimensions {
                if rng.gen_range(0.0..1.0) < config.crossover_rate || j == j_rand {
                    let mutant = population[r1][j]
                        + config.mutation_factor * (population[r2][j] - population[r3][j]);
                    trial[j] = mutant.clamp(config.lower_bound, config.upper_bound);
                } else {
                    trial[j] = population[i][j];
                }
            }

            // Seleção gulosa (minimização)
            let trial_fitness = objective(&trial);
            if trial_fitness <= fitness[i] {
                next_population[i].copy_from_slice(&trial);
                next_fitness[i] = trial_fitness;
            }
        }

        population = next_population;
        fitness = next_fitness;
        best_idx = find_best_index(&fitness);
    }

    DeResult {
        best_position: population[best_idx].clone(),
        best_fitness: fitness[best_idx],
        generations: config.max_generations,
    }
}

/// Seleciona três índices distintos entre si e diferentes de `exclude`.
fn select_distinct_indices<R: Rng>(
    pop_size: usize,
    exclude: usize,
    rng: &mut R,
) -> (usize, usize, usize) {
    let mut r1 = rng.gen_range(0..pop_size);
    while r1 == exclude {
        r1 = rng.gen_range(0..pop_size);
    }

    let mut r2 = rng.gen_range(0..pop_size);
    while r2 == exclude || r2 == r1 {
        r2 = rng.gen_range(0..pop_size);
    }

    let mut r3 = rng.gen_range(0..pop_size);
    while r3 == exclude || r3 == r1 || r3 == r2 {
        r3 = rng.gen_range(0..pop_size);
    }

    (r1, r2, r3)
}

fn find_best_index(fitness: &[f64]) -> usize {
    fitness
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(idx, _)| idx)
        .expect("a população nunca está vazia")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn sphere(x: &[f64]) -> f64 {
        x.iter().map(|&v| v * v).sum()
    }

    fn rastrigin(x: &[f64]) -> f64 {
        let a = 10.0;
        let n = x.len() as f64;
        a * n
            + x.iter()
                .map(|&v| v * v - a * (2.0 * PI * v).cos())
                .sum::<f64>()
    }

    #[test]
    fn test_converges_on_sphere() {
        let config = DeConfig {
            population_size: 40,
            dimensions: 5,
            max_generations: 500,
            lower_bound: -5.12,
            upper_bound: 5.12,
            mutation_factor: 0.7,
            crossover_rate: 0.9,
            seed: Some(42),
        };

        let result = optimize(sphere, &config);

        assert_eq!(result.generations, config.max_generations);
        assert_eq!(result.best_position.len(), config.dimensions);
        assert!(
            result.best_fitness < 1e-6,
            "esperado fitness < 1e-6 na Esfera, obtido {}",
            result.best_fitness
        );
    }

    #[test]
    fn test_converges_on_rastrigin() {
        let config = DeConfig {
            population_size: 60,
            dimensions: 5,
            max_generations: 1000,
            lower_bound: -5.12,
            upper_bound: 5.12,
            mutation_factor: 0.6,
            crossover_rate: 0.9,
            seed: Some(42),
        };

        let result = optimize(rastrigin, &config);

        assert_eq!(result.generations, config.max_generations);
        assert!(
            result.best_fitness < 1e-3,
            "esperado fitness < 1e-3 na Rastrigin, obtido {}",
            result.best_fitness
        );
    }

    #[test]
    fn test_respects_domain_bounds() {
        let config = DeConfig {
            population_size: 30,
            dimensions: 4,
            max_generations: 200,
            lower_bound: 2.0,
            upper_bound: 5.0,
            mutation_factor: 0.8,
            crossover_rate: 0.9,
            seed: Some(123),
        };

        // Ótimo global de x^2 está em 0.0 (fora do domínio); deve estacionar próximo ao limite 2.0
        let result = optimize(sphere, &config);

        for &coord in &result.best_position {
            assert!(
                (config.lower_bound..=config.upper_bound).contains(&coord),
                "coordenada {} fora dos limites [{}, {}]",
                coord,
                config.lower_bound,
                config.upper_bound
            );
        }
    }

    #[test]
    fn test_deterministic_with_same_seed() {
        let config = DeConfig {
            seed: Some(99),
            ..DeConfig::default()
        };

        let r1 = optimize(sphere, &config);
        let r2 = optimize(sphere, &config);

        assert_eq!(r1.best_position, r2.best_position);
        assert_eq!(r1.best_fitness, r2.best_fitness);
    }
}
