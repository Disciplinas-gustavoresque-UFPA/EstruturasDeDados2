# Ordenação genérica: tipos, posse e contratos

Os algoritmos públicos estão em `estruturas_de_dados2::sorting`. O nome da
biblioteca vem de `[lib].name` no Cargo.toml; ele difere do nome do pacote.

| Função | Limite de tipo | Espaço auxiliar | Observação |
| --- | --- | --- | --- |
| insertion_sort | Ord + Copy | O(1) | Estável nesta implementação; move somente valores estritamente maiores |
| merge_sort | Ord + Copy | O(n), além da pilha O(log n) | A implementação atual não garante estabilidade entre chaves iguais |
| shell_sort | Ord | O(1) | Não estável; aceita valores próprios sem Copy |

Os limites assumem comparações e cópias de custo constante. Comparar strings
pode inspecionar vários bytes, então o número de comparações não equivale
automaticamente ao mesmo limite de tempo para qualquer tipo de entrada.

## Copy, Clone e empréstimo mutável

`Copy` permite copiar um valor implicitamente. `Clone` pode executar uma cópia
explícita com trabalho e alocação; ter Clone não implica ter Copy. Um `String`
possui um buffer e não é Copy. Portanto ele pode ser usado no Shell Sort, que
troca elementos, mas não satisfaz os limites atuais de insertion_sort ou
merge_sort.

```rust
use estruturas_de_dados2::sorting::shell_sort;
let mut nomes = ["uva", "abacate", "banana"].map(String::from);
shell_sort(&mut nomes);
assert_eq!(nomes, ["abacate", "banana", "uva"]);
```

Todos recebem `&mut [T]`: reorganizam a própria fatia, preservando os valores e
seu comprimento. Para preservar a entrada, o chamador pode clonar seu vetor
antes de ordenar; o custo dessa cópia pertence ao chamador. A biblioteca não
precisa assumir propriedade do vetor ou devolver outro vetor.

## Ord e chaves de comparação

`Ord` deve representar uma ordem total coerente com Eq e PartialOrd. Para um
registro que compara só a chave, Eq também deve comparar essa chave. O exemplo
executável inclui registros Copy com um campo de origem para demonstrar a
estabilidade da inserção, sem incluir esse campo no critério de comparação.

Dois valores podem ser iguais segundo a ordenação e ter metadados distintos.
Uma ordenação estável preserva a ordem relativa desses valores. Essa propriedade
depende da implementação, não do nome genérico do algoritmo: o merge_sort atual
escolhe o lado direito nos empates. Não se deve usar essa função supondo uma
garantia de estabilidade que ela não oferece.

`f64` implementa PartialOrd, mas não Ord por causa de NaN. Um exemplo com floats
usa a biblioteca padrão: `valores.sort_by(f64::total_cmp)`. Isso escolhe uma
ordem total, inclusive para NaN e os zeros com sinais diferentes; não se trata
de converter floats para inteiros ou ignorar os casos especiais.

## Como escolher e executar

Insertion Sort é simples e adaptativo para entradas pequenas ou quase
ordenadas: O(n) no melhor caso, O(n²) no pior. Merge Sort realiza O(n log n)
comparações e usa buffers. Shell Sort permite tipos sem Copy e usa os
intervalos de Knuth; consulte sua documentação de API para os limites.

O exemplo confere nomes String, estabilidade da inserção, Merge Sort com
extremos inteiros e ordenação total de floats:

```text
cargo run --locked --example ordenacao_generica
cargo test --locked --doc
```

Os exemplos de API do módulo sorting também são compilados como doctests.
Nenhuma implementação ou limite de tipo dos algoritmos foi alterado por este
guia.
