# Bootstrap

Este guia explica o bootstrap do projeto: a pergunta que ele responde, como cada número é calculado (com um exemplo feito à mão), como usar o código, e o que acontece nas situações estranhas. Não é preciso saber estatística para acompanhar.

O código está em `src/statistics/bootstrap/`. Ele reaproveita a média, o desvio padrão e os quantis do módulo de estatística descritiva (`src/statistics/`); a seção "Código reaproveitado" lista tudo o que vem de outras partes do projeto.

## Para que serve

Quase todo número calculado a partir de uma amostra tem a mesma fraqueza: **com outra amostra, ele daria outro valor**. A pergunta do bootstrap é: **quanto?**

Exemplo: 7 ratos receberam um tratamento e viveram 94, 197, 16, 38, 99, 141 e 23 dias. A média é 86,86 dias. Se repetíssemos o experimento com outros 7 ratos, a média poderia sair 60? 120? Sabendo quanto ela costuma variar, sabemos quanto confiar no 86,86.

Para a média existe uma fórmula pronta. Para a mediana, um quantil, o coeficiente de variação ou uma medida inventada por quem analisa os dados, muitas vezes não existe fórmula simples. O bootstrap troca a fórmula pelo computador e funciona do mesmo jeito para **qualquer** estatística.

Ele entrega três respostas:

1. **Erro padrão:** quanto a estimativa costuma variar de uma amostra para outra.
2. **Viés:** se a estimativa tende a errar mais para um lado.
3. **Intervalo de confiança:** uma faixa de valores plausíveis para o valor verdadeiro.

## A ideia em uma frase

**Tratar a amostra como se fosse a população e sortear dela muitas amostras novas.**

O ideal seria colher muitas amostras da população e ver como a estimativa varia, mas isso é caro ou impossível. A amostra que temos é a melhor imagem da população que conhecemos. Então o computador faz o papel da natureza: sorteia, da própria amostra, muitas listas do mesmo tamanho (as **reamostras**) e calcula a estatística em cada uma (as **réplicas**).

```text
Mundo real (não dá para repetir)            Mundo do bootstrap (o computador repete)

população ─► amostra ─► estimativa θ̂        amostra ─► reamostra 1 ─► réplica θ̂*₁
                                                    ─► reamostra 2 ─► réplica θ̂*₂
                                                    ─► ...
                                                    ─► reamostra B ─► réplica θ̂*_B

Quanto θ̂ varia entre amostras  ≈  quanto as réplicas θ̂*₁, ..., θ̂*_B variam entre si
```

O sorteio é **com reposição**: cada valor sorteado "volta para a urna" e pode sair de novo. Por isso uma reamostra costuma repetir alguns valores e deixar outros de fora, e é assim que ela imita uma amostra diferente.

## O vocabulário

| Termo | O que significa |
|---|---|
| **Amostra**, n | A lista de dados que temos, com n valores. Ex.: os 7 tempos dos ratos. |
| **Estatística** | O número calculado a partir de uma lista: média, mediana, desvio padrão... |
| **θ̂ ("teta chapéu")** | A estatística calculada na amostra. O chapéu indica **estimativa**: é o nosso palpite para o valor verdadeiro θ, que não conhecemos. |
| **Reamostra** | Uma lista de n valores sorteados **com reposição** da amostra. |
| **Réplica**, θ̂*_b | A estatística calculada na reamostra número b. A estrela indica "do mundo do bootstrap". |
| **B** | Quantas reamostras são sorteadas. |
| **θ̄* ("teta barra estrela")** | A média das B réplicas. |
| **Erro padrão**, EP | O desvio padrão das réplicas: quanto a estimativa "balançaria" com outra amostra. |
| **Viés** | θ̄* − θ̂: a média das réplicas menos a estimativa. Perto de 0, a estimativa não tende a errar para um lado. |
| **Intervalo percentil** | Os limites que deixam de fora as réplicas mais extremas. Com confiança de 95%, de 2,5% a 97,5% das réplicas. |
| **Confiança** e **α** | A confiança do intervalo (ex.: 0,95). α = 1 − confiança é a parte que fica de fora (0,05), metade de cada lado. |
| **Semente** | O número que inicia os sorteios. Mesma semente, mesmos sorteios: o resultado pode ser repetido em qualquer computador. |
| **Bootstrap ideal** | Usar **todas** as nⁿ reamostras possíveis em vez de B sorteadas. Só dá para fazer com n pequeno; serve de gabarito nos testes. |

## Como o bootstrap funciona

```text
1. θ̂ = estatística(amostra)
2. Repita B vezes (b = 1, ..., B):
     sorteie n posições, com reposição, e monte a reamostra com os valores
     dessas posições;
     θ̂*_b = estatística(reamostra)
3. Resuma as B réplicas:
     θ̄*           = média das réplicas
     erro padrão   = √( Σ (θ̂*_b − θ̄*)² ÷ (B − 1) )
     viés          = θ̄* − θ̂
     intervalo     = [quantil α/2 das réplicas ; quantil 1 − α/2 das réplicas]
```

O erro padrão é o desvio padrão de sempre, aplicado às réplicas (por isso divide por B − 1). Os quantis seguem a mesma regra da função `quantile` do módulo, explicada no `README.md` de `src/statistics/`. Os dois limites saem de uma única cópia das réplicas.

**Qual intervalo.** Este é o **intervalo percentil**, o mais simples: os limites são os próprios quantis das réplicas. Existem variantes mais elaboradas, como o **BCa** (que corrige o viés e a assimetria das réplicas) e o **bootstrap-t**, que costumam acertar melhor a confiança anunciada em amostras pequenas. Elas não estão nesta versão (veja "Limitações e próximos passos").

**Os sorteios são feitos à mão**, sem pacote pronto (arquivo `random.rs`):

- O **gerador SplitMix64** produz, a partir da semente, uma sequência de números inteiros que parece sorteada, mas é sempre a mesma para a mesma semente.
- Cada número vira uma **posição** de 0 a n − 1. O jeito óbvio, o resto da divisão por n, favorece um pouco as primeiras posições, porque a quantidade de números possíveis (2⁶⁴) quase nunca é múltipla de n. Então os números da "sobra" do fim são descartados e sorteados de novo, e todas as posições ficam com a mesma chance. A documentação de `uniform_index`, em `random.rs`, mostra isso com um exemplo pequeno.

## Exemplo resolvido à mão

Amostra: **[2, 4, 9]**, n = 3. Estatística: a **média**, θ̂ = (2 + 4 + 9) ÷ 3 = **5**. Para caber na página, só **B = 5** reamostras, com a semente padrão (2026). As posições contam a partir de 0: a posição 0 é o 2, a 1 é o 4 e a 2 é o 9.

| b | posições sorteadas | reamostra | réplica (média) |
|---|---|---|---|
| 1 | 1, 2, 2 | 4, 9, 9 | 22/3 ≈ 7,33 |
| 2 | 0, 0, 0 | 2, 2, 2 | 2 |
| 3 | 0, 1, 2 | 2, 4, 9 | 5 |
| 4 | 2, 1, 1 | 9, 4, 4 | 17/3 ≈ 5,67 |
| 5 | 2, 1, 2 | 9, 4, 9 | 22/3 ≈ 7,33 |

Repare: na reamostra 2 o mesmo valor saiu três vezes, e a reamostra 3 saiu igual à amostra. As duas coisas são normais num sorteio com reposição.

**Média das réplicas:**

```text
θ̄* = (22/3 + 2 + 5 + 17/3 + 22/3) ÷ 5 = (110 + 30 + 75 + 85 + 110)/15 ÷ 5 = 82/15 ≈ 5,47
```

**Viés:** θ̄* − θ̂ = 82/15 − 5 = **7/15 ≈ 0,47**.

**Erro padrão** (as contas em quinze avos, para não arredondar no meio):

```text
réplica em 15 avos:      110    30    75    85   110        θ̄* = 82/15
desvio (réplica − θ̄*):   +28   −52    −7    +3   +28        (em 15 avos)
desvio ao quadrado:       784  2704    49     9   784        soma = 4330  (em 225 avos)

EP = √( 4330/225 ÷ (5 − 1) ) = √4330 ÷ 30 ≈ 2,19
```

**Intervalo de 95%:** α = 0,05, então os quantis de 2,5% e de 97,5% das réplicas. Em ordem, as réplicas são 2; 5; 17/3; 22/3; 22/3 (posições 0 a 4).

```text
quantil 2,5%:   posição h = (5 − 1) × 0,025 = 0,1  →  2 + 0,1 × (5 − 2) = 2,3
quantil 97,5%:  posição h = (5 − 1) × 0,975 = 3,9  →  22/3 + 0,9 × (22/3 − 22/3) = 22/3 ≈ 7,33
```

Resultado: **estimativa 5, erro padrão 2,19, viés 0,47, intervalo [2,3; 7,33]**. O teste `exemplo_resolvido_do_guia` confere cada número desta seção, inclusive as cinco reamostras.

**O gabarito: o bootstrap ideal.** Com 3 valores existem 3³ = 27 reamostras possíveis, todas com a mesma chance. Usando as 27, a média das réplicas é exatamente 5 (viés 0), e o erro padrão é √26 ÷ 3 ≈ **1,70**. Para a média há uma fórmula fechada desse valor ideal:

```text
EP ideal = √( Σ (xᵢ − x̄)² ) ÷ n = √( (2 − 5)² + (4 − 5)² + (9 − 5)² ) ÷ 3 = √26 ÷ 3 ≈ 1,70
```

Com só 5 reamostras, o erro padrão saiu 2,19, longe de 1,70; o viés de 0,47 também é só barulho do sorteio. **Poucas reamostras dão respostas instáveis.** A seção "Escolhendo B" mostra quantas bastam.

## Como usar no código

O módulo `statistics` está declarado no `src/main.rs`. Dentro do projeto, o bootstrap é usado assim:

```rust
use crate::statistics::bootstrap::{BootstrapConfig, bootstrap};
use crate::statistics::{coefficient_of_variation, mean, median, quantile};

let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];

// 1. Com o padrão: 2000 reamostras, confiança de 95%, semente 2026.
let r = bootstrap(&ratos, mean, &BootstrapConfig::default()).unwrap();
println!("média = {:.2}", r.estimate); // 86.86
println!("erro padrão = {:.2}", r.standard_error); // 23.51
println!("viés = {:.2}", r.bias); // -0.14
println!("intervalo = [{:.2}; {:.2}]", r.interval.lower, r.interval.upper); // [43.42; 135.57]

// 2. Outras estatísticas e outras escolhas.
let config = BootstrapConfig {
    resamples: 5000,
    confidence: 0.90,
    ..Default::default()
};
let r = bootstrap(&ratos, median, &config).unwrap();
println!("mediana = {}, erro padrão = {:.2}", r.estimate, r.standard_error);
let r = bootstrap(&ratos, coefficient_of_variation, &config).unwrap();
println!("CV = {:.3}, erro padrão = {:.3}", r.estimate, r.standard_error);

// 3. Uma estatística escrita na hora (uma "closure"): o quantil de 90%.
let r = bootstrap(&ratos, |lista| quantile(lista, 0.9), &config).unwrap();
println!("quantil 90% = {:.1}, erro padrão = {:.2}", r.estimate, r.standard_error);

// 4. Quando não dá para rodar, o erro explica o motivo.
match bootstrap(&[], mean, &BootstrapConfig::default()) {
    Ok(r) => println!("erro padrão = {}", r.standard_error),
    Err(erro) => println!("{erro}"),
}
```

Saída:

```text
média = 86.86
erro padrão = 23.51
viés = -0.14
intervalo = [43.42; 135.57]
mediana = 94, erro padrão = 37.90
CV = 0.769, erro padrão = 0.190
quantil 90% = 163.4, erro padrão = 35.09
A lista está vazia. O bootstrap precisa de pelo menos 2 valores.
```

Note que a mediana (94) tem erro padrão bem maior que o da média (37,90 contra 23,51): com 7 valores, ela depende muito de qual valor cai no meio.

### Relatório e gráfico prontos

Em vez de imprimir campo por campo, `println!("{r}")` mostra um **relatório** com os números e o histograma das réplicas, e `histogram_svg` desenha o mesmo histograma numa **imagem SVG**, que abre no navegador:

```rust
use crate::statistics::bootstrap::{BootstrapConfig, bootstrap, histogram_svg};
use crate::statistics::mean;

let ratos = [94.0, 197.0, 16.0, 38.0, 99.0, 141.0, 23.0];
let r = bootstrap(&ratos, mean, &BootstrapConfig::default()).unwrap();

println!("{r}");

let svg = histogram_svg(&r, "Bootstrap da média: 7 ratos tratados", "média das reamostras (dias)");
std::fs::write("bootstrap_ratos.svg", svg).unwrap();
```

Saída:

```text
Bootstrap com 2.000 reamostras
Estimativa ............. 86,8571
Erro padrão ............ 23,5137
Viés ................... −0,1440
Intervalo de 95% ....... [43,4214; 135,5714]

Réplicas por faixa
   20 a  40 │█▊                                    31
   40 a  60 │█████████████▍                       236
   60 a  80 │██████████████████████████████       527
   80 a 100 │████████████████████████████████████ 633
  100 a 120 │███████████████████████▎             409
  120 a 140 │███████▌                             131
  140 a 160 │█▋                                    29
  160 a 180 │▎                                      4
```

A imagem gravada:

![Histograma das 2.000 réplicas da média dos ratos, com o intervalo de 95% e a estimativa](bootstrap_ratos.svg)

Como ler:

- **Cada linha do relatório é uma faixa** de valores das réplicas (aqui, de 20 em 20 dias), e o número no fim é quantas réplicas caíram nela. As 8 contagens somam 2.000.
- **A barra é proporcional à contagem.** A faixa mais cheia ganha 36 blocos `█`; as outras, a mesma proporção, com frações de bloco (`▏▎▍▌▋▊▉` são oitavos). Uma faixa com pelo menos uma réplica sempre mostra algum traço.
- **Os números** usam vírgula decimal, ponto nos milhares e o sinal de menos (−), como os gráficos da regressão. Valores muito grandes ou muito pequenos saem em notação científica (`1,0000e308`).
- **No gráfico**, a faixa laranja, entre as linhas tracejadas, é o intervalo de 95%; a linha escura é a estimativa; a legenda traz os números.
- **Todas as réplicas iguais** (dados sem variação) viram uma faixa só, e o gráfico mostra uma barra estreita no valor.

| Função ou tipo | Arquivo | O que faz |
|---|---|---|
| `bootstrap(dados, estatística, &config)` | `algorithm.rs` | a receita completa; devolve `Ok(resultado)` ou `Err(erro)` |
| `BootstrapConfig` | `config.rs` | as escolhas: `resamples` (B), `confidence` e `seed`; o padrão é 2000, 0.95 e 2026 |
| `BootstrapResult` | `result.rs` | `estimate`, `standard_error`, `bias`, `interval` e `replicates` (as B réplicas, na ordem do sorteio) |
| `ConfidenceInterval` | `result.rs` | `lower`, `upper` e a `confidence` usada |
| `BootstrapError` | `error.rs` | o motivo de não rodar, com mensagem em português: `println!("{erro}")` |
| `println!("{r}")` | `report.rs` | o relatório em texto: os números e o histograma das réplicas |
| `histogram_svg(&r, título, nome_do_eixo)` | `plot.rs` | o histograma numa imagem SVG, com o intervalo e a estimativa |

A estatística pode ser qualquer função que recebe uma lista e devolve `Option<f64>`: as do módulo (`mean`, `median`, `std_dev`, `coefficient_of_variation`...) ou uma escrita por quem usa.

## Escolhendo B

O exemplo dos ratos com vários valores de B (semente 2026). O erro padrão ideal, pela fórmula fechada, é **23,36**:

| B | erro padrão | viés | intervalo de 95% |
|---|---|---|---|
| 25 | 27,25 | 0,77 | [45,63; 137,63] |
| 50 | 26,35 | 0,01 | [45,95; 143,57] |
| 200 | 24,98 | 1,23 | [47,96; 138,36] |
| 1.000 | 23,90 | 0,05 | [43,11; 134,43] |
| 2.000 | 23,51 | −0,14 | [43,42; 135,57] |
| 10.000 | 23,29 | 0,07 | [44,14; 135,43] |

- **O erro padrão** se aproxima do ideal à medida que B cresce. Para ele, algumas centenas de reamostras já dão uma ideia razoável.
- **O intervalo** depende das réplicas das pontas, que são poucas: com B = 200, só 5 réplicas ficam abaixo do limite de 2,5%. Para intervalos, use **pelo menos 1.000**.
- **O viés** de uma média é 0 no bootstrap ideal; os valores da tabela são barulho do sorteio, pequenos perto do erro padrão.

O padrão do código é **B = 2.000**. O tempo não pesa: 2.000 reamostras de 1.000 valores com a média levam cerca de 3 milissegundos (seção "Complexidade").

## Situações especiais

A turma sempre pergunta "e se a lista estiver vazia?". Esta é a lista completa do que acontece.

**Não rodam.** A função devolve um erro com a mensagem em português. As conferências são feitas nesta ordem, e só o primeiro problema encontrado é relatado:

| Situação | Erro | Mensagem (resumida) |
|---|---|---|
| lista vazia | `TooFewValues { n: 0 }` | A lista está vazia. O bootstrap precisa de pelo menos 2 valores. |
| um valor só | `TooFewValues { n: 1 }` | Com um valor só, toda reamostra seria igual e não haveria variação para medir. |
| `NaN` ou infinito na lista | `NotFinite { index }` | O 3º valor da lista não é um número finito: é NaN ou infinito. |
| B = 0 ou B = 1 | `TooFewResamples` | São necessárias pelo menos 2, porque o erro padrão divide por B − 1. |
| confiança ≤ 0, ≥ 1 ou `NaN` | `InvalidConfidence` | A confiança precisa ficar entre 0 e 1, sem os extremos. |
| a estatística devolve `None`, `NaN` ou infinito nos dados | `StatisticUndefined` | A estatística não tem resultado nos dados originais. |
| a estatística falha numa reamostra | `StatisticFailedOnResample` | A estatística não teve resultado na reamostra 37 de 2000. A reamostra não foi descartada. |
| B tão grande que não há memória para as réplicas (ex.: `usize::MAX`) | `TooManyResamples` | Não há memória para guardar as réplicas. Use menos reamostras. |
| valores perto do limite do `f64` (±1,8 × 10³⁰⁸) que fazem o erro padrão estourar | `OutOfRange` | Mude a escala dos dados, por exemplo dividindo todos por 1000. |

Dois detalhes:

- **Por que não descartar a reamostra que falhou?** Se uma estatística só falha em certas reamostras (por exemplo, uma divisão pela variância, que dá zero quando todos os valores sorteados são iguais), descartar essas reamostras deixaria de fora justamente os casos extremos, e o erro padrão e o intervalo sairiam menores do que deveriam, sem aviso. Por isso o bootstrap para e diz qual reamostra falhou.
- **Memória:** o pedido de memória para as réplicas é feito de um jeito que devolve erro em vez de derrubar o programa. Num computador de 64 bits, porém, o sistema pode aceitar um pedido maior que a memória real e só falhar depois; o erro é garantido quando o pedido passa do que o computador consegue endereçar, como `usize::MAX`.

**Rodam normalmente:**

| Situação | O que acontece |
|---|---|
| todos os valores iguais (ex.: [3, 3, 3, 3, 3]) | Não é erro: toda reamostra é igual, então erro padrão 0, viés 0 e intervalo [3; 3]. Os dados simplesmente não variam. |
| n = 2 e B = 2 (o mínimo) | Roda, mas com B tão pequeno o resultado é só uma demonstração. |
| valores enormes, mas cujas contas cabem no `f64` (ex.: [10³⁰⁸, 10³⁰⁸, 10³⁰⁸]) | Roda: estimativa 10³⁰⁸ e erro padrão 0. A média do módulo não estoura nesses casos. |
| confiança quase extrema (0,001 ou 0,999) | Roda; o limite de baixo nunca passa do de cima. |
| a mesma semente duas vezes | Exatamente as mesmas réplicas. |
| semente 0 ou a maior possível | Funcionam e dão sorteios diferentes entre si. |
| a lista original | Nunca é alterada. |

## Complexidade

Com n valores, B reamostras e T(n) o custo da estatística numa lista de n valores:

| Etapa | Tempo | Espaço extra |
|---|---|---|
| conferências da lista e das escolhas | O(n) | O(1) |
| estatística nos dados (θ̂) | T(n) | o da estatística |
| B reamostras de n posições sorteadas | O(B·n): cada sorteio custa O(1) em média, porque descartar a "sobra" é raríssimo | O(n): uma única reamostra, reaproveitada |
| B chamadas da estatística | O(B·T(n)) | O(B) para guardar as réplicas |
| resumo: média, desvio padrão e dois quantis das réplicas | O(B) | O(B) (uma cópia só, para os dois quantis) |
| **total** | **O(B·(n + T(n)))** | **O(n + B)** |

Para a média, o desvio padrão e a mediana, T(n) = O(n) (a mediana usa o `quickselect` do projeto, que é O(n) até no pior caso). Então o bootstrap com essas estatísticas é **O(B·n)**.

**Melhor caso e pior caso são o mesmo.** Os **valores** dos dados não mudam o trabalho; só n e B. São sempre B·n sorteios e B + 1 chamadas da estatística. O teste `conta_as_chamadas_da_estatistica` confere isso: com n = 7 e B = 50, a estatística é chamada exatamente 51 vezes e recebe 7 × 50 + 7 = 357 valores no total.

**Medido.** Cada tempo é a mediana de 7 repetições, depois de uma rodada de aquecimento, com o código compilado em modo otimizado (`--release`) num Apple M5, Rust 1.98.1. Os dados são fixos. A medição foi feita fora do repositório, com um programa que inclui os arquivos do bootstrap sem copiá-los.

| n (B = 1.000) | média | razão | mediana | razão |
|---|---|---|---|---|
| 1.000 | 1,47 ms | | 20,2 ms | |
| 2.000 | 2,90 ms | 1,97 | 41,2 ms | 2,04 |
| 4.000 | 5,95 ms | 2,05 | 85,3 ms | 2,07 |
| 8.000 | 11,7 ms | 1,97 | 173 ms | 2,03 |
| 16.000 | 23,6 ms | 2,02 | 346 ms | 2,00 |

| B (n = 1.000) | média | razão | mediana | razão |
|---|---|---|---|---|
| 1.000 | 1,47 ms | | 20,3 ms | |
| 2.000 | 2,91 ms | 1,98 | 40,5 ms | 1,99 |
| 4.000 | 5,86 ms | 2,01 | 81,9 ms | 2,02 |
| 8.000 | 11,8 ms | 2,02 | 163 ms | 1,99 |
| 16.000 | 23,7 ms | 2,00 | 326 ms | 2,00 |

**Dobrar n ou dobrar B dobra o tempo** (razão ≈ 2), como prevê O(B·n). A mediana custa mais por valor que a média (copia a lista e a reparte várias vezes para achar o meio), mas também cresce em linha reta.

**Relatório e gráfico.** Montar as faixas do histograma custa O(B): duas passadas pelas réplicas para achar a menor e a maior, e uma para contar quantas caem em cada faixa (cada réplica vai direto à sua faixa por uma conta). São no máximo 16 faixas, porque a largura fica perto de um décimo da distância entre a menor e a maior réplica; então o texto do relatório e o do SVG têm tamanho O(1), seja qual for B. O total do bootstrap continua O(B·(n + T(n))).

## Testes e validação

- **64 testes automáticos** em `src/statistics/bootstrap/tests.rs`, com nomes em português, organizados assim:

  | Seção | Testes | O que conferem |
  |---|---|---|
  | Erros e configuração | 3 | o padrão (2000, 0.95, 2026) e o texto exato de cada mensagem de erro |
  | Sorteios | 6 | o gerador contra uma implementação independente, sementes extremas, o descarte da "sobra" com números escolhidos a dedo e a uniformidade (teste qui-quadrado com 100.000 sorteios) |
  | Resultados | 13 | o exemplo da documentação, dados iguais, o menor caso (n = 2, B = 2), um caso grande (n = 10.000), a contagem de chamadas, reprodutibilidade, o intervalo, valores enormes e confianças quase extremas |
  | Situações especiais | 12 | cada erro da tabela acima e a ordem em que são relatados |
  | Referências | 4 | o bootstrap ideal e o exemplo resolvido deste guia |
  | Faixas do histograma | 6 | as faixas somam todas as réplicas, têm largura "redonda" (1, 2 ou 5 × 10ᵏ) e cobrem da menor à maior réplica, também com dados iguais, negativos, enormes e minúsculos |
  | Relatório em texto | 10 | o relatório dos ratos letra por letra, o exemplo resolvido, dados iguais, B = 2, vírgula decimal e sinal de menos, notação científica (também nas faixas de valores minúsculos), porcentagens, o traço mínimo de uma faixa com pouquíssimas réplicas, e resultados montados à mão sem réplicas ou com NaN |
  | Histograma em SVG | 8 | uma barra por faixa com réplicas, alturas proporcionais às contagens, a estimativa dentro do intervalo, barras dentro da área do desenho, a ordem em que as marcas são pintadas, dados iguais sem NaN, títulos com `<`, `&` e aspas, e resultados montados à mão |
  | O guia | 2 | a imagem e o relatório mostrados neste guia são exatamente o que o código produz |

- **Comparação com o bootstrap ideal:**
  - **Ratos (média):** com B = 100.000, o erro padrão tem de ficar perto do ideal 23,36 da fórmula fechada, e o viés perto de 0.
  - **5 valores (média e mediana):** as 5⁵ = 3.125 reamostras são enumeradas uma a uma dentro do teste, o que dá o erro padrão, o viés e os quantis exatos. Com B = 100.000, o resultado sorteado tem de ficar perto deles.
  - **Quanto é "perto":** a folga é de 4 vezes a variação natural do sorteio, calculada em cada teste. Um bootstrap correto passa disso menos de 1 vez em 10.000, e a semente fixa deixa o resultado igual em toda execução.
  - **Resultado:** com a semente padrão, a diferença no erro padrão ficou entre 1,5 e 2,2 vezes essa variação, e a do viés, abaixo de 1,4 vez: tudo dentro da folga.
- **Uma segunda implementação, independente**, escrita em outra linguagem e com o mesmo gerador, reproduz as reamostras do exemplo resolvido, os números da seção "Como usar no código" e o relatório em texto dos ratos, letra por letra.

Para rodar:

```text
cargo test statistics::bootstrap
```

## Limitações e próximos passos

Esta versão faz o bootstrap mais simples, de propósito. **Não** trata:

- **Intervalos mais precisos:** o intervalo percentil pode errar a confiança com amostras pequenas ou estatísticas assimétricas. Versões corrigidas, como o BCa e o bootstrap-t, ficam para uma próxima etapa.
- **Duas amostras:** comparar dois grupos (por exemplo, a diferença entre as médias de tratados e não tratados) exige reamostrar cada grupo separadamente.
- **Dados dependentes:** em séries no tempo ou dados agrupados, sortear valores soltos quebra a dependência entre eles; seria preciso sortear blocos.
- **Máximo e mínimo:** o bootstrap estima mal estatísticas como essas, porque nenhuma réplica passa do maior (ou do menor) valor da amostra.
- **Amostras muito pequenas:** o bootstrap não cria informação. Se a amostra representa mal a população, as reamostras também representam.
- **Sorteios:** o SplitMix64 é bom para simulação, mas não serve para criptografia.

## Código reaproveitado

| De onde | O quê | Como é usado |
|---|---|---|
| Estatística descritiva, `src/statistics/` (PR #53) | `mean`, `std_dev` (que usa `variance`) e `quantile` | o resumo das réplicas: θ̄*, o erro padrão e os limites do intervalo |
| Busca, `src/searching/quickselect.rs` (PR #53) e `src/searching/min.rs` (emanumc, PR #5) | `quickselect` e `min` | usados para achar os dois limites numa única cópia das réplicas, sem ordená-las |
| Ordenação, `src/sorting/insertion_sort.rs` (emanumc, PR #5) | `insertion_sort` | usado pelo `quickselect` para os grupos de 5 |

Ideias aproveitadas, sem copiar código:

- **A organização deste guia** segue o guia da regressão linear simples (`docs/estatistica/regressao_linear_simples.md`).
- **Sugestões feitas em revisões de PRs da turma:**
  - erros com `Display` e `std::error::Error` (tobraga, no PR #205);
  - nomes dos testes em português e do código em inglês (tobraga, no PR #199);
  - um teste que conta operações, para mostrar a complexidade na prática (mattbasttos, no PR #96);
  - tempos como a mediana de várias repetições (LeonardoCiprianoBarros, no PR #110).

## Referências

- Davison, A. C.; Hinkley, D. V. *Bootstrap Methods and their Application*. Cambridge University Press, 1997.
- Efron, B. Bootstrap methods: another look at the jackknife. *The Annals of Statistics*, v. 7, n. 1, p. 1–26, 1979.
- Efron, B.; Tibshirani, R. J. *An Introduction to the Bootstrap*. Chapman & Hall, 1993. Cap. 2 (os dados dos ratos), 6 (erro padrão e escolha de B), 10 (viés), 13 (intervalo percentil) e 14 (intervalos corrigidos, como o BCa).
- Steele, G. L.; Lea, D.; Flood, C. H. Fast splittable pseudorandom number generators. *ACM SIGPLAN Notices*, v. 49, n. 10, p. 453–472, 2014 (OOPSLA 2014). O gerador SplitMix64.
