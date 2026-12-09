# Sparse Table para mínimos em intervalos

Em *Range Minimum Query* (RMQ), recebemos um vetor fixo e consultamos o menor valor em diferentes trechos. Por exemplo, em uma série histórica de temperaturas, queremos saber a menor temperatura em uma janela e o primeiro dia em que ela ocorreu. Outra aplicação é a busca do ancestral comum mais próximo em uma árvore enraizada. Em um percurso de Euler que registra cada retorno ao pai, o vértice de menor profundidade entre as primeiras visitas aos dois vértices é esse ancestral.

## Contrato

Os índices começam em zero. O intervalo `[start, end)` inclui `start` e termina antes de `end`. É válido exatamente quando `start < end <= len()`.

| Método | Resultado |
| --- | --- |
| `SparseTable::new(values: Vec<T>)` | Consome o vetor e constrói os níveis. Aceita vetor vazio. |
| `len()`, `is_empty()` | Número de elementos originais e condição de vazio. |
| `argmin(start, end) -> Option<usize>` | Índice **no vetor original** da primeira ocorrência do mínimo. |
| `query(start, end) -> Option<&T>` | Referência à mesma ocorrência. |

Ambas as consultas devolvem `None` para intervalos vazios, invertidos ou fora dos limites. A construção e as consultas usam `T: Ord`. A estrutura possui os valores e guarda apenas índices nas linhas, o que permite consultar tipos sem `Copy` ou `Clone`. A ordem relativa de `T` deve permanecer estável durante a vida da tabela, inclusive em tipos com mutabilidade interior.

## Construção e invariantes

Seja `A` o vetor de comprimento `n`. O nível `k` contém uma entrada para cada início possível de um bloco de largura `w = 2^k`. A entrada `P[k][i]` é o índice de menor par `(A[j], j)` entre `i <= j < i + w`. A ordem lexicográfica compara primeiro o valor e, em caso de empate, o índice. Denotamos por `melhor(a, b)` o índice do menor desses dois pares.

- Para `n = 0` não há níveis. Para `n > 0` há níveis de zero a `⌊log₂ n⌋`. O nível `k` tem exatamente `n - w + 1` entradas.
- Na base, `P[0][i] = i`. Cada intervalo contém um único elemento.
- Para `k > 0`, seja `h = w/2`. Então `P[k][i] = melhor(P[k-1][i], P[k-1][i+h])`. As duas metades são disjuntas e cobrem o bloco. Se cada uma indica seu primeiro mínimo, o menor dos dois pares é o primeiro mínimo do bloco inteiro. Por indução, o invariante vale em todas as linhas.

Para `A = [8, 3, 6, 1, 4, 1, 7, 2]`, os índices de cada linha aparecem na ordem das posições iniciais, a partir de zero.

| Nível | Largura | Índices armazenados, em ordem de início |
| ---: | ---: | --- |
| 0 | 1 | 0, 1, 2, 3, 4, 5, 6, 7 |
| 1 | 2 | 1, 1, 3, 3, 5, 5, 7 |
| 2 | 4 | 3, 3, 3, 3, 5 |
| 3 | 8 | 3 |

## Consulta e correção

Para um intervalo válido de comprimento `L`, calculamos `k = ⌊log₂ L⌋` e `w = 2^k`. Os blocos `[start, start+w)` e `[end-w, end)` cabem no intervalo pois `w <= L`. Sua união cobre todo o intervalo pois `L < 2w`. Pelo invariante, basta tomar o menor dos pares indicados por `P[k][start]` e `P[k][end-w]`. O mínimo é idempotente, ou seja, `min(x, x) = x`. Uma ocorrência examinada nos dois blocos conserva o mesmo par. Isso também resolve o caso de blocos idênticos quando `L` é uma potência de dois.

Na consulta `[2, 8)`, temos `L = 6` e `w = 4`. O bloco `[2, 6)` indica o índice 3 e o bloco `[4, 8)` indica o índice 5. Ambos têm valor 1, portanto `argmin` devolve 3. Se somássemos os blocos, a região comum `[4, 6)` acrescentaria indevidamente `4 + 1` ao total.

A implementação valida as extremidades antes de subtrair. Só chama `ilog2` com comprimento positivo. O expoente cabe no deslocamento de um `usize` porque é menor que `usize::BITS`. Na construção, `i <= n-w` implica `i+w/2 <= n-w/2`, último início possível no nível anterior. Na consulta, `end-w >= start` e ambos os inícios são no máximo `n-w`. Esses limites dispensam somar extremidades fornecidas pelo chamador.

## Custos e escolha da estrutura

No modelo de palavras de tamanho fixo, o acesso por índice e o logaritmo inteiro de um `usize` custam O(1). Para `n ≥ 2`, o total de índices é a soma de `n - 2^k + 1` para todos os níveis, ou Θ(n log n). Cada entrada após o nível zero usa uma comparação de candidatos. Se uma comparação de `T` custa até `C`, a construção custa O(n log n · (1 + C)) e a consulta válida O(1 + C), com O(1) de espaço auxiliar por consulta. Por exemplo, a comparação de duas strings pode examinar um prefixo longo.

Com comparações de custo unitário, a construção custa Θ(n log n) no melhor e no pior caso, qualquer que seja a ordem dos dados. Uma consulta custa Θ(1) no melhor e no pior caso, mesmo para o vetor inteiro. A consulta inválida termina antes de acessar a tabela. Tamanho e vazio custam Θ(1). Para `n = 0` e `n = 1`, construção e espaço da tabela de índices são constantes, com zero e um índice respectivamente. Além da tabela, retém-se o vetor recebido, inclusive sua capacidade e os recursos que pertencem a cada elemento.

| Estrutura | Preparação | Consulta | Atualizações |
| --- | --- | --- | --- |
| Varredura de uma fatia | Nenhum índice auxiliar | Θ(L) para o primeiro mínimo | Escrita pontual O(1) no vetor |
| Sparse Table | Θ(n log n) tempo e índices | Θ(1) para o primeiro mínimo | Alterar valores exige reconstruir esta tabela |
| Segment Tree para mínimo | Θ(n) tempo e espaço | O(log n) | O(log n) por posição |
| Fenwick Tree usual para somas | O(n) com construção linear e O(n) espaço | O(log n) para soma de intervalo | O(log n) por posição |

A Fenwick Tree aditiva obtém a soma de um intervalo pela diferença de dois prefixos. O mínimo não possui inversa para recuperar dessa forma o mínimo de um intervalo arbitrário. A Sparse Table favorece leituras repetidas após uma única preparação. Para poucas consultas ou dados em mudança, o custo de construir os níveis pode superar a economia nas consultas.

## Exemplo executável

O módulo pertence ao binário do projeto. Salve o bloco como `exemplo.rs` na raiz do repositório e execute `rustc --edition=2024 exemplo.rs -o /tmp/rmq-exemplo && /tmp/rmq-exemplo`.

```rust
#[path = "src/data_structures/mod.rs"]
pub mod data_structures;
use crate::data_structures::sparse_table::SparseTable;

fn main() {
    let temperaturas = SparseTable::new(vec![8, 3, 6, 1, 4, 1, 7, 2]);
    assert_eq!(temperaturas.query(2, 8), Some(&1));
    assert_eq!(temperaturas.argmin(2, 8), Some(3));
    assert_eq!(temperaturas.argmin(4, 8), Some(5));
    assert_eq!(temperaturas.query(3, 3), None);
}
```

## Referências

- Algorithms for Competitive Programming. *Sparse Table*, seções sobre pré-processamento, RMQ e idempotência. [Texto consultado](https://github.com/cp-algorithms/cp-algorithms/blob/main/src/data_structures/sparse-table.md)
- Rust Project. *Rust 1.100.1*, documentação e implementação de `ilog2` nos inteiros sem sinal. [Código-fonte oficial](https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/num/uint_macros.rs)
