# Floyd–Warshall: menores distâncias entre todos os pares

Este guia explica o algoritmo de Floyd–Warshall do projeto: o que ele responde, como ele funciona (com um exemplo feito à mão, rodada por rodada), como usar o código e o que acontece nas situações estranhas. Não é preciso saber teoria dos grafos para acompanhar.

O código está em `src/floyd_warshall/`. Ele trabalha sobre o motor de grafos do projeto, o `graph_core` (`src/graph_core/`); a seção "Código reaproveitado" diz o que vem de lá.

## Para que serve

A pergunta é: **qual é o caminho mais barato de cada lugar até cada outro?** Por exemplo: num mapa de cidades ligadas por estradas, qual é a menor distância de cada cidade até cada outra, e por onde passar?

O Floyd–Warshall responde tudo de uma vez. Ele devolve uma tabela com a menor distância de cada vértice até cada outro e, para qualquer par, o caminho que realiza essa distância.

Ele aceita pesos negativos (por exemplo, um trecho que dá desconto em vez de custar). Se houver um ciclo de peso negativo, a "menor distância" deixa de existir, porque dar voltas no ciclo baixaria o custo sem parar; nesse caso, o algoritmo avisa com um erro.

| Algoritmo | Quando usar |
|---|---|
| Dijkstra | uma origem só, pesos sem valores negativos |
| Bellman–Ford | uma origem só, aceita pesos negativos |
| Floyd–Warshall | todas as origens de uma vez, aceita pesos negativos; grafos de até alguns milhares de vértices |

## O vocabulário

| Termo | O que significa |
|---|---|
| **Grafo** | Pontos (os **vértices**) ligados por linhas (as **arestas**). |
| **Direcionado** | Cada aresta tem um sentido: ir de 0 para 1 não quer dizer poder ir de 1 para 0. Num grafo **não direcionado**, cada aresta vale nos dois sentidos. |
| **Peso** | O custo de usar a aresta (distância, tempo, preço). Aqui é um `f64` e pode ser negativo. |
| **Caminho** | Uma sequência de vértices em que cada um tem aresta para o seguinte. O peso do caminho é a soma dos pesos das suas arestas. |
| **Menor distância**, d(i, j) | O menor peso entre todos os caminhos de i até j. Sem caminho, é ∞ (infinito). |
| **Ciclo** | Um caminho que volta ao vértice de onde saiu. **Ciclo negativo**: um ciclo cuja soma dos pesos é menor que zero. |
| **Parada** (vértice intermediário) | Um vértice no meio do caminho, que não é nem a origem nem o destino. |
| **Rodada k** | A etapa em que o algoritmo passa a aceitar o vértice k como parada. |
| **Predecessor** | O vértice que vem logo antes do destino no menor caminho. Guardando o predecessor de cada par, dá para remontar qualquer caminho de trás para a frente. |
| **Θ(n³)** | O tempo cresce como o cubo do número de vértices: dobrar n multiplica o tempo por 8. |

## A ideia

Numere os vértices de 0 a n − 1. A tabela começa com o custo direto: 0 na diagonal (ficar parado não custa nada), o peso da aresta quando ela existe e ∞ no resto.

Depois vêm n rodadas. Na rodada k, para cada par (i, j), o algoritmo pergunta: **ir de i até k e depois de k até j sai mais barato do que o melhor caminho conhecido de i até j?** Se sim, troca:

```text
d[i][j] ← mínimo( d[i][j],  d[i][k] + d[k][j] )
```

**Por que funciona.** Depois da rodada k, d[i][j] é o peso do menor caminho de i até j que só faz paradas nos vértices 0, 1, …, k. Na rodada k, o melhor caminho com paradas em 0…k tem duas possibilidades:

- não passa por k, e então já estava na tabela;
- passa por k uma vez só, e então é um caminho de i até k seguido de um caminho de k até j, os dois com paradas só em 0…k − 1, que também já estavam na tabela.

Depois da última rodada, qualquer parada é permitida: a tabela tem as menores distâncias.

No livro (Cormen et al., seção 25.2), os vértices vão de 1 a n, e cada rodada tem a sua própria tabela. Aqui os vértices começam em 0, como os `NodeId` do `graph_core`, e o código usa **uma tabela só, atualizada no lugar**. Isso dá o mesmo resultado porque, na rodada k, a linha k e a coluna k não mudam (sem ciclo negativo, passar por k para chegar a k não encurta nada). Assim a memória fica em n² casas, em vez de uma tabela por rodada.

Para remontar os caminhos, o código guarda também a **tabela de predecessores** (Π, no livro): pred[i][j] é o vértice que vem logo antes de j no menor caminho de i até j. Quando a rodada k melhora d[i][j], o caminho novo termina com o trecho de k até j, então o predecessor passa a ser pred[k][j].

## Como o código funciona

```text
grafo com pesos f64
        │
        ▼
 conferir os pesos ──── NaN ou ±∞? → InvalidWeight
        │               soma grande demais? → WeightsTooLarge
        ▼
 montar as duas tabelas n × n ──── memória recusada? → TooManyNodes
        │
        ▼
 rodadas k = 0, 1, …, n − 1 ──── ao fim de cada uma: alguma diagonal negativa?
        │                        sim → NegativeCycle (para na hora)
        ▼
 ShortestPaths: distance, path, distances_from
```

## Exemplo resolvido à mão

Um grafo direcionado com 4 vértices e uma aresta negativa:

| De | Para | Peso |
|---|---|---|
| 0 | 1 | 4 |
| 0 | 2 | 1 |
| 1 | 2 | −1 |
| 1 | 3 | 1 |
| 2 | 1 | 2 |
| 2 | 3 | 5 |
| 3 | 0 | 3 |

**Início: o custo direto.** A linha é a origem, e a coluna é o destino.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | 0 | 4 | 1 | ∞ |
| **1** | ∞ | 0 | −1 | 1 |
| **2** | ∞ | 2 | 0 | 5 |
| **3** | 3 | ∞ | ∞ | 0 |

**Rodada k = 0: pode parar no 0.** Só o 3 chega ao 0 (custo 3), então só a linha 3 pode mudar. Do 0 se vai ao 1 (4) e ao 2 (1):

- 3 → 1: 3 + 4 = 7, melhor que ∞;
- 3 → 2: 3 + 1 = 4, melhor que ∞.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | 0 | 4 | 1 | ∞ |
| **1** | ∞ | 0 | −1 | 1 |
| **2** | ∞ | 2 | 0 | 5 |
| **3** | 3 | **7** | **4** | 0 |

**Rodada k = 1: pode parar no 1.** Do 1 se vai ao 2 (−1) e ao 3 (1):

- 0 → 3: 4 + 1 = 5, melhor que ∞;
- 2 → 3: 2 + 1 = 3, melhor que 5;
- 0 → 2 pelo 1 daria 4 + (−1) = 3, pior que 1: fica como está.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | 0 | 4 | 1 | **5** |
| **1** | ∞ | 0 | −1 | 1 |
| **2** | ∞ | 2 | 0 | **3** |
| **3** | 3 | 7 | 4 | 0 |

**Rodada k = 2: pode parar no 2.** Do 2 se vai ao 1 (2) e ao 3 (3, desde a rodada anterior):

- 0 → 1: 1 + 2 = 3, melhor que 4;
- 0 → 3: 1 + 3 = 4, melhor que 5;
- 3 → 1: 4 + 2 = 6, melhor que 7.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | 0 | **3** | 1 | **4** |
| **1** | ∞ | 0 | −1 | 1 |
| **2** | ∞ | 2 | 0 | 3 |
| **3** | 3 | **6** | 4 | 0 |

**Rodada k = 3: pode parar no 3.** Do 3 se vai ao 0 (3), ao 1 (6) e ao 2 (4); só as idas ao 0 melhoram:

- 1 → 0: 1 + 3 = 4, melhor que ∞;
- 2 → 0: 3 + 3 = 6, melhor que ∞.

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | 0 | 3 | 1 | 4 |
| **1** | **4** | 0 | −1 | 1 |
| **2** | **6** | 2 | 0 | 3 |
| **3** | 3 | 6 | 4 | 0 |

Esta é a resposta. A diagonal terminou toda em 0, então não há ciclo negativo.

**Os caminhos.** A tabela de predecessores, no fim, é:

| | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| **0** | — | 2 | 0 | 1 |
| **1** | 3 | — | 1 | 1 |
| **2** | 3 | 2 | — | 1 |
| **3** | 3 | 2 | 0 | — |

Para remontar o caminho de 0 até 3, lê-se a linha 0 de trás para a frente: o predecessor de 3 é o 1; o de 1 é o 2; o de 2 é o 0, a origem. O caminho é **0 → 2 → 1 → 3**, com peso 1 + 2 + 1 = 4, a distância da tabela.

As distâncias e os caminhos deste exemplo são conferidos nos testes `guide_example_distances` e `guide_example_paths`, em `tests.rs`.

## Pesos negativos e ciclos negativos

Pesos negativos não atrapalham, desde que não formem um ciclo negativo. No exemplo, a aresta 1 → 2 custa −1, mas nenhum ciclo do grafo fica negativo: o mais barato, 1 → 2 → 1, custa −1 + 2 = 1.

Com um ciclo negativo, a menor distância não existe: cada volta a mais no ciclo baixa o custo. O algoritmo percebe isso olhando a diagonal ao fim de cada rodada. Sem ciclo negativo, a diagonal fica toda em 0. Se algum d[v][v] fica negativo, existe um jeito de sair de v e voltar a v com custo negativo. O código para nessa mesma rodada e devolve `FloydWarshallError::NegativeCycle { node }`, com o vértice de menor número em que isso aconteceu.

Parar na primeira rodada em que isso acontece garante que `node` está no próprio ciclo. Num ciclo, o vértice de maior número volta a si mesmo com custo negativo assim que os outros vértices do ciclo já foram usados como intermediários. Um vértice de fora, que só vai e volta pelo ciclo, precisa usar todos eles como intermediários, inclusive esse de maior número, e por isso só chegaria lá numa rodada posterior.

Dois cuidados:

- **Grafo não direcionado:** uma aresta sem direção com peso negativo já forma um ciclo negativo, porque ir e voltar por ela custa duas vezes o peso. Por exemplo, uma aresta de peso −1 entre 0 e 1 dá o erro já na rodada 0, com `node` = 1.
- **Números enormes no meio da conta:** se o algoritmo continuasse depois de um ciclo negativo, os números da tabela poderiam ficar cada vez mais negativos, até −∞. É um fato conhecido (Hougardy, 2010). Como o código para na rodada em que o ciclo aparece, isso não acontece: até ali, nenhum vértice volta a si mesmo com custo negativo, e nenhuma conta passa da metade do maior `f64`. O teste `negative_cycle_with_huge_weights_stops_before_overflow` confere um caso com pesos enormes.

## Como usar no código

O módulo `floyd_warshall` está declarado no `src/lib.rs`, ao lado do `graph_core`. Um exemplo:

```rust
use estruturas_de_dados2::floyd_warshall::{FloydWarshallError, floyd_warshall};
use estruturas_de_dados2::graph_core::Graph;

let mut graph = Graph::new_directed();
let a = graph.add_node("A");
let b = graph.add_node("B");
let c = graph.add_node("C");
graph.add_edge(a, b, 4.0).unwrap();
graph.add_edge(a, c, 1.0).unwrap();
graph.add_edge(c, b, 2.0).unwrap();

match floyd_warshall(&graph) {
    Ok(paths) => {
        println!("{:?}", paths.distance(a, b)); // Some(3.0)
        println!("{:?}", paths.path(a, b)); // Some([NodeId(0), NodeId(2), NodeId(1)])
        println!("{:?}", paths.distance(b, a)); // None: não há caminho de B até A
        println!("{:?}", paths.distances_from(a)); // Some([0.0, 3.0, 1.0])
    }
    Err(FloydWarshallError::NegativeCycle { node }) => {
        println!("ciclo negativo passando por {node}")
    }
    Err(error) => println!("{error}"),
}
```

| Função ou tipo | Arquivo | O que faz |
|---|---|---|
| `floyd_warshall(&grafo)` | `algorithm.rs` | calcula tudo e devolve `Result<ShortestPaths, FloydWarshallError>` |
| `distance(origem, destino)` | `shortest_paths.rs` | a menor distância, ou `None` se não há caminho |
| `path(origem, destino)` | `shortest_paths.rs` | um menor caminho, como a lista dos vértices |
| `distances_from(origem)` | `shortest_paths.rs` | a linha inteira da tabela (∞ quer dizer "sem caminho") |
| `node_count()` | `shortest_paths.rs` | o número de vértices |
| `FloydWarshallError` | `error.rs` | os erros, cada um com uma mensagem em português |
| `MAX_TOTAL_ABS_WEIGHT` | `algorithm.rs` | o limite da soma dos pesos em valor absoluto (`f64::MAX / 4`) |

Todos os erros têm uma mensagem em português, que diz o problema e onde ele está: `println!("{error}")`.

## Situações especiais

**Viram erro**, sem derrubar o programa:

| Situação | Erro | Mensagem (resumida) |
|---|---|---|
| peso `NaN`, `+∞` ou `−∞` | `InvalidWeight` | peso inválido na aresta EdgeId(1): NaN; o peso precisa ser um número finito |
| soma dos pesos em valor absoluto acima de `f64::MAX / 4` | `WeightsTooLarge` | … as somas do algoritmo poderiam estourar o f64 |
| tabelas n × n que o sistema não consegue reservar | `TooManyNodes` | grafo grande demais: … a tabela n × n não cabe na memória |
| ciclo negativo | `NegativeCycle` | há um ciclo de peso negativo: o vértice NodeId(0) sai e volta a si mesmo com custo negativo … |
| aresta negativa em grafo não direcionado | `NegativeCycle` | a mesma do ciclo negativo: ir e voltar já é um ciclo negativo |

Os pesos são conferidos antes de reservar a memória das tabelas. Quando há mais de um peso inválido, o erro aponta o primeiro, na ordem das arestas do grafo.

Uma ressalva sobre a memória: num computador de 64 bits, o sistema pode aceitar a reserva mesmo sem ter toda essa memória livre. Aí a falta só aparece ao preencher as tabelas, e o programa pode ser encerrado pelo próprio sistema. Em grafos grandes, vale fazer a conta antes (veja a seção Limitações e próximos passos).

**Funcionam normalmente:**

| Situação | O que acontece |
|---|---|
| grafo vazio (0 vértices) | resultado vazio; qualquer consulta dá `None` |
| um vértice só | a distância dele até ele mesmo é 0 |
| vértice sem caminho até outro | `distance` e `path` dão `None`; `distances_from` mostra ∞ |
| `NodeId` que não existe no grafo (de outro grafo, por exemplo) | `None`, nunca um `panic` |
| caminho de um vértice até ele mesmo | só o próprio vértice, com distância 0 |
| ciclo de peso exatamente zero | é aceito, porque não é negativo |
| peso `-0.0` | vale como 0; não vira ciclo negativo |
| mudar o grafo depois de calcular | o resultado não muda: é uma fotografia do grafo naquele momento |
| pesos decimais | a distância é a soma feita pelo computador: com pesos 0,1 e 0,2, dá 0,30000000000000004 |
| pesos enormes, mas dentro do limite (como 10³⁰⁷) | funcionam; as somas não estouram |

## Complexidade

Com n vértices e m arestas:

| Etapa | Tempo | Memória |
|---|---|---|
| conferir os pesos | O(m) | O(1) |
| montar as tabelas | Θ(n² + m) | Θ(n²): distâncias e predecessores, 12 bytes por par |
| as n rodadas | Θ(n³) no pior caso; Θ(n²) no melhor | nada além das tabelas |
| conferir a diagonal ao fim de cada rodada | Θ(n) por rodada, Θ(n²) no total | O(1) |
| `distance`, `distances_from`, `node_count` | O(1) | O(1) |
| `path` | O(tamanho do caminho), no máximo O(n) | o próprio caminho |

Como m ≤ n², o total é **Θ(n³) no pior caso e Θ(n²) no melhor caso**, com memória **Θ(n²)**.

- **Pior caso:** todos chegam a todos desde a primeira rodada, como num grafo completo. Cada rodada faz as n × n contas.
- **Melhor caso:** um grafo sem arestas. Na rodada k, o código pula a linha de i quando i ainda não chega a k, porque passar por k não ajuda ninguém. Sem arestas, ninguém chega a ninguém, e cada rodada só examina a linha do próprio k.
- **Com ciclo negativo:** o código para ao fim da rodada em que o ciclo aparece. Se ele aparece cedo, sobram poucas rodadas: num grafo de 2.000 vértices em que todos chegam a todos e o ciclo aparece na rodada 1, a resposta saiu em 9 ms, contra 4,2 s fazendo todas as rodadas.

Tempos medidos, dobrando n (compilação `--release`, num computador pessoal com processador Apple M5; cada tempo é a mediana de várias repetições):

| n | Melhor caso (sem arestas) | Pior caso (grafo completo) |
|---|---|---|
| 250 | 0,09 ms | 5,9 ms |
| 500 | 0,29 ms (× 3,2) | 45 ms (× 7,5) |
| 1.000 | 1,1 ms (× 3,9) | 0,34 s (× 7,7) |
| 2.000 | 6,0 ms (× 5,2) | 2,7 s (× 7,9) |

No pior caso, cada vez que n dobra, o tempo fica cerca de 8 vezes maior (2³), como prevê o Θ(n³). No melhor caso, a razão ficou entre 3,2 e 5,2, em torno das 4 vezes (2²) do Θ(n²).

## Testes e validação

Os testes ficam em `src/floyd_warshall/tests.rs`:

| Grupo | O que conferem |
|---|---|
| exemplos | as 25 distâncias e alguns caminhos do grafo de 5 vértices do capítulo 25 do Cormen, e o exemplo deste guia |
| casos de borda | grafo vazio, um vértice, falta de caminho, `NodeId` de fora do grafo, caminho até o próprio vértice, grafo não direcionado, mudança no grafo depois do cálculo |
| melhor e pior caso | grafo sem arestas (n = 40) e grafo completo (n = 30), em que todo menor caminho anda um vértice de cada vez |
| erros | cada erro da tabela acima, inclusive o primeiro peso inválido, os pesos perto do limite e o ciclo negativo com pesos enormes. Quando há ciclo negativo, o vértice informado é conferido: ele está no ciclo, e não só ligado a ele |
| comparação com outros métodos | 500 grafos pseudoaleatórios (semente fixa, até 7 vértices, direcionados ou não, com pesos negativos). Cada distância é comparada com a do Bellman–Ford; cada caminho é conferido aresta por aresta; e a presença de ciclo negativo é comparada com uma busca por todos os ciclos, que também confere que o vértice informado está num ciclo negativo |
| grafo maior | 150 vértices e cerca de 2.250 arcos, uns 700 deles negativos, mas sem ciclo negativo. As distâncias de todos os pares são comparadas com as do Bellman–Ford, e cada caminho é conferido. A semente foi escolhida para que todo vértice fique no meio de algum menor caminho: se o código pulasse qualquer rodada, o teste falharia |

A semente fixa faz o teste pseudoaleatório dar sempre o mesmo resultado, em qualquer computador. Para rodar:

```text
cargo test floyd_warshall
```

## Limitações e próximos passos

- **Memória Θ(n²):** as duas tabelas ocupam 12 bytes por par de vértices (8 da distância e 4 do vértice anterior, guardado como o número do vértice mais 1, com o 0 para "nenhum"): com 10.000 vértices, cerca de 1,2 GB. Em grafos grandes com poucas arestas, rodar o Dijkstra a partir de cada vértice (ou o algoritmo de Johnson, quando há pesos negativos) é mais rápido; e, se só interessam algumas origens, basta rodá-lo a partir delas.
- **Arredondamento:** com pesos decimais, as contas seguem o arredondamento do computador. Por isso, um ciclo de peso exatamente zero com pesos de tamanhos muito diferentes (como 1 e 10⁻¹⁶) pode ser acusado como negativo. Com pesos inteiros cuja soma em valor absoluto não passa de 2⁵³ (cerca de 9 × 10¹⁵), isso não acontece: as distâncias saem exatas.
- **Ciclo negativo:** o código informa um vértice do ciclo, mas não devolve o ciclo em si.
- **Só pesos `f64`:** o grafo precisa ter pesos `f64`; outro tipo de peso precisa ser convertido antes.
- **Medidas da rede**, como o diâmetro e a centralidade de proximidade, podem ser calculadas a partir da tabela de distâncias, num próximo passo.

## Código reaproveitado

| De onde | O quê | Como é usado |
|---|---|---|
| Motor de grafos, `src/graph_core/` (DharioNewbery, PR #129) | `Graph`, `NodeId`, `EdgeId` | o algoritmo recebe um `Graph<N, f64>` e percorre as arestas com `edges()`; os vértices e as arestas nos resultados e nos erros são os `NodeId` e `EdgeId` do motor |

Ideias aproveitadas, sem copiar código:

- **A forma de consultar o resultado e o erro de peso inválido** seguem o Dijkstra que o DharioNewbery está fazendo no ramo `feat/graph-algorithms`: `distance` devolve `Option<f64>`, a lista de distâncias usa ∞ para "sem caminho", e o erro de peso inválido é `InvalidWeight { edge, weight }`. Assim os dois algoritmos ficam parecidos de usar.
- **A organização deste guia** segue o guia da regressão linear simples, em `docs/estatistica/regressao_linear_simples.md`.

## Referências

- Cormen, T. H.; Leiserson, C. E.; Rivest, R. L.; Stein, C. *Introduction to Algorithms*. 3. ed. MIT Press, 2009. Capítulo 25 (caminhos mínimos entre todos os pares), seção 25.2 (o algoritmo de Floyd–Warshall).
- Floyd, R. W. Algorithm 97: Shortest Path. *Communications of the ACM*, v. 5, n. 6, p. 345, 1962.
- Hougardy, S. The Floyd–Warshall algorithm on graphs with negative cycles. *Information Processing Letters*, v. 110, p. 279–281, 2010.
- Warshall, S. A Theorem on Boolean Matrices. *Journal of the ACM*, v. 9, n. 1, p. 11–12, 1962.
