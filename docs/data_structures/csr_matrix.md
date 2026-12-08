# Matriz esparsa comprimida por linhas

Uma matriz é esparsa quando poucas de suas posições contêm valores diferentes de zero. Uma simulação de difusão em uma malha, por exemplo, relaciona cada ponto apenas a seus vizinhos. Ainda assim, uma matriz densa de `m` linhas e `n` colunas reserva `m × n` valores. Em *Compressed Sparse Row* (CSR), guardamos cada coeficiente não nulo com sua coluna e delimitamos cada linha por dois deslocamentos. Isso permite calcular repetidamente o produto da mesma matriz por vetores diferentes.

## Conversão de triplas para CSR

Considere cinco linhas e quatro colunas, com índices a partir de zero. As triplas chegam na ordem `(3,2,-5), (1,3,7), (4,1,0), (1,0,-2)`.

| Linha | Coluna 0 | Coluna 1 | Coluna 2 | Coluna 3 | Intervalo em CSR |
|---:|---:|---:|---:|---:|:---|
| 0 | 0 | 0 | 0 | 0 | `0..0` |
| 1 | −2 | 0 | 0 | 7 | `0..2` |
| 2 | 0 | 0 | 0 | 0 | `2..2` |
| 3 | 0 | 0 | −5 | 0 | `2..3` |
| 4 | 0 | 0 | 0 | 0 | `3..3` |

Ordenando por (linha, coluna), as entradas da linha 1 ficam juntas, primeiro na coluna 0 e depois na 3. A entrada da linha 3 vem a seguir. A tripla da linha 4 declara um zero e passa pela validação. Os três vetores finais são

- `values = [-2, 7, -5]`, os coeficientes lidos por linha.
- `col_indices = [0, 3, 2]`, as colunas correspondentes, posição a posição.
- `row_ptr = [0, 0, 2, 2, 3, 3]`, os começos das cinco linhas e o limite final.

Dois limites consecutivos iguais descrevem uma linha vazia. Na matriz inteiramente nula, todos os limites são zero. A forma `0 × n` tem apenas a sentinela `[0]`.

## Construção e invariantes

`CsrMatrix::from_triplets(m, n, triplas)` recebe a propriedade do vetor. A ordenação auxiliar da biblioteca padrão (`sort_unstable_by_key`) agrupa linhas e torna duplicatas vizinhas. Estabilidade entre chaves iguais é dispensável porque qualquer repetição gera erro. Uma passagem valida os índices, detecta duplicatas e conta os valores não nulos. Essa contagem permite reservar espaço exato solicitado para os dados finais, inclusive quando a entrada contém muitos zeros.

Na passagem de emissão, antes do primeiro valor de uma linha, todos os começos de linha ainda pendentes até ela recebem a quantidade de valores já emitidos. Os demais valores nessa linha mantêm o mesmo começo. Ao final, os limites pendentes, inclusive a sentinela, recebem o total. Logo `row_ptr` tem `m + 1` posições, começa em zero, nunca decresce e termina em `nnz`. Cada emissão acrescenta simultaneamente uma coluna válida e um valor diferente de zero. Os dois vetores têm, portanto, o mesmo tamanho. A ordenação e a rejeição de duplicatas garantem colunas estritamente crescentes dentro de cada intervalo. Os campos privados e o acesso somente de leitura preservam essas propriedades após a construção.

## Consulta e produto por vetor

`get(i, j)` restringe a busca binária manual ao intervalo semiaberto da linha. Se a coluna no meio for menor que a procurada, a metade esquerda inteira pode ser descartada, incluindo o meio. Se for maior, descartamos a metade direita a partir do meio. O intervalo encolhe a cada comparação. Igualdade encontra o único valor possível e o esgotamento do intervalo dá zero. `row(i)` associa as duas fatias correspondentes sem copiá-las e permite percorrer os pares na ordem de coluna.

`mul_vector(x)` calcula cada saída começando em zero e somando `values[k] × x[col_indices[k]]` no intervalo da linha. Após cada passo, o acumulador é o produto escalar do prefixo já visitado. Omitir termos com coeficiente zero preserva a soma. Assim uma linha vazia produz zero. No exemplo, a linha 1 produz `−2 × 3 + 7 × 2 = 8` e a linha 3 produz `−5 × (−2) = 10`.

## Exemplo executável

```rust
use estruturas_de_dados_2::csr_matrix::{CsrError, CsrMatrix};

fn main() -> Result<(), CsrError> {
    let a = CsrMatrix::from_triplets(
        5, 4, vec![(3, 2, -5), (1, 3, 7), (4, 1, 0), (1, 0, -2)],
    )?;
    assert_eq!((a.nrows(), a.ncols(), a.nnz()), (5, 4, 3));
    assert_eq!(a.get(1, 1), Some(0));
    assert_eq!(a.get(5, 1), None);
    assert_eq!(a.row(1).unwrap().collect::<Vec<_>>(), [(0, -2), (3, 7)]);
    let y = a.mul_vector(&[3, 0, -2, 2])?;
    assert_eq!(y, [0, 8, 0, 10, 0]);
    println!("{y:?}");
    Ok(())
}
```

## Custos

Sejam `t` o número de triplas recebidas, `z = nnz` o número de coeficientes armazenados e `r` a quantidade deles na linha consultada. A tabela considera índices e operações de 64 bits com custo constante e operações concluídas com sucesso.

| Operação | Melhor tempo | Pior tempo | Memória |
|---|---:|---:|---|
| Construir | Θ(1 + m + t) com chaves já ordenadas na implementação atual de Rust | O(1 + m + t log(t + 1)) | Resultado Θ(1 + m + z), além do vetor de entrada e da pilha da ordenação |
| `nrows`, `ncols`, `nnz` | Θ(1) | Θ(1) | Θ(1) auxiliar |
| `get` | Θ(1) | O(1 + log(r + 1)) | Θ(1) auxiliar |
| Abrir `row` / percorrer toda a linha | Θ(1) / Θ(1 + r) | Θ(1) / Θ(1 + r) | Θ(1) auxiliar |
| `mul_vector` | Θ(1 + m + z) | Θ(1 + m + z) | Θ(1 + m) para a saída e Θ(1) auxiliar |

O termo constante cobre dimensões e linhas vazias. Uma busca pode terminar na primeira comparação ou, para linhas longas, exigir um número logarítmico de comparações. O produto percorre todos os limites e exatamente os `z` termos. O vetor de entrada da multiplicação ocupa `n` valores e pertence ao chamador.

O CSR usa `z` valores `i64` e `z + m + 1` índices `usize`, além de metadados constantes. A construção reutiliza o vetor das `t` triplas para ordenar, sem criar uma segunda cópia. A ordenação in-place usa O(log(t + 1)) de pilha no pior caso. Durante a emissão, o buffer de entrada e o resultado coexistem. Com capacidade inicial proporcional a `t`, o pico é O(1 + t + m + z). Se o chamador entregar um vetor pré-alocado em excesso, sua capacidade efetiva também conta para o pico. Em uma matriz inteiramente nula, a construção ainda examina e ordena as triplas fornecidas e guarda os `m + 1` limites. Nenhuma etapa calcula `m × n` para alocar.

## Contratos e limites

- `OutOfBounds(i, j)` e `Duplicate(i, j)` abrangem também triplas de valor zero. Dimensões iguais a zero permitem somente uma entrada de triplas vazia.
- `get` devolve `None` para índice inválido e `Some(0)` para ausência válida. `row` devolve `None` para linha inválida e um iterador vazio para uma linha válida sem entradas.
- `DimensionMismatch` indica que o vetor deve ter exatamente `n` elementos. Com `m = 0` o produto válido é vazio. Com `n = 0` e vetor vazio, ele tem `m` zeros.
- O produto usa `checked_mul` e `checked_add` em ordem crescente de coluna. `Overflow(i)` identifica a primeira linha em que um produto ou uma soma parcial excede `i64`, inclusive quando haveria cancelamento posterior. A falha descarta a saída parcial.
- `m + 1` é verificado. As reservas da construção e da saída usam `try_reserve_exact`. `Capacity` abrange capacidade irrepresentável e falha reportada pelo alocador. Os deslocamentos derivam de comprimentos de vetores já reservados. O ponto médio usa a diferença entre os limites. É possível declarar `usize::MAX` colunas, pois a construção guarda apenas as colunas ocupadas.
- Inserções estruturais frequentes exigiriam deslocar valores e colunas e atualizar limites posteriores. Para matrizes densas, os índices podem custar mais do que os zeros economizados. Uma consulta por coluna inteira também perde a vantagem da contiguidade por linha.

## Referências

- A documentação da SciPy descreve o formato canônico, os intervalos das linhas, o custo de mudanças estruturais e o uso em produtos matriz-vetor. A política de rejeitar duplicatas é específica desta API. [SciPy 1.15.3, csr_matrix](https://github.com/scipy/scipy/blob/v1.15.3/scipy/sparse/_csr.py#L456-L500)
- A documentação de Rust fundamenta a escolha da ordenação instável in-place e seu limite de pior caso. [Rust, slice::sort_unstable_by_key](https://github.com/rust-lang/rust/blob/1.91.0/library/core/src/slice/mod.rs#L3151-L3202)
- A especificação de reserva falível descreve tanto o excesso de capacidade quanto a falha de alocação. [Rust, Vec::try_reserve_exact](https://github.com/rust-lang/rust/blob/1.91.0/library/alloc/src/vec/mod.rs#L1441-L1478)
