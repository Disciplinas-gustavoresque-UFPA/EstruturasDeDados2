//! Rede temporal simples. Cada índice representa um instante inteiro.
//! Um limite ausente indica que a diferença não é limitada superiormente.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidEvent,
    Inconsistent,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network {
    bounds: Vec<Vec<Option<i128>>>,
}

impl Network {
    /// Espaço e tempo de inicialização O(n²).
    pub fn new(n: usize) -> Self {
        let mut bounds = vec![vec![None; n]; n];
        for (i, row) in bounds.iter_mut().enumerate() {
            row[i] = Some(0)
        }
        Self { bounds }
    }
    /// Maior valor permitido para tempo[b] − tempo[a].
    pub fn upper(&self, a: usize, b: usize) -> Result<Option<i128>, Error> {
        self.bounds
            .get(a)
            .and_then(|r| r.get(b))
            .copied()
            .ok_or(Error::InvalidEvent)
    }
    /// Impõe tempo[b] − tempo[a] ≤ limit. Retorna se houve mudança.
    /// Calcula o fechamento em O(n²) sem alterar a rede em caso de erro.
    pub fn constrain(&mut self, a: usize, b: usize, limit: i128) -> Result<bool, Error> {
        if self.upper(a, b)?.is_some_and(|old| old <= limit) {
            return Ok(false);
        }
        if self.bounds[b][a].is_some_and(|back| limit.saturating_add(back) < 0) {
            return Err(Error::Inconsistent);
        }
        // Sem ciclo negativo, um caminho mínimo só precisa usar a nova aresta uma vez.
        let mut next = self.bounds.clone();
        for (i, row) in next.iter_mut().enumerate() {
            let Some(before) = self.bounds[i][a] else {
                continue;
            };
            // Se o prefixo até b já é dominado, o fechamento anterior
            // também domina todas as suas extensões a partir de b.
            let prefix = match before.checked_add(limit) {
                Some(v) if row[b].is_some_and(|old| old <= v) => continue,
                Some(v) => v,
                None if limit > 0 && row[b].is_some() => continue,
                None => return Err(Error::Overflow),
            };
            for (j, cell) in row.iter_mut().enumerate() {
                let Some(after) = self.bounds[b][j] else {
                    continue;
                };
                let value = match prefix.checked_add(after) {
                    Some(v) => v,
                    None if after > 0 && cell.is_some() => continue,
                    None => return Err(Error::Overflow),
                };
                if cell.is_none_or(|old| value < old) {
                    *cell = Some(value)
                }
            }
        }
        self.bounds = next;
        Ok(true)
    }

    pub fn lower(&self, a: usize, b: usize) -> Result<Option<i128>, Error> {
        self.upper(b, a)?
            .map(|v| v.checked_neg().ok_or(Error::Overflow))
            .transpose()
    }

    /// Impõe min ≤ tempo[b] − tempo[a] ≤ max.
    pub fn window(&mut self, a: usize, b: usize, min: i128, max: i128) -> Result<(), Error> {
        if min > max {
            return Err(Error::Inconsistent);
        }
        let mut trial = self.clone();
        trial.constrain(a, b, max)?;
        trial.constrain(b, a, min.checked_neg().ok_or(Error::Overflow)?)?;
        *self = trial;
        Ok(())
    }

    pub fn constrain_all(&mut self, limits: &[(usize, usize, i128)]) -> Result<(), Error> {
        let mut trial = self.clone();
        for &(a, b, v) in limits {
            trial.constrain(a, b, v)?;
        }
        *self = trial;
        Ok(())
    }

    /// Compara mesmo diferenças fora do intervalo de i128.
    pub fn accepts(&self, times: &[i128]) -> bool {
        times.len() == self.bounds.len()
            && self.bounds.iter().enumerate().all(|(i, row)| {
                row.iter().enumerate().all(|(j, bound)| {
                    bound.is_none_or(|limit| match times[j].checked_sub(times[i]) {
                        Some(value) => value <= limit,
                        None => times[j] < times[i],
                    })
                })
            })
    }

    /// Distâncias a uma origem virtual com arestas de peso zero para todos.
    pub fn schedule(&self) -> Vec<i128> {
        let mut times = vec![0; self.bounds.len()];
        for row in &self.bounds {
            for (time, bound) in times.iter_mut().zip(row) {
                if let Some(v) = bound {
                    *time = (*time).min(*v)
                }
            }
        }
        times
    }

    /// None quando algum evento não tem limite superior relativo à origem.
    pub fn latest(&self, origin: usize) -> Result<Option<Vec<i128>>, Error> {
        let row = self.bounds.get(origin).ok_or(Error::InvalidEvent)?;
        Ok(row.iter().copied().collect())
    }

    /// None se algum evento puder ser antecipado indefinidamente.
    pub fn earliest(&self, origin: usize) -> Result<Option<Vec<i128>>, Error> {
        self.upper(origin, origin)?;
        (0..self.bounds.len())
            .map(|j| self.lower(origin, j))
            .collect()
    }

    /// Amplitude exata da janela ou None para uma janela ilimitada.
    pub fn slack(&self, origin: usize, event: usize) -> Result<Option<u128>, Error> {
        Ok(self
            .lower(origin, event)?
            .zip(self.upper(origin, event)?)
            .map(|(l, r)| l.abs_diff(r)))
    }

    /// A matriz fechada preserva relações induzidas pelos eventos removidos.
    /// Índices repetidos representam cópias sincronizadas do mesmo instante.
    pub fn project(&self, events: &[usize]) -> Result<Self, Error> {
        let mut out = Self::new(events.len());
        for (i, &a) in events.iter().enumerate() {
            for (j, &b) in events.iter().enumerate() {
                out.bounds[i][j] = self.upper(a, b)?;
            }
        }
        Ok(out)
    }

    /// Remove as restrições sobre o evento, conservando a projeção restante.
    pub fn forget(&mut self, event: usize) -> Result<(), Error> {
        self.upper(event, event)?;
        self.bounds[event].fill(None);
        for row in &mut self.bounds {
            row[event] = None
        }
        self.bounds[event][event] = Some(0);
        Ok(())
    }

    /// Todas as agendas desta rede também são aceitas pela outra?
    pub fn implies(&self, other: &Self) -> bool {
        self.bounds.len() == other.bounds.len()
            && self
                .bounds
                .iter()
                .flatten()
                .zip(other.bounds.iter().flatten())
                .all(|(a, b)| b.is_none_or(|limit| a.is_some_and(|v| v <= limit)))
    }

    /// Envoltória por limites de diferenças. Pode aceitar agendas intermediárias.
    /// Requer os mesmos eventos nas mesmas posições.
    pub fn hull(&self, other: &Self) -> Option<Self> {
        if self.bounds.len() != other.bounds.len() {
            return None;
        }
        let mut result = self.clone();
        for (a, &b) in result
            .bounds
            .iter_mut()
            .flatten()
            .zip(other.bounds.iter().flatten())
        {
            *a = a.zip(b).map(|(x, y)| x.max(y));
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propagation() {
        let mut g = Network::new(3);
        g.constrain(0, 1, 7).unwrap();
        g.constrain(1, 2, -2).unwrap();
        assert_eq!(g.upper(0, 2), Ok(Some(5)));
        assert_eq!(g.upper(2, 0), Ok(None));
    }

    #[test]
    fn rollback() {
        let mut g = Network::new(2);
        g.constrain(0, 1, 3).unwrap();
        let old = g.clone();
        assert_eq!(g.constrain(1, 0, -4), Err(Error::Inconsistent));
        assert_eq!(g.constrain(0, 1, 4), Ok(false));
        assert_eq!(g.constrain(1, 1, -1), Err(Error::Inconsistent));
        assert_eq!(g.constrain(2, 0, 0), Err(Error::InvalidEvent));
        assert_eq!(g, old);
    }

    #[test]
    fn lower_bound() {
        let mut g = Network::new(2);
        g.constrain(1, 0, -5).unwrap();
        assert_eq!(g.lower(0, 1), Ok(Some(5)));
        assert_eq!(g.lower(1, 0), Ok(None));
    }

    #[test]
    fn bounded() {
        let mut g = Network::new(2);
        g.window(0, 1, 2, 8).unwrap();
        let old = g.clone();
        assert_eq!(g.window(0, 1, 10, 12), Err(Error::Inconsistent));
        assert_eq!(g, old);
    }

    #[test]
    fn batch() {
        let mut g = Network::new(3);
        assert_eq!(
            g.constrain_all(&[(0, 1, 1), (1, 2, 2), (2, 0, -4)]),
            Err(Error::Inconsistent)
        );
        assert_eq!(g, Network::new(3));
    }

    #[test]
    fn validate() {
        let mut g = Network::new(2);
        g.constrain(0, 1, 0).unwrap();
        assert!(g.accepts(&[i128::MAX, i128::MIN]));
        assert!(!g.accepts(&[i128::MIN, i128::MAX]));
        assert!(!g.accepts(&[0]));
    }

    #[test]
    fn disconnected() {
        let mut g = Network::new(5);
        g.window(0, 1, 5, 7).unwrap();
        g.window(2, 3, -7, -2).unwrap();
        assert!(g.accepts(&g.schedule()));
        assert!(Network::new(0).schedule().is_empty());
    }

    #[test]
    fn latest() {
        let mut g = Network::new(3);
        assert_eq!(g.latest(0), Ok(None));
        g.constrain_all(&[(0, 1, 4), (1, 2, 7)]).unwrap();
        assert_eq!(g.latest(0), Ok(Some(vec![0, 4, 11])));
    }

    #[test]
    fn earliest() {
        let mut g = Network::new(3);
        g.window(0, 1, 2, 5).unwrap();
        g.window(1, 2, 1, 3).unwrap();
        assert_eq!(g.earliest(0), Ok(Some(vec![0, 2, 3])));
    }

    #[test]
    fn flexibility() {
        let mut g = Network::new(2);
        assert_eq!(g.slack(0, 1), Ok(None));
        g.window(0, 1, -3, 4).unwrap();
        assert_eq!(g.slack(0, 1), Ok(Some(7)));
    }

    #[test]
    fn elimination() {
        let mut g = Network::new(3);
        g.constrain_all(&[(0, 1, 4), (1, 2, 3)]).unwrap();
        let h = g.project(&[2, 0, 2]).unwrap();
        assert_eq!(h.upper(1, 0), Ok(Some(7)));
        assert_eq!(h.slack(0, 2), Ok(Some(0)));
    }

    #[test]
    fn release() {
        let mut g = Network::new(3);
        g.constrain_all(&[(0, 1, 2), (1, 2, 3)]).unwrap();
        g.forget(1).unwrap();
        assert_eq!(g.upper(0, 2), Ok(Some(5)));
        assert_eq!(g.upper(0, 1), Ok(None));
    }

    #[test]
    fn refinement() {
        let mut g = Network::new(2);
        let h = g.clone();
        g.window(0, 1, 2, 4).unwrap();
        assert!(g.implies(&h));
        assert!(!h.implies(&g));
    }

    #[test]
    fn alternatives() {
        let mut g = Network::new(2);
        let mut h = g.clone();
        g.window(0, 1, 1, 1).unwrap();
        h.window(0, 1, 5, 5).unwrap();
        let envelope = g.hull(&h).unwrap();
        assert!(g.implies(&envelope) && h.implies(&envelope));
        assert!(envelope.accepts(&[0, 3]));
    }

    #[test]
    fn ignores_uncompetitive_overflow() {
        let mut g = Network::new(3);
        g.constrain_all(&[(0, 1, i128::MAX), (0, 2, 0)]).unwrap();
        assert_eq!(g.constrain(1, 2, 1), Ok(true));
        assert_eq!(g.upper(0, 2), Ok(Some(0)));
        assert_eq!(g.upper(1, 2), Ok(Some(1)));
    }

    #[test]
    fn ignores_overflow_on_last_edge() {
        let mut g = Network::new(3);
        g.constrain_all(&[(1, 2, i128::MAX), (0, 2, 0)]).unwrap();
        assert_eq!(g.constrain(0, 1, 1), Ok(true));
        assert_eq!(g.upper(0, 2), Ok(Some(0)));
    }

    #[test]
    fn rejects_unrepresentable_tighter_bound() {
        let mut g = Network::new(3);
        g.constrain_all(&[(0, 1, i128::MIN), (0, 2, 0)]).unwrap();
        let old = g.clone();
        assert_eq!(g.constrain(1, 2, -1), Err(Error::Overflow));
        assert_eq!(g, old);
    }

    #[test]
    fn overflow() {
        let mut g = Network::new(3);
        g.constrain(0, 1, i128::MAX).unwrap();
        let old = g.clone();
        assert_eq!(g.constrain(1, 2, 1), Err(Error::Overflow));
        assert_eq!(old, g);
        assert_eq!(g.window(1, 2, i128::MIN, 0), Err(Error::Overflow));
        assert_eq!(old, g);
    }

    #[test]
    fn enumeration() {
        for a in -3..=3 {
            for b in -3..=3 {
                let mut g = Network::new(3);
                g.window(0, 1, -2, 2).unwrap();
                g.window(0, 2, -2, 2).unwrap();
                let mut feasible = vec![];
                for x in -2..=2 {
                    for y in -2..=2 {
                        if y - x <= a && x - y <= b {
                            feasible.push([0, x, y]);
                        }
                    }
                }
                let ok = g.constrain_all(&[(1, 2, a), (2, 1, b)]).is_ok();
                assert_eq!(ok, !feasible.is_empty());
                if !ok {
                    continue;
                }
                assert!(g.accepts(&g.schedule()));
                for i in 0..3 {
                    for j in 0..3 {
                        assert_eq!(
                            g.upper(i, j).unwrap(),
                            feasible.iter().map(|t| t[j] - t[i]).max()
                        );
                    }
                }
            }
        }
    }
}
