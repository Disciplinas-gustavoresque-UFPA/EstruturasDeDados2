# Rabin–Karp: busca exata com hash deslizante

A função encontra todas as ocorrências de um padrão em um texto. Em vez de comparar o padrão inteiro em cada posição, calcula um hash do padrão e da janela atual. Se os hashes coincidirem, compara os bytes para confirmar. Assim, uma colisão pode aumentar o trabalho, mas nunca cria uma ocorrência falsa.

Contribuição proposta na [issue #99](https://github.com/Disciplinas-gustavoresque-UFPA/EstruturasDeDados2/issues/99).

## API e convenções

```rust
use estruturas_de_dados_2::searching::rabin_karp;

assert_eq!(rabin_karp("banana", "ana"), vec![1, 3]);
assert_eq!(rabin_karp("🦀🦀🦀", "🦀🦀"), vec![0, 4]);
```

A função é exportada pela biblioteca do pacote, declarada em `src/lib.rs`. Os exemplos executáveis usam essa API pública.

- API: `rabin_karp(text: &str, pattern: &str) -> Vec<usize>`.
- Os resultados são posições em **bytes**, crescentes, incluindo sobreposições.
- Padrão vazio retorna `[]`, inclusive quando o texto é vazio.
- Padrão maior que o texto retorna `[]`.
- A comparação distingue maiúsculas/minúsculas e não normaliza Unicode. `é` e `e` seguido de acento combinante são sequências diferentes.
- Texto e padrão são emprestados, sem cópias internas ou alterações.

## Hash e atualização da janela

Com base B = 257 e módulo primo Q = 1.000.000.007:

```text
H(b0 … b(m-1)) = (b0·B^(m-1) + … + b(m-1)) mod Q
P = B^(m-1) mod Q
H_proximo = ((H_atual − byte_saida·P)·B + byte_entrada) mod Q
```

O código adiciona Q antes da subtração modular para evitar valores negativos. Os parâmetros fixos limitam o maior intermediário a menos de `2·Q·B + 256`, que cabe em `u64`; o comportamento não depende de overflow em release. O peso P é calculado uma vez, em O(m). Cada deslocamento atualiza o hash em O(1), sem recalcular a janela inteira.

O hash não é criptográfico. A correção vem da comparação exata após igualdade dos hashes, não da suposição de que colisões sejam impossíveis. O teste inclui uma colisão real: `CwF0leGy` e `kAYzxuVy` têm hash 816.798.586 e bytes diferentes.

## Complexidade

Se n é o número de bytes do texto, m o do padrão, c o número de janelas cujo hash coincide e k o número de ocorrências:

| Etapa | Custo |
| --- | --- |
| Preparar hashes e potência | O(m) |
| Deslocar as janelas | O(n) |
| Confirmar candidatos | Até O(c·m) |
| Total | O(n + m + c·m) |
| Espaço auxiliar | O(1) |
| Vetor de saída | O(k) |

Com poucas verificações, o custo é O(n + m). O pior caso é O(n·m): tanto colisões quanto muitas ocorrências verdadeiras podem exigir comparar m bytes em muitas posições. A escolha determinística dos parâmetros não dá garantia probabilística contra entradas adversariais. Padrão vazio ou maior que o texto tem retorno antecipado O(1).

## Executar no terminal

Na raiz do projeto, com Rust estável e Cargo instalados:

```sh
cargo run --example rabin_karp
cargo run --example rabin_karp -- "banana" "ana"
cargo run --example rabin_karp -- "🦀🦀🦀" "🦀🦀"
```

O primeiro exemplo imprime `[1, 3]`; o de emojis imprime `[0, 4]`. O programa chama a API pública da biblioteca; não copia nem inclui o arquivo-fonte do algoritmo.

## Testar

```sh
cargo test searching::rabin_karp
cargo test --release searching::rabin_karp
cargo test --all-targets
cargo test --release --all-targets
```

Os testes conferem início/meio/fim, igualdade total, ausência, entradas vazias, sobreposição, acentos, emojis de quatro bytes, zeros internos, normalização e caixa, uma colisão real e textos grandes. Um oráculo independente usa fronteiras de caracteres e `starts_with`, sem hash: são comparados 16.065 pares exaustivos pequenos e 2.000 casos determinísticos com UTF-8 misto.

A organização atual do repositório declara `searching` tanto na biblioteca quanto no binário. Por isso os 15 testes de Rabin–Karp aparecem em ambos os alvos; são os mesmos casos, não testes únicos adicionais. Os exemplos importam a biblioteca e não repetem esses testes.

## Experimento de tempo reproduzível

O exemplo de benchmark usa `std::time::Instant`, sem dependências novas. Gera entradas fora da medição, verifica a resposta com busca exaustiva e imprime CSV:

```sh
cargo run --release --example rabin_karp_bench -- 100000 5
cargo run --release --example rabin_karp_bench -- 1000000 5
```

Os argumentos são o tamanho solicitado em bytes e o número de repetições, ambos positivos. No caso UTF-8, o tamanho é arredondado para baixo ao número de blocos completos de oito bytes; o CSV informa o tamanho efetivo. Os casos incluem prefixos longos sem ocorrência, muitas ocorrências e UTF-8. A ordem de execução dos dois algoritmos é alternada entre as repetições. Cada busca medida inclui alocação e descarte do vetor de saída; não inclui geração das entradas nem verificação de correção.

A referência usa janelas de bytes da biblioteca padrão, inclusive sobreposições. Ela não é KMP nem uma implementação dos colegas. A média de tempo é uma observação daquela máquina, tamanho, entrada, compilador e perfil: não há teste com limite de duração nem promessa de que Rabin–Karp será sempre mais rápido. Repita com a mesma máquina e configuração e use vários tamanhos para estudar o comportamento; cronômetros não demonstram, sozinhos, a complexidade assintótica.

### Medições de exemplo

Execuções no ambiente Cloud Linux x86_64, em 26/11/2026, com Rust/Cargo 1.100.0, perfil release e cinco repetições por caso. Os CSVs originais estão em [100 mil bytes](resultados/rabin_karp-100k.csv) e [um milhão de bytes](resultados/rabin_karp-1m.csv). São resultados desse ambiente, não medições feitas no computador Windows do autor.

| Caso | Bytes de texto | Rabin–Karp, média em ms | Referência, média em ms |
| --- | --- | --- | --- |
| Prefixo sem ocorrência | 100.000 | 0,381 | 0,315 |
| Prefixo sem ocorrência | 1.000.000 | 3,815 | 3,028 |
| Muitas ocorrências | 100.000 | 0,500 | 0,345 |
| Muitas ocorrências | 1.000.000 | 4,871 | 3,416 |
| UTF-8 | 100.000 | 0,370 | 0,308 |
| UTF-8 | 1.000.000 | 3,796 | 2,947 |

Nessas entradas, a referência foi mais rápida. Portanto, o experimento não demonstra ganho de velocidade desta implementação de Rabin–Karp. O hash modular e a confirmação de candidatos acrescentam trabalho; a referência usa comparações de slices que o compilador pode otimizar. Para um padrão de tamanho fixo, os dois métodos podem apresentar crescimento aproximadamente linear com n, inclusive no caso de muitas ocorrências. Esses dois tamanhos e a média de cinco repetições não demonstram o pior caso quando n e m crescem juntos nem justificam uma conclusão universal de desempenho.
