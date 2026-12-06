use crate::graph_algorithms::error::SearchError;
use crate::graph_algorithms::result::SearchPath;
use crate::graph_core::EdgeId;

/// Parametros de configuracao do algoritmo Ant Colony Optimization (ACO).
#[derive(Debug, Clone, PartialEq)]
pub struct AcoConfig {
    /// Numero de formigas lancadas por iteracao.
    pub num_ants: usize,
    /// Numero maximo de iteracoes da colonia.
    pub iterations: usize,
    /// Influencia do feromonio na escolha de arestas (alpha >= 0).
    pub alpha: f64,
    /// Influencia da heuristica 1/custo na escolha de arestas (beta >= 0).
    pub beta: f64,
    /// Taxa de evaporacao de feromonio a cada iteracao (0 < rho < 1).
    pub evaporation_rate: f64,
    /// Constante de deposito de feromonio Q (> 0).
    pub q: f64,
    /// Nivel inicial de feromonio em cada aresta (> 0).
    pub initial_pheromone: f64,
    /// Limite minimo de feromonio para evitar estagnacao numerica (> 0).
    pub min_pheromone: f64,
    /// Seed opcional para execucao deterministica.
    pub seed: Option<u64>,
}

impl Default for AcoConfig {
    fn default() -> Self {
        Self {
            num_ants: 20,
            iterations: 100,
            alpha: 1.0,
            beta: 2.0,
            evaporation_rate: 0.5,
            q: 100.0,
            initial_pheromone: 1.0,
            min_pheromone: 1e-6,
            seed: None,
        }
    }
}

impl AcoConfig {
    /// Valida todos os parametros da configuracao.
    pub fn validate(&self) -> Result<(), SearchError> {
        if self.num_ants == 0 {
            return Err(SearchError::InvalidParameter(
                "num_ants deve ser maior que zero",
            ));
        }
        if self.iterations == 0 {
            return Err(SearchError::InvalidParameter(
                "iterations deve ser maior que zero",
            ));
        }
        if !self.alpha.is_finite() || self.alpha < 0.0 {
            return Err(SearchError::InvalidParameter(
                "alpha deve ser finito e nao negativo",
            ));
        }
        if !self.beta.is_finite() || self.beta < 0.0 {
            return Err(SearchError::InvalidParameter(
                "beta deve ser finito e nao negativo",
            ));
        }
        if !self.evaporation_rate.is_finite()
            || self.evaporation_rate <= 0.0
            || self.evaporation_rate >= 1.0
        {
            return Err(SearchError::InvalidParameter(
                "evaporation_rate deve estar no intervalo (0.0, 1.0)",
            ));
        }
        if !self.q.is_finite() || self.q <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "q deve ser finito e maior que zero",
            ));
        }
        if !self.initial_pheromone.is_finite() || self.initial_pheromone <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "initial_pheromone deve ser finito e maior que zero",
            ));
        }
        if !self.min_pheromone.is_finite() || self.min_pheromone <= 0.0 {
            return Err(SearchError::InvalidParameter(
                "min_pheromone deve ser finito e maior que zero",
            ));
        }
        Ok(())
    }
}

/// Resultado completo da execucao do ACO.
#[derive(Debug, Clone)]
pub struct AcoResult {
    best_path: Option<SearchPath>,
    pheromones: Vec<f64>,
    iterations_run: usize,
    best_cost_history: Vec<Option<f64>>,
}

impl AcoResult {
    /// Retorna o melhor caminho encontrado pela colonia, se o destino foi alcancado.
    #[inline]
    #[must_use]
    pub fn best_path(&self) -> Option<&SearchPath> {
        self.best_path.as_ref()
    }

    /// Consome o resultado retornando o melhor caminho encontrado.
    #[inline]
    #[must_use]
    pub fn into_best_path(self) -> Option<SearchPath> {
        self.best_path
    }

    /// Retorna o vetor final de feromonios indexado por `EdgeId::index()`.
    #[inline]
    #[must_use]
    pub fn pheromones(&self) -> &[f64] {
        &self.pheromones
    }

    /// Retorna o nivel final de feromonio da aresta `edge`, se valida.
    #[inline]
    #[must_use]
    pub fn pheromone(&self, edge: EdgeId) -> Option<f64> {
        self.pheromones.get(edge.index()).copied()
    }

    /// Retorna quantas iteracoes foram executadas.
    #[inline]
    #[must_use]
    pub fn iterations_run(&self) -> usize {
        self.iterations_run
    }

    /// Retorna o historico do melhor custo acumulado ao fim de cada iteracao.
    #[inline]
    #[must_use]
    pub fn best_cost_history(&self) -> &[Option<f64>] {
        &self.best_cost_history
    }
}
