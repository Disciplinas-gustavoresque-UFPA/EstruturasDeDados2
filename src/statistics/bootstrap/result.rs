//! O que o bootstrap devolve.

/// O **intervalo de confiança percentil**: os limites que deixam de fora as
/// réplicas mais extremas, metade de cada lado.
///
/// Com confiança de 95%, o limite de baixo é o quantil 2,5% das réplicas e o
/// de cima, o quantil 97,5%: 95% das réplicas ficam entre os dois.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceInterval {
    /// O limite de baixo.
    pub lower: f64,
    /// O limite de cima.
    pub upper: f64,
    /// A confiança usada (por exemplo, 0.95), para não se perder do intervalo.
    pub confidence: f64,
}

/// O resultado do bootstrap.
///
/// Os nomes seguem a notação comum dos livros: θ̂ ("teta chapéu") é a
/// estatística calculada na amostra; θ̂*₁, ..., θ̂*_B são as **réplicas**, a
/// mesma estatística calculada em cada reamostra; θ̄* é a média das réplicas.
#[derive(Debug, Clone, PartialEq)]
pub struct BootstrapResult {
    /// θ̂: a estatística calculada nos dados originais. É a estimativa que se
    /// quer avaliar; o bootstrap não a muda.
    pub estimate: f64,
    /// O **erro padrão**: o desvio padrão das réplicas (dividindo por B − 1).
    /// Mede quanto a estimativa mudaria de uma amostra para outra.
    pub standard_error: f64,
    /// O **viés**: θ̄* − θ̂, a média das réplicas menos a estimativa. Perto de
    /// 0 quer dizer que a estimativa não tende a errar para um lado.
    pub bias: f64,
    /// O intervalo de confiança percentil.
    pub interval: ConfidenceInterval,
    /// As B réplicas, na ordem em que foram sorteadas. Servem, por exemplo,
    /// para desenhar um histograma.
    pub replicates: Vec<f64>,
}
