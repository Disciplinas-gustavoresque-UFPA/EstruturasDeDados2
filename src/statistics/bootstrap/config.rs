//! As escolhas de quem roda o bootstrap: quantas reamostras, qual confiança
//! e qual semente.

/// As três escolhas do bootstrap.
///
/// Na maioria dos casos basta o padrão, `BootstrapConfig::default()`:
/// 2000 reamostras, confiança de 95% e semente 2026. Para mudar só uma das
/// escolhas, escreva a que muda e complete com `..Default::default()`
/// ("o resto, como no padrão"):
///
/// ```text
/// let config = BootstrapConfig { resamples: 5000, ..Default::default() };
/// ```
// `#[derive(...)]` pede ao Rust para gerar sozinho três habilidades simples:
// mostrar a configuração ao depurar (Debug), copiá-la (Clone) e comparar duas
// configurações com `==` (PartialEq).
#[derive(Debug, Clone, PartialEq)]
pub struct BootstrapConfig {
    /// Quantas reamostras sortear, o **B** das fórmulas. Precisa ser pelo
    /// menos 2, porque o erro padrão divide por B − 1. Para um intervalo de
    /// confiança, use 1000 ou mais: os limites do intervalo dependem das
    /// réplicas mais extremas, que são poucas.
    pub resamples: usize,
    /// O nível de confiança do intervalo, entre 0 e 1, sem os extremos
    /// (0.95 quer dizer 95%).
    pub confidence: f64,
    /// A **semente** dos sorteios. Com a mesma semente, os mesmos dados e a
    /// mesma estatística, o resultado é sempre o mesmo, em qualquer
    /// computador. Com outra semente, os sorteios mudam e os números
    /// variam um pouco (quanto mais reamostras, menos variam).
    pub seed: u64,
}

// `impl Default for BootstrapConfig` "ensina" ao tipo qual é o seu valor
// padrão. É o que `BootstrapConfig::default()` devolve.
impl Default for BootstrapConfig {
    fn default() -> Self {
        BootstrapConfig {
            resamples: 2000,
            confidence: 0.95,
            seed: 2026,
        }
    }
}
