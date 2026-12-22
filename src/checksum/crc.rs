/// Calcula o CRC-32 (IEEE 802.3), processando um bit por vez.
pub fn crc32(dados: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in dados {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mascara = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mascara);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melhor_caso_entrada_vazia() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn valor_de_referencia() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn pior_caso_entrada_grande_detecta_um_bit_alterado() {
        let mut dados = vec![0xFF_u8; 1_000_000];
        let original = crc32(&dados);
        dados[999_999] ^= 1;
        assert_ne!(crc32(&dados), original);
    }
}
