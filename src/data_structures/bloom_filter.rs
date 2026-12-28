use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub struct BloomFilter {
    bits: Vec<u64>, // vetor de bits (64 bits por palavra)
    m: usize,       // número total de bits
    k: usize,       // número de funções hash
}

fn hash_com_semente<T: Hash + ?Sized>(item: &T, semente: u64) -> u64 {
    let mut h = DefaultHasher::new();
    semente.hash(&mut h);
    item.hash(&mut h);
    h.finish()
}

impl BloomFilter {
    pub fn novo(m: usize, k: usize) -> Self {
        assert!(m > 0 && k > 0);
        Self {
            bits: vec![0; m.div_ceil(64)],
            m,
            k,
        }
    }

    // Contribuicao de Ingrid Noronha:
    // Gera indices sob demanda, sem alocar um vetor temporario.
    // Complexidade espacial auxiliar: O(1).
    fn indices<T: Hash + ?Sized>(m: usize, k: usize, item: &T) -> impl Iterator<Item = usize> {
        let h1 = hash_com_semente(item, 1);
        let h2 = hash_com_semente(item, 2) | 1;

        (0..k as u64).map(move |i| (h1.wrapping_add(i.wrapping_mul(h2)) % m as u64) as usize)
    }

    pub fn inserir<T: Hash + ?Sized>(&mut self, item: &T) {
        for i in Self::indices(self.m, self.k, item) {
            self.bits[i / 64] |= 1u64 << (i % 64);
        }
    }

    /// false => definitivamente não está; true => possivelmente está
    pub fn possivelmente_contem<T: Hash + ?Sized>(&self, item: &T) -> bool {
        Self::indices(self.m, self.k, item).all(|i| self.bits[i / 64] & (1u64 << (i % 64)) != 0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const N: usize = 1000;

    fn filtro_cheio() -> BloomFilter {
        // 10 bits por item e k = 7 -> taxa teórica de falsos positivos ≈ 0,8%
        let mut f = BloomFilter::novo(10 * N, 7);
        for i in 0..N {
            f.inserir(&i);
        }
        f
    }

    #[test]
    fn nenhum_falso_negativo() {
        let f = filtro_cheio();
        for i in 0..N {
            assert!(f.possivelmente_contem(&i), "falso negativo em {i}");
        }
    }

    #[test]
    fn taxa_de_falsos_positivos_esperada() {
        let f = filtro_cheio();
        let testes = 10_000;
        let fp = (N..N + testes)
            .filter(|i| f.possivelmente_contem(i))
            .count();
        let taxa = fp as f64 / testes as f64;
        println!("taxa de falsos positivos: {taxa:.4}");
        // teórico ≈ 0,008;
        assert!(taxa < 0.02, "taxa muito alta: {taxa}");
    }
    #[test]
    fn melhor_caso_filtro_vazio() {
        let f = BloomFilter::novo(10 * N, 7);
        for i in 0..N {
            assert!(!f.possivelmente_contem(&i));
        }
    }

    #[test]
    fn pior_caso_filtro_saturado() {
        // poucos bits para muitos itens: falsos positivos altos, mas nunca falsos negativos
        let mut f = BloomFilter::novo(64, 7);
        for i in 0..N {
            f.inserir(&i);
        }
        for i in 0..N {
            assert!(f.possivelmente_contem(&i), "falso negativo em {i}");
        }
    }

    // Contribuicao de Ingrid Noronha
    // Testes de regressao da geracao sob demanda de indices.
    #[test]
    fn indices_preservam_formula_original() {
        let item = "Bloom Filter";
        let h1 = hash_com_semente(item, 1);
        let h2 = hash_com_semente(item, 2) | 1;

        for (m, k) in [(1, 1), (64, 7), (65, 10), (1000, 20)] {
            let esperados: Vec<usize> = (0..k as u64)
                .map(|i| (h1.wrapping_add(i.wrapping_mul(h2)) % m as u64) as usize)
                .collect();

            let obtidos: Vec<usize> = BloomFilter::indices(m, k, item).collect();

            assert_eq!(obtidos, esperados);
        }
    }

    #[test]
    fn indices_respeitam_limites_do_filtro() {
        for m in [1, 63, 64, 65, 127, 128, 129] {
            let k = 20;
            let indices: Vec<usize> = BloomFilter::indices(m, k, "teste").collect();

            assert_eq!(indices.len(), k);
            assert!(indices.iter().all(|&i| i < m));
        }
    }

    #[test]
    fn filtro_com_um_bit_e_uma_funcao_hash() {
        let mut f = BloomFilter::novo(1, 1);

        assert!(!f.possivelmente_contem("elemento"));

        f.inserir("elemento");

        assert!(f.possivelmente_contem("elemento"));

        // Com apenas um bit, qualquer consulta retorna
        // verdadeiro depois da primeira insercao.
        assert!(f.possivelmente_contem("outro"));
    }

    #[test]
    fn insercao_repetida_preserva_estado() {
        let mut f = BloomFilter::novo(129, 7);
        let item = "elemento repetido";

        f.inserir(item);

        let estado_inicial = f.bits.clone();

        for _ in 0..100 {
            f.inserir(item);
        }

        assert_eq!(f.bits, estado_inicial);
        assert!(f.possivelmente_contem(item));
    }
}
