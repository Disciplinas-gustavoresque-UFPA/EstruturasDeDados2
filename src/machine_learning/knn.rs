use std::fmt;

/// Erro na preparação de um classificador k-NN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnnError {
    EmptyTrainingSet,
    EmptyFeatures,
    InvalidK { k: usize, sample_count: usize },
    DimensionMismatch { expected: usize, actual: usize },
    NonFiniteFeature,
    NonFiniteDistance,
}

impl fmt::Display for KnnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTrainingSet => write!(formatter, "o conjunto de treino está vazio"),
            Self::EmptyFeatures => {
                write!(formatter, "os exemplos precisam ter ao menos um atributo")
            }
            Self::InvalidK { k, sample_count } => {
                write!(
                    formatter,
                    "k deve estar entre 1 e {sample_count}, mas foi {k}"
                )
            }
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    formatter,
                    "esperados {expected} atributos, mas foram recebidos {actual}"
                )
            }
            Self::NonFiniteFeature => write!(formatter, "todos os atributos precisam ser finitos"),
            Self::NonFiniteDistance => write!(
                formatter,
                "a distância ao quadrado excedeu o intervalo de f64"
            ),
        }
    }
}

impl std::error::Error for KnnError {}

/// Classificador binário que armazena os exemplos de treino e o número de vizinhos.
#[derive(Debug)]
pub struct KnnClassifier {
    samples: Vec<(Vec<f64>, bool)>,
    k: usize,
}

impl KnnClassifier {

    pub fn new(samples: Vec<(Vec<f64>, bool)>, k: usize) -> Result<Self, KnnError> {
        let (first_features, _) = samples.first().ok_or(KnnError::EmptyTrainingSet)?;
        let dimensions = first_features.len();
        if dimensions == 0 {
            return Err(KnnError::EmptyFeatures);
        }
        if !(1..=samples.len()).contains(&k) {
            return Err(KnnError::InvalidK {
                k,
                sample_count: samples.len(),
            });
        }

        for (features, _) in &samples {
            if features.len() != dimensions {
                return Err(KnnError::DimensionMismatch {
                    expected: dimensions,
                    actual: features.len(),
                });
            }
            if features.iter().any(|value| !value.is_finite()) {
                return Err(KnnError::NonFiniteFeature);
            }
        }

        Ok(Self { samples, k })
    }

    pub fn nearest_neighbors(&self, query: &[f64]) -> Result<Vec<usize>, KnnError> {
        let expected = self.samples[0].0.len();
        if query.len() != expected {
            return Err(KnnError::DimensionMismatch {
                expected,
                actual: query.len(),
            });
        }
        if query.iter().any(|value| !value.is_finite()) {
            return Err(KnnError::NonFiniteFeature);
        }

        let mut distances = Vec::with_capacity(self.samples.len());
        for (index, (features, _)) in self.samples.iter().enumerate() {
            let distance: f64 = query
                .iter()
                .zip(features)
                .map(|(a, b)| {
                    let difference = a - b;
                    difference * difference
                })
                .sum();
            if !distance.is_finite() {
                return Err(KnnError::NonFiniteDistance);
            }
            distances.push((index, distance));
        }

        distances.sort_by(|(_, left), (_, right)| left.total_cmp(right));
        Ok(distances
            .into_iter()
            .take(self.k)
            .map(|(index, _)| index)
            .collect())
    }

    /// Devolve os exemplos e rótulos na ordem em que foram recebidos.
    pub fn training_data(&self) -> &[(Vec<f64>, bool)] {
        &self.samples
    }

    /// Devolve o número de vizinhos configurado.
    pub fn k(&self) -> usize {
        self.k
    }
}

#[cfg(test)]
mod tests {
    use super::{KnnClassifier, KnnError};

    // Confere que o classificador mantém os exemplos e aceita k igual ao total.
    #[test]
    fn stores_labeled_samples_in_order() {
        let samples = vec![(vec![1.0, 2.0], false), (vec![3.0, 4.0], true)];
        let classifier = KnnClassifier::new(samples.clone(), 2).unwrap();

        assert_eq!(classifier.training_data(), samples);
        assert_eq!(classifier.k(), 2);
    }

    // Confere a rejeição de um conjunto vazio e de exemplos sem atributos.
    #[test]
    fn rejects_empty_training_data() {
        assert_eq!(
            KnnClassifier::new(vec![], 1).unwrap_err(),
            KnnError::EmptyTrainingSet
        );
        assert_eq!(
            KnnClassifier::new(vec![(vec![], true)], 1).unwrap_err(),
            KnnError::EmptyFeatures
        );
    }

    // Confere os dois limites inválidos para k.
    #[test]
    fn rejects_k_out_of_range() {
        for k in [0, 2] {
            let error = KnnClassifier::new(vec![(vec![1.0], true)], k).unwrap_err();
            assert_eq!(error, KnnError::InvalidK { k, sample_count: 1 });
        }
    }

    // Confere a rejeição de exemplos com quantidades diferentes de atributos.
    #[test]
    fn rejects_inconsistent_dimensions() {
        let samples = vec![(vec![1.0, 2.0], false), (vec![3.0], true)];

        assert_eq!(
            KnnClassifier::new(samples, 1).unwrap_err(),
            KnnError::DimensionMismatch {
                expected: 2,
                actual: 1
            }
        );
    }

    // Confere a rejeição de NaN e de infinitos nos atributos.
    #[test]
    fn rejects_non_finite_features() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let samples = vec![(vec![1.0], false), (vec![value], true)];
            assert_eq!(
                KnnClassifier::new(samples, 1).unwrap_err(),
                KnnError::NonFiniteFeature
            );
        }
    }

    // Confere que a busca usa todos os atributos e retorna o exemplo mais próximo.
    #[test]
    fn finds_the_nearest_sample() {
        let samples = vec![
            (vec![0.0, 4.0], false),
            (vec![2.0, 2.0], true),
            (vec![1.0, 3.0], true),
        ];
        let classifier = KnnClassifier::new(samples, 1).unwrap();

        assert_eq!(classifier.nearest_neighbors(&[0.0, 0.0]).unwrap(), [1]);
    }

    // Confere o desempate pela ordem de treino quando o corte de k cai no empate.
    #[test]
    fn preserves_training_order_at_a_distance_tie() {
        let samples = vec![(vec![-2.0], false), (vec![2.0], true), (vec![0.5], true)];
        let classifier = KnnClassifier::new(samples, 2).unwrap();

        assert_eq!(classifier.nearest_neighbors(&[0.0]).unwrap(), [2, 0]);
    }

    // Confere a validação da dimensão e dos atributos da consulta.
    #[test]
    fn rejects_invalid_queries() {
        let classifier = KnnClassifier::new(vec![(vec![1.0, 2.0], true)], 1).unwrap();
        assert_eq!(
            classifier.nearest_neighbors(&[1.0]),
            Err(KnnError::DimensionMismatch {
                expected: 2,
                actual: 1
            })
        );
        assert_eq!(
            classifier.nearest_neighbors(&[f64::NAN, 2.0]),
            Err(KnnError::NonFiniteFeature)
        );
    }

    // Confere o erro quando entradas finitas produzem uma distância infinita.
    #[test]
    fn rejects_a_distance_that_overflows() {
        let classifier = KnnClassifier::new(vec![(vec![0.0], true)], 1).unwrap();
        assert_eq!(
            classifier.nearest_neighbors(&[f64::MAX]),
            Err(KnnError::NonFiniteDistance)
        );
    }
}
