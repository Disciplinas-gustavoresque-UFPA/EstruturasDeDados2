use rand::Rng;
use std::f64::consts::PI;

/// Configurações do algoritmo CMA-ES (Covariance Matrix Adaptation Evolution Strategy).
#[derive(Debug, Clone)]
pub struct CmaEsConfig {
    /// Dimensão do espaço de busca.
    pub dimensions: usize,
    /// Limites do domínio `(min, max)` aplicados a todas as dimensões.
    pub bounds: (f64, f64),
    /// Número máximo de gerações (iterações).
    pub max_iterations: usize,
    /// Desvio padrão inicial (step-size $\sigma_0 > 0$).
    pub sigma: f64,
    /// Tamanho da população ($\lambda$). Se `None`, usa $4 + \lfloor 3 \ln(n) \rfloor$.
    pub population_size: Option<usize>,
    /// Média inicial $m_0$. Se `None`, sorteia uniformemente dentro de `bounds`.
    pub initial_mean: Option<Vec<f64>>,
}

/// Resultado retornado pela otimização via CMA-ES.
#[derive(Debug, Clone)]
pub struct CmaEsResult {
    /// Melhor vetor de decisão encontrado dentro de `bounds`.
    pub best_position: Vec<f64>,
    /// Valor da função objetivo em `best_position`.
    pub best_fitness: f64,
    /// Quantidade de gerações executadas.
    pub iterations: usize,
}

/// Minimiza `objective` usando CMA-ES com o gerador padrão (`rand::thread_rng`).
pub fn optimize<F>(config: &CmaEsConfig, objective: F) -> CmaEsResult
where
    F: Fn(&[f64]) -> f64,
{
    let mut rng = rand::thread_rng();
    optimize_with_rng(config, objective, &mut rng)
}

/// Minimiza `objective` usando CMA-ES com um `Rng` customizado (útil para determinismo em testes).
pub fn optimize_with_rng<F, R>(config: &CmaEsConfig, objective: F, rng: &mut R) -> CmaEsResult
where
    F: Fn(&[f64]) -> f64,
    R: Rng,
{
    validate_config(config);

    let n = config.dimensions;
    let (min_bound, max_bound) = config.bounds;
    let n_f = n as f64;

    // Tamanho da população (lambda) e quantidade de pais (mu)
    let lambda = config
        .population_size
        .unwrap_or_else(|| (4.0 + (3.0 * n_f.ln()).floor()).max(4.0) as usize);
    let mu = lambda / 2;

    // Pesos de recombinação logarítmicos normalizados
    let raw_weights: Vec<f64> = (0..mu)
        .map(|i| ((mu as f64) + 0.5).ln() - ((i + 1) as f64).ln())
        .collect();
    let weight_sum: f64 = raw_weights.iter().sum();
    let weights: Vec<f64> = raw_weights.into_iter().map(|w| w / weight_sum).collect();
    let mu_eff = 1.0 / weights.iter().map(|w| w * w).sum::<f64>();

    // Parâmetros de adaptação do step-size (CSA)
    let c_sigma = (mu_eff + 2.0) / (n_f + mu_eff + 5.0);
    let d_sigma = 1.0 + 2.0 * (((mu_eff - 1.0) / (n_f + 1.0)).sqrt() - 1.0).max(0.0) + c_sigma;
    let chi_n = n_f.sqrt() * (1.0 - 1.0 / (4.0 * n_f) + 1.0 / (21.0 * n_f * n_f));

    // Parâmetros de adaptação da matriz de covariância (rank-one e rank-mu)
    let c_c = (4.0 + mu_eff / n_f) / (n_f + 4.0 + 2.0 * mu_eff / n_f);
    let c_1 = 2.0 / ((n_f + 1.3).powi(2) + mu_eff);
    let c_mu =
        (1.0 - c_1).min(2.0 * (mu_eff - 2.0 + 1.0 / mu_eff) / ((n_f + 2.0).powi(2) + mu_eff));

    // Estado inicial da distribuição
    let mut mean = match &config.initial_mean {
        Some(m) => m.clone(),
        None => (0..n)
            .map(|_| rng.gen_range(min_bound..=max_bound))
            .collect(),
    };
    let mut sigma = config.sigma;
    let mut p_sigma = vec![0.0; n];
    let mut p_c = vec![0.0; n];

    // Matriz de covariância C = I, autovetores B = I e raiz dos autovalores D = 1
    let mut cov = identity_matrix(n);
    let mut b_mat = identity_matrix(n);
    let mut d_vec = vec![1.0; n];

    let mut best_position = mean.clone();
    let mut best_fitness = objective(&best_position);

    let mut evals: usize = 0;
    let mut last_eigen_eval: usize = 0;
    let eigen_update_interval = ((lambda as f64) / ((c_1 + c_mu) * n_f * 10.0)).max(1.0);

    for generation in 0..config.max_iterations {
        // 1. Amostragem da população: x_k = clamp(m + sigma * B * D * z_k)
        let mut population: Vec<(Vec<f64>, f64)> = Vec::with_capacity(lambda);
        for _ in 0..lambda {
            let z: Vec<f64> = (0..n).map(|_| sample_standard_normal(rng)).collect();
            let dz: Vec<f64> = (0..n).map(|j| d_vec[j] * z[j]).collect();

            let mut x = vec![0.0; n];
            for i in 0..n {
                let mut y_i = 0.0;
                for j in 0..n {
                    y_i += b_mat[i * n + j] * dz[j];
                }
                x[i] = (mean[i] + sigma * y_i).clamp(min_bound, max_bound);
            }

            let fitness = objective(&x);
            evals += 1;
            population.push((x, fitness));
        }

        // 2. Ordenação por fitness crescente e atualização do melhor global
        population.sort_by(|a, b| a.1.total_cmp(&b.1));
        if population[0].1 < best_fitness {
            best_fitness = population[0].1;
            best_position.clone_from(&population[0].0);
        }

        // 3. Recombinação ponderada da nova média
        let old_mean = mean.clone();
        mean.fill(0.0);
        for (w, (x, _)) in weights.iter().zip(population.iter().take(mu)) {
            for (m_i, &x_i) in mean.iter_mut().zip(x.iter()) {
                *m_i += w * x_i;
            }
        }

        let inv_sigma = 1.0 / sigma;
        let y_w: Vec<f64> = mean
            .iter()
            .zip(old_mean.iter())
            .map(|(&m_new, &m_old)| (m_new - m_old) * inv_sigma)
            .collect();

        // 4. Atualização do caminho de evolução isotrópico p_sigma via C^(-1/2) * y_w
        let mut bt_yw = vec![0.0; n];
        for j in 0..n {
            let mut sum = 0.0;
            for i in 0..n {
                sum += b_mat[i * n + j] * y_w[i];
            }
            bt_yw[j] = sum / d_vec[j];
        }

        let mut c_inv_sqrt_yw = vec![0.0; n];
        for i in 0..n {
            let mut sum = 0.0;
            for j in 0..n {
                sum += b_mat[i * n + j] * bt_yw[j];
            }
            c_inv_sqrt_yw[i] = sum;
        }

        let ps_coeff = (c_sigma * (2.0 - c_sigma) * mu_eff).sqrt();
        for i in 0..n {
            p_sigma[i] = (1.0 - c_sigma) * p_sigma[i] + ps_coeff * c_inv_sqrt_yw[i];
        }

        // 5. Indicador de Heaviside h_sigma e atualização do caminho anisotrópico p_c
        let ps_norm = p_sigma.iter().map(|v| v * v).sum::<f64>().sqrt();
        let norm_factor = (1.0 - (1.0 - c_sigma).powf(2.0 * (generation + 1) as f64))
            .max(1e-20)
            .sqrt();
        let h_sigma = if ps_norm / norm_factor < (1.4 + 2.0 / (n_f + 1.0)) * chi_n {
            1.0
        } else {
            0.0
        };
        let delta_h_sigma = (1.0 - h_sigma) * c_c * (2.0 - c_c);

        let pc_coeff = h_sigma * (c_c * (2.0 - c_c) * mu_eff).sqrt();
        for i in 0..n {
            p_c[i] = (1.0 - c_c) * p_c[i] + pc_coeff * y_w[i];
        }

        // 6. Adaptação da matriz de covariância C (rank-one + rank-mu)
        let y_parents: Vec<Vec<f64>> = population
            .iter()
            .take(mu)
            .map(|(x, _)| {
                x.iter()
                    .zip(old_mean.iter())
                    .map(|(&x_i, &m_old)| (x_i - m_old) * inv_sigma)
                    .collect()
            })
            .collect();

        let decay = 1.0 - c_1 - c_mu + c_1 * delta_h_sigma;
        for i in 0..n {
            for j in i..n {
                let rank_one = p_c[i] * p_c[j];
                let mut rank_mu = 0.0;
                for (w, y_k) in weights.iter().zip(y_parents.iter()) {
                    rank_mu += w * y_k[i] * y_k[j];
                }
                let updated = decay * cov[i * n + j] + c_1 * rank_one + c_mu * rank_mu;
                cov[i * n + j] = updated;
                cov[j * n + i] = updated;
            }
        }

        // 7. Adaptação do step-size sigma
        sigma *= ((c_sigma / d_sigma) * (ps_norm / chi_n - 1.0)).exp();
        sigma = sigma.clamp(1e-12, (max_bound - min_bound).max(1.0) * 1e3);

        // 8. Atualização da autodecomposição C = B * D^2 * B^T
        if (evals - last_eigen_eval) as f64 >= eigen_update_interval {
            last_eigen_eval = evals;
            let (eigenvectors, eigenvalues) = jacobi_eigen_symmetric(&cov, n);
            b_mat = eigenvectors;
            d_vec = eigenvalues
                .into_iter()
                .map(|val| val.max(1e-20).sqrt())
                .collect();
        }
    }

    CmaEsResult {
        best_position,
        best_fitness,
        iterations: config.max_iterations,
    }
}

fn validate_config(config: &CmaEsConfig) {
    assert!(config.dimensions > 0, "dimensions deve ser maior que zero");
    assert!(
        config.max_iterations > 0,
        "max_iterations deve ser maior que zero"
    );
    assert!(
        config.bounds.0 < config.bounds.1,
        "bounds.0 deve ser estritamente menor que bounds.1"
    );
    assert!(
        config.sigma > 0.0 && config.sigma.is_finite(),
        "sigma deve ser positivo e finito"
    );
    if let Some(pop_size) = config.population_size {
        assert!(pop_size >= 4, "population_size deve ser pelo menos 4");
    }
    if let Some(ref mean) = config.initial_mean {
        assert_eq!(
            mean.len(),
            config.dimensions,
            "initial_mean deve ter tamanho igual a dimensions"
        );
        assert!(
            mean.iter()
                .all(|&v| v >= config.bounds.0 && v <= config.bounds.1),
            "todos os elementos de initial_mean devem estar dentro de bounds"
        );
    }
}

fn identity_matrix(n: usize) -> Vec<f64> {
    let mut mat = vec![0.0; n * n];
    for i in 0..n {
        mat[i * n + i] = 1.0;
    }
    mat
}

/// Amostra da distribuição normal padrão $\mathcal{N}(0, 1)$ via transformação de Box-Muller.
fn sample_standard_normal<R: Rng>(rng: &mut R) -> f64 {
    let u1 = rng.gen_range(f64::EPSILON..1.0);
    let u2 = rng.gen_range(0.0..1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
}

/// Autodecomposição de Jacobi para matrizes simétricas $n \times n$.
/// Retorna `(B, eigenvalues)`, onde as colunas de `B` são os autovetores ortonormais.
fn jacobi_eigen_symmetric(matrix: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut a = matrix.to_vec();
    let mut v = identity_matrix(n);
    let max_rotations = 50 * n * n;

    for _ in 0..max_rotations {
        // Localiza o maior elemento fora da diagonal principal
        let mut p = 0;
        let mut q = 0;
        let mut max_off_diag = 0.0;

        for i in 0..n {
            for j in (i + 1)..n {
                let val = a[i * n + j].abs();
                if val > max_off_diag {
                    max_off_diag = val;
                    p = i;
                    q = j;
                }
            }
        }

        if max_off_diag < 1e-12 {
            break;
        }

        let a_pp = a[p * n + p];
        let a_qq = a[q * n + q];
        let a_pq = a[p * n + q];

        let tau = (a_qq - a_pp) / (2.0 * a_pq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        // Aplica a rotação de Givens em A = J^T * A * J
        for k in 0..n {
            if k != p && k != q {
                let a_kp = a[k * n + p];
                let a_kq = a[k * n + q];
                let new_kp = c * a_kp - s * a_kq;
                let new_kq = s * a_kp + c * a_kq;
                a[k * n + p] = new_kp;
                a[p * n + k] = new_kp;
                a[k * n + q] = new_kq;
                a[q * n + k] = new_kq;
            }
        }

        a[p * n + p] = c * c * a_pp - 2.0 * s * c * a_pq + s * s * a_qq;
        a[q * n + q] = s * s * a_pp + 2.0 * s * c * a_pq + c * c * a_qq;
        a[p * n + q] = 0.0;
        a[q * n + p] = 0.0;

        // Acumula os autovetores em V = V * J
        for k in 0..n {
            let v_kp = v[k * n + p];
            let v_kq = v[k * n + q];
            v[k * n + p] = c * v_kp - s * v_kq;
            v[k * n + q] = s * v_kp + c * v_kq;
        }
    }

    let eigenvalues: Vec<f64> = (0..n).map(|i| a[i * n + i]).collect();
    (v, eigenvalues)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn sphere(x: &[f64]) -> f64 {
        x.iter().map(|v| v * v).sum()
    }

    fn rastrigin(x: &[f64]) -> f64 {
        let a = 10.0;
        a * (x.len() as f64)
            + x.iter()
                .map(|&v| v * v - a * (2.0 * PI * v).cos())
                .sum::<f64>()
    }

    #[test]
    fn test_cma_es_sphere_convergence() {
        let config = CmaEsConfig {
            dimensions: 5,
            bounds: (-5.12, 5.12),
            max_iterations: 200,
            sigma: 2.0,
            population_size: None,
            initial_mean: Some(vec![3.0; 5]),
        };

        let mut rng = StdRng::seed_from_u64(42);
        let result = optimize_with_rng(&config, sphere, &mut rng);

        assert_eq!(result.iterations, config.max_iterations);
        assert!(
            result.best_fitness < 1e-6,
            "Esperado fitness < 1e-6 na Esfera, obtido {}",
            result.best_fitness
        );
        assert!(
            result
                .best_position
                .iter()
                .all(|&v| v >= config.bounds.0 && v <= config.bounds.1)
        );
    }

    #[test]
    fn test_cma_es_rastrigin_convergence() {
        let config = CmaEsConfig {
            dimensions: 3,
            bounds: (-5.12, 5.12),
            max_iterations: 300,
            sigma: 3.0,
            population_size: Some(120),
            initial_mean: Some(vec![2.5, -2.5, 2.5]),
        };

        let mut rng = StdRng::seed_from_u64(42);
        let result = optimize_with_rng(&config, rastrigin, &mut rng);

        assert_eq!(result.iterations, config.max_iterations);
        assert!(
            result.best_fitness < 1e-2,
            "Esperado fitness < 1e-2 na Rastrigin, obtido {}",
            result.best_fitness
        );
        assert!(
            result
                .best_position
                .iter()
                .all(|&v| v >= config.bounds.0 && v <= config.bounds.1)
        );
    }

    #[test]
    fn test_cma_es_respects_bounds() {
        let config = CmaEsConfig {
            dimensions: 4,
            bounds: (1.0, 5.0),
            max_iterations: 150,
            sigma: 1.0,
            population_size: None,
            initial_mean: Some(vec![3.5; 4]),
        };

        // Ótimo irrestrito estaria em -inf; com restrição, deve convergir para 1.0 em todas as dimensões
        let mut rng = StdRng::seed_from_u64(99);
        let result = optimize_with_rng(&config, |x| x.iter().sum::<f64>(), &mut rng);

        assert!(
            result
                .best_position
                .iter()
                .all(|&v| v >= config.bounds.0 && v <= config.bounds.1)
        );
        assert!(
            (result.best_fitness - 4.0).abs() < 1e-3,
            "Esperado fitness próximo de 4.0 na fronteira, obtido {}",
            result.best_fitness
        );
    }

    #[test]
    fn test_cma_es_deterministic_with_seed() {
        let config = CmaEsConfig {
            dimensions: 3,
            bounds: (-5.0, 5.0),
            max_iterations: 80,
            sigma: 1.5,
            population_size: None,
            initial_mean: None,
        };

        let mut rng1 = StdRng::seed_from_u64(12345);
        let mut rng2 = StdRng::seed_from_u64(12345);

        let r1 = optimize_with_rng(&config, sphere, &mut rng1);
        let r2 = optimize_with_rng(&config, sphere, &mut rng2);

        assert_eq!(r1.best_fitness, r2.best_fitness);
        assert_eq!(r1.best_position, r2.best_position);
    }
}


