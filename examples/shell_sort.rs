use estruturas_de_dados_2::sorting::shell_sort;

fn main() {
    let mut dados = [12, 34, 54, 2, 3];
    println!("Antes: {dados:?}");
    shell_sort(&mut dados);
    println!("Depois: {dados:?}");
}
