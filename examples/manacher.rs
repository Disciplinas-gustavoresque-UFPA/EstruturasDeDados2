use estruturas_de_dados_2::manacher::longest_palindromic_substring;

fn main() {
    let letras: Vec<char> = "xé🦀éy".chars().collect();
    let intervalo = longest_palindromic_substring(&letras);
    let trecho: String = letras[intervalo.clone()].iter().collect();
    assert_eq!(intervalo, 1..4);
    assert_eq!(trecho, "é🦀é");
    println!("{intervalo:?} {trecho}");
}
