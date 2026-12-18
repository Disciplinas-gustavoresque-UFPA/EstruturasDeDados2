use rand::Rng;

/// Configuração de hiperparâmetros e domínio para o Particle Swarm Optimization (PSO).
#[derive(Debug, Clone)]
pub struct PsoConfig {
    pub dimensions: usize,
    pub num_particles: usize,
    pub max_iterations: usize,
    pub min_bound: f64,
    pub max_bound: f64,
    /// Fator de inércia (w): mantém parte da velocidade anterior.
    pub w: f64,
    /// Coeficiente cognitivo (c1): atração para o melhor pessoal (pbest).
    pub c1: f64,
    /// Coeficiente social (c2): atração para o melhor global (gbest).
    pub c2: f64,
}

impl Default for PsoConfig {
    fn default() -> Self {
        Self {
            dimensions: 5,
            num_particles: 50,
            max_iterations: 500,
            min_bound: -5.12,
            max_bound: 5.12,
            w: 0.72,
            c1: 1.49,
            c2: 1.49,
        }
    }
}

/// Resultado retornado pela otimização via PSO.
#[derive(Debug, Clone)]
pub struct PsoResult {
    pub best_position: Vec<f64>,
    pub best_value: f64,
}

struct Particle {
    position: Vec<f64>,
    velocity: Vec<f64>,
    best_position: Vec<f64>,
    best_value: f64,
}

impl Particle {
    fn new<F, R>(config: &PsoConfig, objective: &F, rng: &mut R) -> Self
    where
        F: Fn(&[f64]) -> f64,
        R: Rng,
    {
        let position: Vec<f64> = (0..config.dimensions)
            .map(|_| rng.gen_range(config.min_bound..=config.max_bound))
            .collect();

        let velocity: Vec<f64> = (0..config.dimensions)
            .map(|_| rng.gen_range(-1.0..=1.0))
            .collect();

        let initial_value = objective(&position);

        Self {
            best_position: position.clone(),
            best_value: initial_value,
            position,
            velocity,
        }
    }
}

/// Minimiza uma função objetivo utilizando PSO com o gerador de números aleatórios padrão.
pub fn optimize<F>(objective: F, config: &PsoConfig) -> PsoResult
where
    F: Fn(&[f64]) -> f64,
{
    let mut rng = rand::thread_rng();
    optimize_with_rng(objective, config, &mut rng)
}

/// Minimiza uma função objetivo utilizando PSO com um RNG customizado (útil para testes determinísticos).
pub fn optimize_with_rng<F, R>(objective: F, config: &PsoConfig, rng: &mut R) -> PsoResult
where
    F: Fn(&[f64]) -> f64,
    R: Rng,
{
    assert!(config.dimensions > 0, "dimensions deve ser maior que 0");
    assert!(
        config.num_particles > 0,
        "num_particles deve ser maior que 0"
    );
    assert!(
        config.min_bound < config.max_bound,
        "min_bound deve ser menor que max_bound"
    );

    // 1. Inicialização do enxame
    let mut swarm: Vec<Particle> = (0..config.num_particles)
        .map(|_| Particle::new(config, &objective, rng))
        .collect();

    // 2. Identificação do melhor global inicial (gbest)
    let mut gbest_position = swarm[0].best_position.clone();
    let mut gbest_value = swarm[0].best_value;

    for p in &swarm {
        if p.best_value < gbest_value {
            gbest_value = p.best_value;
            gbest_position = p.best_position.clone();
        }
    }

    // 3. Loop principal de otimização (exatamente max_iterations iterações)
    for _ in 0..config.max_iterations {
        for p in swarm.iter_mut() {
            for d in 0..config.dimensions {
                let r1: f64 = rng.gen_range(0.0..1.0);
                let r2: f64 = rng.gen_range(0.0..1.0);

                let inertia = config.w * p.velocity[d];
                let cognitive = config.c1 * r1 * (p.best_position[d] - p.position[d]);
                let social = config.c2 * r2 * (gbest_position[d] - p.position[d]);

                p.velocity[d] = inertia + cognitive + social;
                p.position[d] =
                    (p.position[d] + p.velocity[d]).clamp(config.min_bound, config.max_bound);
            }

            let current_value = objective(&p.position);

            if current_value < p.best_value {
                p.best_value = current_value;
                p.best_position = p.position.clone();

                if current_value < gbest_value {
                    gbest_value = current_value;
                    gbest_position = p.position.clone();
                }
            }
        }
    }

    PsoResult {
        best_position: gbest_position,
        best_value: gbest_value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use std::f64::consts::PI;

    fn sphere(x: &[f64]) -> f64 {
        x.iter().map(|&xi| xi * xi).sum()
    }

    fn rastrigin(x: &[f64]) -> f64 {
        let a = 10.0;
        let sum: f64 = x
            .iter()
            .map(|&xi| xi * xi - a * (2.0 * PI * xi).cos())
            .sum();
        a * (x.len() as f64) + sum
    }

    #[test]
    fn test_pso_converges_on_sphere() {
        let config = PsoConfig {
            dimensions: 3,
            num_particles: 40,
            max_iterations: 300,
            min_bound: -10.0,
            max_bound: 10.0,
            ..Default::default()
        };

        let mut rng = StdRng::seed_from_u64(42);
        let result = optimize_with_rng(sphere, &config, &mut rng);

        assert_eq!(result.best_position.len(), config.dimensions);
        assert!(
            result.best_value < 1e-6,
            "Esperado valor próximo de 0 na Esfera, obtido: {}",
            result.best_value
        );
    }

    #[test]
    fn test_pso_converges_on_rastrigin() {
        let config = PsoConfig {
            dimensions: 2,
            num_particles: 60,
            max_iterations: 500,
            min_bound: -5.12,
            max_bound: 5.12,
            ..Default::default()
        };

        let mut rng = StdRng::seed_from_u64(123);
        let result = optimize_with_rng(rastrigin, &config, &mut rng);

        assert_eq!(result.best_position.len(), config.dimensions);
        assert!(
            result.best_value < 1e-4,
            "Esperado valor próximo de 0 na Rastrigin, obtido: {}",
            result.best_value
        );
    }

    #[test]
    fn test_pso_respects_domain_bounds() {
        let config = PsoConfig {
            dimensions: 4,
            num_particles: 30,
            max_iterations: 150,
            min_bound: 2.0,
            max_bound: 5.0,
            ..Default::default()
        };

        // Função linear cujo mínimo irrestrito seria -infinito, forçando partículas contra min_bound
        let linear = |x: &[f64]| x.iter().sum::<f64>();

        let mut rng = StdRng::seed_from_u64(7);
        let result = optimize_with_rng(linear, &config, &mut rng);

        for &coord in &result.best_position {
            assert!(
                (config.min_bound..=config.max_bound).contains(&coord),
                "Coordenada {} fora dos limites [{}, {}]",
                coord,
                config.min_bound,
                config.max_bound
            );
        }
    }
}
