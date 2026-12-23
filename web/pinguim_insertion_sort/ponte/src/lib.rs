//! Ponte entre a página do pinguim e o `insertion_sort` do repositório.
//!
//! O algoritmo não é copiado nem reescrito: o arquivo original é incluído
//! abaixo. Para saber o que ele fez, ordenamos um tipo que anota cada
//! comparação.

#[path = "../../../../src/sorting/insertion_sort.rs"]
mod insertion_sort;

use std::cell::RefCell;
use std::cmp::Ordering;

/// Máximo de pinguins na fila.
const MAXIMO: usize = 16;

thread_local! {
    static REGISTRO: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy)]
struct Pinguim {
    altura: u32,
    id: u32,
}

impl PartialEq for Pinguim {
    fn eq(&self, outro: &Self) -> bool {
        self.altura == outro.altura
    }
}

impl Eq for Pinguim {}

impl PartialOrd for Pinguim {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }

    // O algoritmo usa `<`, então é aqui que a comparação é anotada.
    fn lt(&self, outro: &Self) -> bool {
        let menor = self.altura < outro.altura;
        REGISTRO.with_borrow_mut(|r| r.extend([self.id, outro.id, u32::from(menor)]));
        menor
    }
}

impl Ord for Pinguim {
    fn cmp(&self, outro: &Self) -> Ordering {
        self.altura.cmp(&outro.altura)
    }
}

/// Ordena os pinguins e devolve a sequência
/// `[n_comparacoes, (id_do_que_entra, id_comparado, foi_menor)*, ids_na_ordem_final*]`.
/// O id de um pinguim é a posição dele na fila inicial.
pub fn ordenar_fila(alturas: &[u32]) -> Vec<u32> {
    let mut fila: Vec<Pinguim> = alturas
        .iter()
        .zip(0..)
        .map(|(&altura, id)| Pinguim { altura, id })
        .collect();

    REGISTRO.with_borrow_mut(Vec::clear);
    insertion_sort::insertion_sort(&mut fila);

    REGISTRO.with_borrow(|r| {
        let mut saida = vec![(r.len() / 3) as u32];
        saida.extend_from_slice(r);
        saida.extend(fila.iter().map(|p| p.id));
        saida
    })
}

// Memória fixa para conversar com o JavaScript sem bibliotecas externas.
static mut ENTRADA: [u32; MAXIMO] = [0; MAXIMO];
static mut SAIDA: [u32; 1 + 3 * MAXIMO * MAXIMO / 2 + MAXIMO] =
    [0; 1 + 3 * MAXIMO * MAXIMO / 2 + MAXIMO];

#[unsafe(no_mangle)]
pub extern "C" fn entrada() -> *mut u32 {
    (&raw mut ENTRADA).cast()
}

/// Lê `n` alturas da entrada e devolve o endereço do resultado.
#[unsafe(no_mangle)]
pub extern "C" fn ordenar(n: usize) -> *const u32 {
    let n = n.min(MAXIMO);
    // SAFETY: o WebAssembly da página roda em uma única thread e `n` está
    // dentro dos limites dos dois vetores.
    unsafe {
        let alturas = std::slice::from_raw_parts((&raw const ENTRADA).cast::<u32>(), n);
        let resultado = ordenar_fila(alturas);
        std::ptr::copy_nonoverlapping(
            resultado.as_ptr(),
            (&raw mut SAIDA).cast::<u32>(),
            resultado.len(),
        );
    }
    (&raw const SAIDA).cast()
}

#[cfg(test)]
mod tests {
    use super::ordenar_fila;

    fn alturas_na_ordem_final(alturas: &[u32]) -> Vec<u32> {
        let r = ordenar_fila(alturas);
        r[1 + 3 * r[0] as usize..]
            .iter()
            .map(|&id| alturas[id as usize])
            .collect()
    }

    #[test]
    fn fila_vazia_e_de_um() {
        assert!(alturas_na_ordem_final(&[]).is_empty());
        assert_eq!(alturas_na_ordem_final(&[7]), [7]);
    }

    #[test]
    fn melhor_caso_faz_n_menos_1_comparacoes() {
        assert_eq!(ordenar_fila(&[1, 2, 3, 4, 5])[0], 4);
    }

    #[test]
    fn pior_caso_faz_todas_as_comparacoes() {
        let invertida: Vec<u32> = (1..=16).rev().collect();
        assert_eq!(ordenar_fila(&invertida)[0], 16 * 15 / 2);
        assert_eq!(
            alturas_na_ordem_final(&invertida),
            (1..=16).collect::<Vec<_>>()
        );
    }

    #[test]
    fn empates_mantem_a_ordem_de_chegada() {
        let r = ordenar_fila(&[5, 3, 5, 3]);
        assert_eq!(r[1 + 3 * r[0] as usize..], [1, 3, 0, 2]);
    }
}
