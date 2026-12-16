/// Item da mochila.
#[derive(Debug, Clone, Copy)]
pub struct Item {
    pub weight: u64,
    pub value: u64,
}

/// Mochila 0/1 por branch-and-bound.
///
/// Retorna o maior valor possível e os índices (crescentes) dos itens escolhidos.
///
/// ```
/// use estruturas_de_dados2::combinatorial::{Item, mochila};
///
/// let items = [(6, 60), (5, 45), (5, 45), (3, 12)].map(|(weight, value)| Item { weight, value });
/// assert_eq!(mochila(&items, 10), (90, vec![1, 2]));
/// ```
pub fn mochila(items: &[Item], capacity: u64) -> (u64, Vec<usize>) {
    // ordena por valor/peso (decrescente), sem usar ponto flutuante
    let mut order: Vec<usize> = (0..items.len()).filter(|&i| items[i].value > 0).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (items[a], items[b]);
        (y.value * x.weight).cmp(&(x.value * y.weight))
    });

    let mut search = Search {
        items,
        order,
        best: 0,
        best_set: Vec::new(),
        chosen: Vec::new(),
    };
    search.branch(0, capacity, 0);
    search.best_set.sort_unstable();
    (search.best, search.best_set)
}

struct Search<'a> {
    items: &'a [Item],
    order: Vec<usize>,
    best: u64,
    best_set: Vec<usize>,
    chosen: Vec<usize>,
}

impl Search<'_> {
    /// Limite superior: completa a mochila aceitando fração do próximo item.
    fn bound(&self, k: usize, mut room: u64, mut value: u64) -> u64 {
        for &i in &self.order[k..] {
            let item = self.items[i];
            if item.weight > room {
                return value + item.value * room / item.weight;
            }
            room -= item.weight;
            value += item.value;
        }
        value
    }

    /// Decide o k-ésimo item: incluir ou não.
    fn branch(&mut self, k: usize, room: u64, value: u64) {
        if value > self.best {
            self.best = value;
            self.best_set = self.chosen.clone();
        }
        // poda: nem no cenário otimista este ramo supera o melhor
        if k == self.order.len() || self.bound(k, room, value) <= self.best {
            return;
        }

        let i = self.order[k];
        let item = self.items[i];
        if item.weight <= room {
            self.chosen.push(i);
            self.branch(k + 1, room - item.weight, value + item.value);
            self.chosen.pop();
        }
        self.branch(k + 1, room, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(pairs: &[(u64, u64)]) -> Vec<Item> {
        pairs
            .iter()
            .map(|&(weight, value)| Item { weight, value })
            .collect()
    }

    // testa todos os 2^n subconjuntos
    fn brute_force(items: &[Item], capacity: u64) -> u64 {
        (0..1u32 << items.len())
            .filter_map(|mask| {
                let set = (0..items.len()).filter(|i| mask >> i & 1 == 1);
                let (w, v) = set.fold((0, 0), |(w, v), i| {
                    (w + items[i].weight, v + items[i].value)
                });
                (w <= capacity).then_some(v)
            })
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn guloso_falha_mas_bnb_acerta() {
        let it = items(&[(6, 60), (5, 45), (5, 45), (3, 12)]);
        assert_eq!(mochila(&it, 10), (90, vec![1, 2]));
    }

    #[test]
    fn entradas_vazias() {
        assert_eq!(mochila(&[], 10), (0, vec![]));
        assert_eq!(mochila(&items(&[(1, 5)]), 0), (0, vec![]));
    }

    // melhor caso: nada cabe e a raiz já é podada
    #[test]
    fn melhor_caso() {
        let it = items(&[(10, 1); 1000]);
        assert_eq!(mochila(&it, 0), (0, vec![]));
    }

    // pior caso: mesma razão valor/peso e capacidade ímpar, o limite quase não poda
    #[test]
    fn pior_caso() {
        let it = items(&[(2, 2); 15]);
        assert_eq!(mochila(&it, 15).0, 14);
    }

    #[test]
    fn confere_com_forca_bruta() {
        let it = items(&[(4, 40), (7, 42), (5, 25), (3, 12), (0, 7), (2, 0), (6, 39)]);
        for capacity in 0..=28 {
            assert_eq!(mochila(&it, capacity).0, brute_force(&it, capacity));
        }
    }
}
