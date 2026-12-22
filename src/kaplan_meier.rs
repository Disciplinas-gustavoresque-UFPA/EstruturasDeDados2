//! Estimativa não paramétrica com censura à direita.

/// Calcula (tempo, sobrevivência) nos instantes com eventos.
/// Cada observação contém o tempo e um indicador de evento (false para censura).
/// Todos os indivíduos entram em risco desde o início.
pub fn curve(observations: &[(u64, bool)]) -> Vec<(u64, f64)> {
    let mut sorted = observations.to_vec();
    sorted.sort_unstable_by_key(|x| x.0);
    let mut risk = sorted.len();
    let mut survival = 1.;
    let groups = sorted.chunk_by(|a, b| a.0 == b.0);
    let size = groups
        .clone()
        .filter(|group| group.iter().any(|x| x.1))
        .count();
    let mut points = Vec::with_capacity(size);
    for group in groups {
        let events = group.iter().filter(|x| x.1).count();
        // Censuras simultâneas ainda participam do denominador.
        if events > 0 {
            survival *= (risk - events) as f64 / risk as f64;
            points.push((group[0].0, survival));
        }
        risk -= group.len();
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_events() {
        assert!(curve(&[]).is_empty());
        assert!(curve(&[(1, false)]).is_empty());
    }
    #[test]
    fn handles_ties_before_removing_censored() {
        assert_eq!(
            curve(&[(9, true), (2, false), (2, true), (2, true)]),
            [(2, 0.5), (9, 0.)]
        );
    }
    #[test]
    fn distinct_times() {
        assert_eq!(
            curve(&[(u64::MAX, true), (0, false), (4, true)]),
            [(4, 0.5), (u64::MAX, 0.)]
        );
    }
}

/// Primeiro instante em que a sobrevivência chega a 50% ou menos.
/// Retorna None se o acompanhamento termina antes desse ponto.
pub fn median(observations: &[(u64, bool)]) -> Option<u64> {
    curve(observations)
        .into_iter()
        .find(|x| x.1 <= 0.5)
        .map(|x| x.0)
}

#[test]
fn median_can_be_unobserved() {
    assert_eq!(median(&[(3, true), (4, false)]), Some(3));
    assert_eq!(median(&[(3, true), (4, false), (5, false)]), None);
    assert_eq!(median(&[]), None);
}
