use rand::Rng;

/// Configurações do algoritmo ACO (Ant Colony Optimization — Ant System).
#[derive(Debug, Clone)]
pub struct AcoConfig {
    /// Número de formigas por iteração.
    pub num_ants: usize,
    /// Número máximo de iterações.
    pub max_iterations: usize,
    /// Peso da trilha de feromônio ($\alpha \ge 0$).
    pub alpha: f64,
    /// Peso da informação heurística / visibilidade ($\beta \ge 0$).
    pub beta: f64,
    /// Taxa de evaporação do feromônio ($\rho \in (0, 1)$).
    pub evaporation_rate: f64,
    /// Constante de deposição de feromônio ($Q > 0$).
    pub q: f64,
    /// Nível inicial de feromônio nas arestas ($\tau_0 > 0$).
    pub initial_pheromone: f64,
}

/// Resultado retornado pela otimização via ACO.
#[derive(Debug, Clone)]
pub struct AcoResult {
    /// Melhor rota encontrada (permutação de `0..n`).
    pub best_tour: Vec<usize>,
    /// Custo total da melhor rota (incluindo o retorno à cidade inicial).
    pub best_cost: f64,
    /// Quantidade de iterações executadas.
    pub iterations: usize,
}

/// Minimiza o custo de um ciclo hamiltoniano (TSP) dada uma matriz de distâncias `n x n`,
/// usando o gerador padrão (`rand::thread_rng`).
pub fn optimize(distances: &[Vec<f64>], config: &AcoConfig) -> AcoResult {
    let mut rng = rand::thread_rng();
    optimize_with_rng(distances, config, &mut rng)
}

/// Minimiza o custo de um ciclo hamiltoniano (TSP) com um `Rng` customizado
/// (útil para determinismo em testes).
pub fn optimize_with_rng<R: Rng>(
    distances: &[Vec<f64>],
    config: &AcoConfig,
    rng: &mut R,
) -> AcoResult {
    validate_inputs(distances, config);

    let n = distances.len();
    if n == 1 {
        return AcoResult {
            best_tour: vec![0],
            best_cost: 0.0,
            iterations: 0,
        };
    }

    // Matriz de visibilidade (heurística): eta[i][j] = 1 / d[i][j]
    let mut heuristic = vec![0.0; n * n];
    for (i, row) in distances.iter().enumerate() {
        for (j, &dist) in row.iter().enumerate() {
            if i != j {
                heuristic[i * n + j] = 1.0 / dist.max(1e-12);
            }
        }
    }

    // Matriz de feromônios inicializada com tau_0
    let mut pheromones = vec![config.initial_pheromone; n * n];

    let mut best_tour: Vec<usize> = Vec::new();
    let mut best_cost = f64::INFINITY;

    for _ in 0..config.max_iterations {
        let mut ant_tours: Vec<(Vec<usize>, f64)> = Vec::with_capacity(config.num_ants);

        // 1. Construção das soluções por cada formiga
        for _ in 0..config.num_ants {
            let start = rng.gen_range(0..n);
            let tour = construct_tour(start, n, &pheromones, &heuristic, config, rng);
            let cost = tour_cost(&tour, distances);

            if cost < best_cost {
                best_cost = cost;
                best_tour.clone_from(&tour);
            }

            ant_tours.push((tour, cost));
        }

        // 2. Evaporação global dos feromônios
        let retention = 1.0 - config.evaporation_rate;
        for tau in &mut pheromones {
            *tau = (*tau * retention).max(1e-12);
        }

        // 3. Deposição de feromônios proporcional à qualidade de cada rota
        for (tour, cost) in &ant_tours {
            let deposit = config.q / cost.max(1e-12);
            for window in tour.windows(2) {
                pheromones[window[0] * n + window[1]] += deposit;
            }
            let last = tour[n - 1];
            let first = tour[0];
            pheromones[last * n + first] += deposit;
        }
    }

    AcoResult {
        best_tour,
        best_cost,
        iterations: config.max_iterations,
    }
}

fn construct_tour<R: Rng>(
    start: usize,
    n: usize,
    pheromones: &[f64],
    heuristic: &[f64],
    config: &AcoConfig,
    rng: &mut R,
) -> Vec<usize> {
    let mut tour = Vec::with_capacity(n);
    let mut visited = vec![false; n];
    let mut current = start;

    tour.push(current);
    visited[current] = true;

    for _ in 1..n {
        let next = select_next_city(current, n, &visited, pheromones, heuristic, config, rng);
        tour.push(next);
        visited[next] = true;
        current = next;
    }

    tour
}

fn select_next_city<R: Rng>(
    current: usize,
    n: usize,
    visited: &[bool],
    pheromones: &[f64],
    heuristic: &[f64],
    config: &AcoConfig,
    rng: &mut R,
) -> usize {
    let mut weights = Vec::with_capacity(n);
    let mut total_weight = 0.0;

    for (next, &is_visited) in visited.iter().enumerate() {
        if !is_visited {
            let idx = current * n + next;
            let desirability =
                pheromones[idx].powf(config.alpha) * heuristic[idx].powf(config.beta);
            weights.push((next, desirability));
            total_weight += desirability;
        }
    }

    // Fallback uniforme caso todas as desejabilidades sofram underflow
    if total_weight <= 0.0 || !total_weight.is_finite() {
        let pick = rng.gen_range(0..weights.len());
        return weights[pick].0;
    }

    let mut threshold = rng.gen_range(0.0..total_weight);
    for &(city, weight) in &weights {
        threshold -= weight;
        if threshold <= 0.0 {
            return city;
        }
    }

    weights
        .last()
        .expect("deve existir ao menos uma cidade não visitada")
        .0
}

fn tour_cost(tour: &[usize], distances: &[Vec<f64>]) -> f64 {
    let mut cost = 0.0;
    for window in tour.windows(2) {
        cost += distances[window[0]][window[1]];
    }
    if let (Some(&last), Some(&first)) = (tour.last(), tour.first()) {
        cost += distances[last][first];
    }
    cost
}

fn validate_inputs(distances: &[Vec<f64>], config: &AcoConfig) {
    assert!(
        !distances.is_empty(),
        "a matriz de distâncias não pode ser vazia"
    );
    let n = distances.len();
    for (i, row) in distances.iter().enumerate() {
        assert_eq!(
            row.len(),
            n,
            "a matriz de distâncias deve ser quadrada (linha {i} tem tamanho {})",
            row.len()
        );
        assert!(
            row.iter().all(|&d| d >= 0.0 && d.is_finite()),
            "todas as distâncias devem ser finitas e não negativas"
        );
    }

    assert!(config.num_ants > 0, "num_ants deve ser maior que zero");
    assert!(
        config.max_iterations > 0,
        "max_iterations deve ser maior que zero"
    );
    assert!(
        config.alpha >= 0.0 && config.alpha.is_finite(),
        "alpha deve ser finito e não negativo"
    );
    assert!(
        config.beta >= 0.0 && config.beta.is_finite(),
        "beta deve ser finito e não negativo"
    );
    assert!(
        config.evaporation_rate > 0.0 && config.evaporation_rate < 1.0,
        "evaporation_rate deve estar em (0, 1)"
    );
    assert!(
        config.q > 0.0 && config.q.is_finite(),
        "q deve ser positivo e finito"
    );
    assert!(
        config.initial_pheromone > 0.0 && config.initial_pheromone.is_finite(),
        "initial_pheromone deve ser positivo e finito"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use std::f64::consts::PI;

    fn euclidean_distance_matrix(coords: &[(f64, f64)]) -> Vec<Vec<f64>> {
        coords
            .iter()
            .map(|&(x1, y1)| {
                coords
                    .iter()
                    .map(|&(x2, y2)| ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt())
                    .collect()
            })
            .collect()
    }

    fn assert_valid_tour(tour: &[usize], n: usize) {
        assert_eq!(tour.len(), n, "a rota deve conter exatamente {n} cidades");
        let mut seen = vec![false; n];
        for &city in tour {
            assert!(city < n, "índice de cidade fora do intervalo: {city}");
            assert!(!seen[city], "cidade {city} visitada mais de uma vez");
            seen[city] = true;
        }
    }

    #[test]
    fn test_aco_square_tsp_convergence() {
        // 4 cidades formando um quadrado unitário: ciclo ótimo tem custo exato 4.0
        let coords = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let distances = euclidean_distance_matrix(&coords);

        let config = AcoConfig {
            num_ants: 10,
            max_iterations: 50,
            alpha: 1.0,
            beta: 2.0,
            evaporation_rate: 0.5,
            q: 10.0,
            initial_pheromone: 1.0,
        };

        let mut rng = StdRng::seed_from_u64(42);
        let result = optimize_with_rng(&distances, &config, &mut rng);

        assert_eq!(result.iterations, config.max_iterations);
        assert_valid_tour(&result.best_tour, coords.len());
        assert!(
            (result.best_cost - 4.0).abs() < 1e-9,
            "Esperado custo ótimo 4.0, obtido {}",
            result.best_cost
        );
    }

    #[test]
    fn test_aco_circle_tsp_convergence() {
        // 8 cidades igualmente espaçadas em um círculo de raio 10
        let n = 8;
        let radius = 10.0;
        let coords: Vec<(f64, f64)> = (0..n)
            .map(|i| {
                let angle = 2.0 * PI * (i as f64) / (n as f64);
                (radius * angle.cos(), radius * angle.sin())
            })
            .collect();
        let distances = euclidean_distance_matrix(&coords);

        // Perímetro do octógono regular inscrito
        let optimal_cost = (n as f64) * 2.0 * radius * (PI / (n as f64)).sin();

        let config = AcoConfig {
            num_ants: 20,
            max_iterations: 150,
            alpha: 1.0,
            beta: 3.0,
            evaporation_rate: 0.5,
            q: 100.0,
            initial_pheromone: 1.0,
        };

        let mut rng = StdRng::seed_from_u64(42);
        let result = optimize_with_rng(&distances, &config, &mut rng);

        assert_eq!(result.iterations, config.max_iterations);
        assert_valid_tour(&result.best_tour, n);
        assert!(
            (result.best_cost - optimal_cost).abs() < 1e-6,
            "Esperado custo próximo de {optimal_cost:.6}, obtido {:.6}",
            result.best_cost
        );
    }

    #[test]
    fn test_aco_deterministic_with_seed() {
        let coords = [
            (0.0, 0.0),
            (2.0, 3.0),
            (5.0, 1.0),
            (6.0, 4.0),
            (3.0, 7.0),
            (1.0, 5.0),
        ];
        let distances = euclidean_distance_matrix(&coords);

        let config = AcoConfig {
            num_ants: 15,
            max_iterations: 60,
            alpha: 1.0,
            beta: 2.0,
            evaporation_rate: 0.4,
            q: 50.0,
            initial_pheromone: 1.0,
        };

        let mut rng1 = StdRng::seed_from_u64(12345);
        let mut rng2 = StdRng::seed_from_u64(12345);

        let r1 = optimize_with_rng(&distances, &config, &mut rng1);
        let r2 = optimize_with_rng(&distances, &config, &mut rng2);

        assert_eq!(r1.best_cost, r2.best_cost);
        assert_eq!(r1.best_tour, r2.best_tour);
    }
}
