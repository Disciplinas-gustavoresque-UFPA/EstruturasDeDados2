# Algoritmo Z: casamento exato de cadeias

O algoritmo Z calcula, para cada posição `i` de uma sequência, o tamanho do maior prefixo que coincide com a sequência iniciada em `i`. A implementação adota `Z[0] = 0`.

Por exemplo, para `aaaaa` o vetor Z é `[0, 4, 3, 2, 1]`.

## Funcionamento

A função `z_function` mantém uma janela `[left, right)` na qual os elementos já foram reconhecidos como iguais ao prefixo. Ao calcular `Z[i]`, ela reutiliza uma correspondência previamente conhecida, se `i` estiver dentro da janela, e só faz novas comparações a partir da fronteira ainda não explorada.

Para localizar um padrão `P` dentro de um texto `T`, `z_search` monta conceitualmente a sequência `P + separador + T`. Se o valor Z de uma posição do texto for pelo menos o comprimento de `P`, há uma ocorrência naquela posição. O código não usa um byte arbitrário como separador: `Some(byte)` representa os bytes reais e `None` representa a separação, sem risco de colisão.

O resultado contém **índices em bytes**, inclusive para textos UTF-8. Quando o padrão é vazio, a busca retorna os limites válidos de caracteres Unicode (incluindo o fim do texto).

## Complexidade

Se `n` é o comprimento em bytes do texto e `m` o comprimento em bytes do padrão:

- `z_function`: **O(n)** de tempo e espaço para uma sequência de `n` elementos.
- `z_search`: **O(n + m)** de tempo e espaço, considerando também o vetor de resultados (no máximo `n + 1` posições).

A janela Z impede que as expansões repitam trabalho já confirmado: o limite direito só avança, de modo que o número total de comparações é linear.

## Exemplos

```rust
use estruturas_de_dados_2::searching::{z_function, z_search};

assert_eq!(z_function(b"aaaaa"), vec![0, 4, 3, 2, 1]);
assert_eq!(z_search("banana", "ana"), vec![1, 3]);
assert_eq!(z_search("aaaaa", "aa"), vec![0, 1, 2, 3]);
assert_eq!(z_search("🦀🦀🦀", "🦀🦀"), vec![0, 4]);
```

## Testes propostos

Os testes incluem entradas vazias, casos com sobreposição, Unicode, caracteres nulos, sequências repetitivas longas e comparação exaustiva com implementações de referência mais simples. A bateria exaustiva usa todos os textos formados por `a` e `b` de tamanho de 0 a 6 e todos os padrões de tamanho de 0 a 4.

Execute no repositório:

```text
cargo fmt --all -- --check
cargo test z_algorithm
cargo test --doc
cargo clippy --all-targets -- -D warnings
cargo test --release z_algorithm
```
