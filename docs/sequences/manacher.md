# A maior substring palindrômica pelo algoritmo de Manacher

Em `banana`, o trecho `anana` ocupa as posições `1..6`. Lido a partir de qualquer extremidade, ele tem a mesma sequência de elementos. Uma *substring* (ou subvetor, para uma fatia genérica) exige posições consecutivas. Uma subsequência permite saltos. Em `abca`, por exemplo, podemos formar a subsequência palindrômica `aca`, mas a maior substring palindrômica tem comprimento um. A função retorna `0..1` pelo critério de desempate.

## Contrato e exemplo executável

`longest_palindromic_substring<T: Eq>(values: &[T]) -> Range<usize>` retorna o intervalo semiaberto de comprimento máximo. Entre máximos, escolhe o de menor início. O resultado vazio é `0..0`. Os limites contam elementos da fatia, o que permite recuperar a ocorrência diretamente. O algoritmo apenas lê a entrada e dispensa cópias dos elementos.

```rust
use estruturas_de_dados_2::manacher::longest_palindromic_substring;

fn main() {
    let letras: Vec<char> = "xé🦀éy".chars().collect();
    let intervalo = longest_palindromic_substring(&letras);
    let trecho: String = letras[intervalo.clone()].iter().collect();
    assert_eq!(intervalo, 1..4);
    assert_eq!(trecho, "é🦀é");
    println!("{intervalo:?} {trecho}");
}
```

O arquivo `examples/manacher.rs` contém esse programa. Na raiz do projeto, execute `cargo run --example manacher`. A saída esperada é `1..4 é🦀é`.

## Dos centros à simetria

Todo palíndromo possui um centro. Para comprimento ímpar, o centro é um elemento. Para comprimento par, é a lacuna entre dois elementos. A abordagem direta parte de cada centro e compara pares equidistantes até encontrar uma diferença ou atingir uma extremidade. Ela usa espaço auxiliar constante, mas pode fazer Θ(n²) comparações se todos os elementos forem iguais. Centros vizinhos reexaminam os mesmos trechos.

Manacher conserva os raios dos centros visitados para aproveitar comparações anteriores. O código faz duas passagens em ordem crescente de índice, uma para cada paridade. Usa o mesmo vetor de `n` raios nas duas. O raio conta **pares iguais em torno do núcleo**. Com centro `i`, largura do núcleo `k` e raio `r`, o trecho é `[i − r, i + k + r)`.

| Passagem | Núcleo | Significado de raio zero |
|---|---|---|
| Par, k = 0 | Lacuna imediatamente antes de i | Trecho vazio |
| Ímpar, k = 1 | Elemento da posição i | O próprio elemento |

A lacuna após o último elemento só admite o trecho vazio e pode ser omitida. O resultado inicial cobre também a entrada vazia. A implementação opera sobre a fatia original, sem sentinelas ou intercalação de separadores.

## Invariante e correção

Antes de visitar `i`, os raios anteriores **da passagem atual** são máximos. A janela `[L, R)` é palindrômica e tem o maior fim entre os centros já visitados nessa passagem. Inicialmente ela é vazia. Se `i ≥ R`, a busca parte do núcleo. Se `i < R`, o centro está na metade direita da janela porque a varredura já passou pelo centro que a gerou.

1. Restam `a = R − (i + k)` posições à direita do núcleo dentro da janela. A reflexão do núcleo começa em `j = L + a`. Esse centro espelhado é anterior a `i`, portanto seu raio já pertence à passagem atual. A reflexão preserva a igualdade dos pares, garantindo o raio inicial `min(raios[j], a)`.
2. Se o raio do espelho é menor que `a`, o primeiro par divergente também se reflete inteiramente dentro da janela. O raio transferido já é máximo, e o código pula a expansão. Quando o trecho chega à borda, a simetria só garante o interior. Comparam-se então os dois elementos imediatamente externos enquanto ambos existem e são iguais. Cada sucesso preserva a simetria. Uma divergência ou o fim da fatia prova maximalidade.
3. Ao gravar esse raio e substituir a janela somente quando o fim aumenta, ambas as invariantes passam ao próximo centro. Ao trocar de paridade, a janela volta a `0..0`. As únicas leituras do vetor apontam para índices já reescritos na passagem atual.
4. Cada ocorrência máxima global também é máxima para o seu centro. Examinar o maior trecho de cada centro cobre as duas paridades. A atualização do resultado compara comprimento e, em caso de igualdade, índice inicial. Assim, empates como `bab` e `aba` em `babad` retornam `0..3`.

Os limites usam `usize`. Como `i < n`, o fim do núcleo é no máximo `n`. Na reflexão, a subtração só ocorre dentro da janela e `L + a` é um índice anterior a `i`. O raio transferido cabe dos dois lados por simetria, de modo que `i − r` e `i + k + r` permanecem em `0..=n`. Cada expansão só decrementa um início positivo e só incrementa um fim menor que `n`. A implementação dispensa calcular `2*i`, somar as duas bordas ou dobrar o tamanho da entrada.

## Exemplo passo a passo

Para `abbacabba`, estes são os raios máximos, em pares, por centro.

| Índice | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|---|
| Elemento | a | b | b | a | c | a | b | b | a |
| Par | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 2 | 0 |
| Ímpar | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 |

Na passagem par, a lacuna antes de 2 aceita primeiro `bb` e depois `abba`, formando `[0, 4)`. No centro 3 restou uma posição até a borda. O espelho 1 tem raio zero, portanto o centro 3 também termina com raio zero sem comparar elementos. A lacuna antes de 7 gera um segundo `abba`, em `[5, 9)`. Nesse momento prevalece o primeiro.

Na passagem ímpar, o centro 4 aceita sucessivamente os pares `a/a`, `b/b`, `b/b` e `a/a`. A janela passa a `[0, 9)`. No centro 5, restam três posições à direita do núcleo, e o espelho 3 já tem raio ímpar zero. O resultado final é `0..9`.

O corte pela borda também pode exigir expansão. Em `abababa`, depois de achar `aba` em `[0, 3)`, o centro ímpar 2 tem zero posições disponíveis à direita do núcleo dentro da janela. A expansão externa encontra dois pares e estende a janela até 5. Copiar um raio e encerrar a busca na borda perderia essa ocorrência.

## Complexidade, aplicações e limites

Em cada passagem, a preparação de um centro custa tempo constante. Toda comparação externa bem-sucedida leva o fim corrente além do maior fim anterior. Ao concluir o centro, esse avanço fica registrado em `R`, que nunca recua e é no máximo `n`. Há no máximo `n` avanços comparados por passagem e no máximo uma comparação malsucedida por centro. Com igualdade de custo constante, tanto o melhor quanto o pior caso levam Θ(n) tempo, inclusive para elementos todos distintos ou todos iguais. O vetor de `n` raios ocupa Θ(n) espaço auxiliar nos dois casos. Se comparar dois elementos tiver custo variável, há O(n) chamadas de igualdade, além do trabalho linear de controle.

O intervalo permite destacar o maior trecho simétrico de um texto ou procurar o maior subvetor simétrico de uma sequência de símbolos. Em bytes, um limite pode cair dentro da codificação UTF-8 de um caractere. Em `Vec<char>`, os limites contam valores escalares Unicode e servem para indexar esse vetor. A conversão do exemplo tem custo próprio linear. Segmentação por grafemas, normalização, equivalência entre maiúsculas e minúsculas e tratamento de pontuação dependem da representação escolhida pelo chamador.

## Referências consultadas

- CP-Algorithms. *Manacher’s Algorithm – Finding all sub-palindromes in O(N)*. Raios, espelhamento, truncamento na borda e análise amortizada. [Texto consultado](https://github.com/cp-algorithms/cp-algorithms/blob/main/src/string/manacher.md)
- Rust Project. Documentação de `str::chars` na biblioteca padrão. Valores escalares Unicode e distinção entre caracteres e grafemas. [Fonte da documentação](https://github.com/rust-lang/rust/blob/master/library/core/src/str/mod.rs)
