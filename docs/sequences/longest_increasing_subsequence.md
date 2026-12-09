# Maior subsequência estritamente crescente (LIS)

Dada uma sequência de comprimento `n`, procuramos índices
`0 ≤ i₁ < … < iₖ < n` tais que `values[i₁] < … < values[iₖ]`, com o maior
`k` possível. A ordem dos índices preserva a ordem de chegada dos elementos.
Um subvetor contíguo exige ainda que índices consecutivos difiram exatamente
por um. Em `[2, 5, 1, 7, 4]`, o maior trecho contíguo crescente tem comprimento
dois. A subsequência `[2, 5, 7]` tem comprimento três e pula o índice 2.

## Uso da biblioteca

`longest_increasing_subsequence<T: Ord>(values: &[T]) -> Vec<usize>` compara
os elementos emprestados e devolve índices na fatia recebida. A entrada vazia
produz `[]`. Os índices também permitem selecionar registros que tenham custo
alto de cópia ou que sejam impossíveis de clonar.

```rust
use estruturas_de_dados_2::sequences::longest_increasing_subsequence;

fn main() {
    let values = [2, 5, 1, 7, 4];
    let indices = longest_increasing_subsequence(&values);
    let chosen: Vec<_> = indices.iter().map(|&i| values[i]).collect();
    assert_eq!(indices, [0, 1, 3]);
    assert_eq!(chosen, [2, 5, 7]);
    println!("{indices:?} -> {chosen:?}");
}
```

Para executar, crie o diretório `examples` na raiz de uma cópia do projeto,
salve o bloco Rust acima em `examples/lis.rs` e rode o comando a seguir nessa raiz.

```sh
cargo run --example lis
```

## Uma solução quadrática

Seja `D[i]` o comprimento ótimo entre as subsequências que **terminam em i**.
Qualquer penúltimo índice `j` satisfaz `j < i` e `values[j] < values[i]`.
Portanto, `D[i] = 1 + max({D[j] para esses j} ∪ {0})`. Uma subsequência de
comprimento `D[j]` seguida de `i` realiza cada candidato. O máximo de todos os
`D[i]` dá a resposta, ou zero na entrada vazia. A inspeção de todos os pares
custa Θ(n²) para comparações unitárias e usa Θ(n) posições. Os testes usam essa
recorrência como oráculo, independentemente da busca e da reconstrução.

## Menores terminações

Após ler um prefixo, `tails[p]` guarda o índice do menor valor que termina uma
subsequência de comprimento `p + 1`. Uma terminação menor admite todas as
extensões que uma maior admitiria. Os **valores** dessas terminações crescem
estritamente com o comprimento. De fato, remover o último elemento de uma
testemunha do comprimento seguinte deixa uma terminação estritamente menor,
e o mínimo para o comprimento anterior é no máximo essa terminação.

Para cada novo índice `i`, a busca binária procura a primeira posição `p` cujo
valor de terminação seja maior ou igual a `values[i]`. Começa com `low = 0` e
`high = tails.len()`. À esquerda de `low` os valores são menores, e de `high`
em diante são maiores ou iguais. Cada comparação no meio preserva esses
limites e reduz o intervalo. Ao convergirem, ambos indicam `p`. O ponto médio
`low + (high - low) / 2` fica dentro do intervalo e `mid + 1 ≤ high`.

Antes de substituir `tails[p]` (ou anexar uma posição ao fim), gravamos em
`predecessors[i]` o índice que estava em `tails[p - 1]` quando `p > 0`.
Para `p = 0`, gravamos `None`. Em empate de valores, a substituição privilegia
a ocorrência mais recente para aquele comprimento. Em `[1, 2, 2, 3]`, a
resposta é `[0, 2, 3]`. O contrato permite qualquer solução ótima.

| Índice lido | Valor | Índices em `tails` após a leitura | Predecessor gravado |
|---:|---:|---|---:|
| 0 | 2 | [0] | — |
| 1 | 5 | [0, 1] | 0 |
| 2 | 1 | [2, 1] | — |
| 3 | 7 | [2, 1, 3] | 1 |
| 4 | 4 | [2, 4, 3] | 2 |

As terminações finais têm valores `[1, 4, 7]`. O índice 4 veio **depois** do
índice 3, por isso esses três valores não formam uma subsequência nessa ordem.
Seguindo a cadeia histórica a partir de 3, visitamos `3 → 1 → 0`. A inversão
dessa cadeia devolve `[0, 1, 3]`.

## Correção e otimalidade

O prefixo vazio satisfaz os invariantes com zero comprimentos atingíveis.
Suponha corretos os mínimos e suas cadeias no prefixo anterior. Para a posição
`p` obtida pela busca, o novo elemento pode encerrar uma cadeia de comprimento
`p + 1`. Para `p = 0`, basta o elemento isolado. Para `p > 0`, o predecessor
registrado pertence ao prefixo e seu valor é estritamente menor.

Uma cadeia terminando no novo elemento com comprimento maior exigiria no
prefixo uma cadeia de comprimento `p + 1` com terminação estritamente menor
que o novo valor (basta tomar os primeiros `p + 1` elementos dela). Tal mínimo
ou ainda não existe, ou já é maior ou igual ao novo valor pela busca. Logo
`p + 1` é o maior comprimento que o novo elemento pode encerrar. Para os
comprimentos menores, os mínimos existentes já são estritamente menores. Para
os maiores, o novo elemento não é candidato. Substituir ou anexar apenas a
posição `p` mantém todos os mínimos e todos os comprimentos atingíveis.

Cada elo gravado aponta para um índice anterior, válido, com valor estritamente
menor e comprimento exatamente um a menos. As substituições futuras preservam
esses elos. Por indução, partir da última posição de `tails` e inverter a cadeia
recupera índices válidos, crescentes em posição e valor, no comprimento ótimo.

## Custo e limites

Se `mᵢ` é a quantidade de terminações **antes** do passo `i`, a busca faz no
máximo `⌈log₂(mᵢ + 1)⌉` comparações. Com `k` igual ao comprimento ótimo final,
`mᵢ ≤ k ≤ n`. Incluindo varredura, inserções amortizadas nos vetores e
reconstrução, o custo é O(1 + n + Σ log₂(mᵢ + 1) + k) sob comparações unitárias.

| Situação | Custo efetivo |
|---|---|
| Melhor caso, n ≥ 1 | Θ(n). Em entrada constante ou decrescente, há uma terminação e exatamente n − 1 comparações. |
| Pior caso | Θ(n log n). Em entrada estritamente crescente, a busca até o fim de cada prefixo percorre Θ(log i) posições para i grande. |
| Reconstrução | Θ(k) para k ≥ 1, tempo constante no vazio. Cada elo é lido uma vez, seguido de uma inversão linear. |
| Memória | O(n) auxiliar para os predecessores e O(k) para as terminações, além dos O(k) índices de saída. |

Se cada comparação de `T` custa até `C`, o termo das comparações é multiplicado
por `C`. Para strings, por exemplo, o custo depende do prefixo comum. O tipo
deve fornecer uma ordem total consistente. A recuperação usa memória linear e
precisa conservar os predecessores até o fim. A API devolve uma solução para
a ordem estrita, sem enumerar empates ou garantir índices lexicograficamente
mínimos.

Uma aplicação é selecionar o maior número de observações em ordem temporal
cujos valores aumentam a cada observação selecionada. Outra é calcular o
mínimo de remoções para tornar a sequência estritamente crescente, igual a
`n - k`, pois os elementos preservados formam necessariamente uma subsequência.

## Referências

- CP-Algorithms, *Longest increasing subsequence*. Recorrência quadrática, menores terminações e recuperação. [Artigo](https://cp-algorithms.com/dynamic_programming/longest_increasing_subsequence.html)
- The Rust Project, *Ord*. Contrato de ordem total usado nas comparações genéricas. [Documentação da biblioteca padrão](https://doc.rust-lang.org/std/cmp/trait.Ord.html)
