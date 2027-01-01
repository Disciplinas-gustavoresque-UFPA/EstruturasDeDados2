# Estatística descritiva

Este módulo calcula as **medidas-resumo** de uma lista de números: média, moda, variância, desvio padrão, coeficiente de variação, amplitude, quantis, quartis, intervalo interquartílico, resumo de cinco números, covariância e as correlações de Pearson e de Kendall.

Cada medida tem a sua própria função, num arquivo próprio desta pasta. A função `summary` calcula de uma vez todas as medidas de **uma** lista. Covariância e as correlações ficam de fora dela, porque precisam de **duas** listas.

O código foi escrito para ser **lido e estudado**. Cada função tem uma explicação com a fórmula, um exemplo feito passo a passo, os casos em que não há resposta e a análise de complexidade.

**Os algoritmos foram implementados à mão.** O módulo não usa nenhum pacote externo (o `Cargo.toml` não tem dependências). Para ordenar, ele usa o `merge_sort` da própria biblioteca (`src/sorting/merge_sort.rs`). Para achar a mediana e os quantis **sem** ordenar, usa o `quickselect` da própria biblioteca (`src/searching/quickselect.rs`, que entrou junto com este módulo). Para contar os pares em ordem trocada na correlação de Kendall, usa um merge sort que conta enquanto junta, escrito em `kendall.rs`. Da linguagem, usa as listas (`Vec`), texto e impressão, e os **iteradores** (`iter`, `map`, `sum`, `zip`, `fold`...) para percorrer as listas, que é a forma usual de escrever passadas em Rust. Nenhum algoritmo de estatística, ordenação ou seleção vem pronto.

---

## As medidas

| Medida | Função | Arquivo | O que responde |
|---|---|---|---|
| Média | `mean(dados)` | `mean.rs` | o "ponto de equilíbrio" dos dados |
| Moda | `mode(dados)` | `mode.rs` | o(s) valor(es) que mais se repete(m) |
| Variância | `variance(dados)` | `variance.rs` | o quanto os dados se espalham em volta da média (amostral, divide por n − 1) |
| Desvio padrão | `std_dev(dados)` | `std_dev.rs` | a raiz da variância, na mesma unidade dos dados |
| Coeficiente de variação | `coefficient_of_variation(dados)` | `coefficient_of_variation.rs` | o desvio padrão em proporção da média |
| Amplitude | `range(dados)` | `range.rs` | máximo − mínimo |
| Quantil | `quantile(dados, p)` | `quantile.rs` | o valor abaixo do qual fica a fração `p` dos dados |
| Mediana | `median(dados)` | `median.rs` | o valor do meio |
| Quartis | `quartiles(dados)` | `quartiles.rs` | Q1, Q2 (mediana) e Q3 |
| Intervalo interquartílico | `iqr(dados)` | `iqr.rs` | Q3 − Q1: a largura dos 50% centrais |
| Resumo de cinco números | `five_number_summary(dados)` | `five_number.rs` | mínimo, Q1, mediana, Q3 e máximo |
| Covariância | `covariance(x, y)` | `covariance.rs` | se duas listas pareadas variam juntas |
| Correlação de Pearson | `correlation(x, y)` | `correlation.rs` | a força da relação linear, de −1 a 1 |
| Correlação de Kendall | `kendall_tau(x, y)` | `kendall.rs` | se as duas listas sobem (ou descem) juntas, olhando só a ordem dos valores, de −1 a 1 |
| Contagens do Kendall | `kendall_tau_details(x, y)` | `kendall.rs` | o tau-b e as contagens de pares (concordantes, discordantes e empatados) que levam a ele |
| Resumo completo | `summary(dados)` | `summary.rs` | todas as medidas de uma lista, prontas para imprimir |

O arquivo `helpers.rs` guarda as regras usadas por todos: conferir se a lista é válida, fazer uma cópia ordenada da lista ou dos pares (x, y) (com o `merge_sort`) e achar o valor de uma posição da lista ordenada sem ordenar (com o `quickselect`). Nos dois casos, os valores são "embrulhados" num tipo que tem ordem total (o `f64` sozinho não tem, por causa do `NaN`).

### Outros módulos desta pasta

Duas subpastas usam as medidas acima para responder perguntas maiores. Cada uma tem um guia próprio, com um exemplo feito à mão:

| Módulo | Pasta | O que responde | Guia |
|---|---|---|---|
| Regressão linear simples | `regression/` | quando x aumenta, y tende a aumentar (ou diminuir) junto? | `docs/estatistica/regressao_linear_simples.md` |
| Bootstrap | `bootstrap/` | quanto uma estimativa (média, mediana, um quantil...) mudaria com outra amostra? Dá o erro padrão, o viés e um intervalo de confiança | `docs/estatistica/bootstrap.md` |

---

## O que significa `None`

Todas as funções devolvem um `Option`:

- `Some(valor)` quando existe resposta;
- `None` quando **não existe resposta**: lista vazia, lista com `NaN` ("não é um número") ou infinito, ou um caso que a própria medida não aceita (por exemplo, a variância de um único número).

**Na moda, `None` e a lista vazia são coisas diferentes.** `None` quer dizer "não há dados". `Some(vec![])` quer dizer "há dados, mas nenhuma moda" (por exemplo, quando todos os valores aparecem o mesmo número de vezes).

### Quando a resposta é `None`

| Medida | Responde `None` quando... |
|---|---|
| Todas | a lista está vazia ou tem `NaN` ou infinito |
| Variância, desvio padrão | há menos de 2 valores |
| Coeficiente de variação | há menos de 2 valores, ou a média é zero |
| Quantil | `p` está fora do intervalo de 0 a 1 |
| Covariância | as listas têm tamanhos diferentes, ou há menos de 2 pares |
| Correlação de Pearson | os casos da covariância, ou uma das listas é constante (todos os valores iguais) |
| Correlação de Kendall | os mesmos casos da correlação de Pearson |

---

## Exemplo de uso

```rust
use crate::statistics::{mean, median, summary};

let dados = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0];

println!("{:?}", mean(&dados));   // Some(5.166666666666667)
println!("{:?}", median(&dados)); // Some(4.5)

if let Some(resumo) = summary(&dados) {
    println!("{resumo}");
}
```

Saída do resumo:

```text
Resumo estatístico (n = 6)
Média ................ 5.1667
Moda ................. [4.0000]
Variância ............ 6.1667
Desvio padrão ........ 2.4833
Coef. de variação .... 0.4806
Mínimo ............... 2.0000
Q1 ................... 4.0000
Mediana .............. 4.5000
Q3 ................... 6.5000
Máximo ............... 9.0000
IQR .................. 2.5000
Amplitude ............ 7.0000
```

Com duas listas pareadas, as duas correlações:

```rust
use crate::statistics::{correlation, kendall_tau, kendall_tau_details};

let x = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0];
let y = [1.0, 3.0, 2.0, 5.0, 6.0, 8.0];

println!("{:?}", correlation(&x, &y)); // Some(0.9713469033629034)
println!("{:?}", kendall_tau(&x, &y)); // Some(0.9660917830792959)

// De onde vem o número: as contagens de pares.
if let Some(k) = kendall_tau_details(&x, &y) {
    println!("C = {}, D = {}, n₁ = {}", k.concordant, k.discordant, k.tied_x); // C = 14, D = 0, n₁ = 1
}
```

**Sem escrever código:** a pasta [`web/kendall/`](../../web/kendall/) tem uma página que calcula o Kendall no navegador, com exemplos ou com os seus dados (cole uma tabela ou abra um arquivo CSV). A página só mostra o resultado: toda a conta está aqui, em `kendall.rs`.

**Tem números inteiros?** As funções recebem números decimais (`f64`). Converta antes:

```rust
let inteiros = [2, 4, 4, 5, 7, 9];
let dados: Vec<f64> = inteiros.iter().map(|&v| v as f64).collect();
```

---

## Como rodar

Todos os comandos são digitados no **terminal**, dentro da pasta do projeto (a pasta que tem o arquivo `Cargo.toml`).

**Rodar os testes do módulo:**

```text
cargo test statistics
```

No fim, deve aparecer uma linha como esta (o número de testes pode mudar):

```text
test result: ok. 115 passed; 0 failed; 0 ignored; 0 measured; ...
```

**Ver o módulo funcionando**, com o resumo impresso na tela:

```text
cargo test print_summary_demo -- --nocapture
```

**Ver a documentação** como página web, com a explicação de cada função:

```text
cargo doc --open
```

---

## Como ler este código: o Rust que aparece aqui

Se você está começando no Rust, esta tabela explica cada recurso da linguagem usado no módulo.

| Recurso | O que significa | Exemplo no módulo |
|---|---|---|
| `fn` | declara uma função | `fn mean(data: &[f64]) -> Option<f64>` |
| `&[f64]` | uma lista de números decimais **emprestada**: a função só lê a lista, não pode alterá-la | `data: &[f64]` |
| `-> Option<f64>` | o tipo da resposta que a função devolve | `fn variance(...) -> Option<f64>` |
| `Option`, `Some(valor)`, `None` | uma resposta que pode existir (`Some`) ou não existir (`None`) | `Some(sum / n)` |
| `let` e `let mut` | cria uma variável; com `mut`, ela pode mudar de valor depois | `let mut lo = 0;` (em `quickselect.rs`) |
| `data.iter()` | um **iterador**: anda pela lista, entregando um valor de cada vez, sem precisar de índice | `mean.rs` |
| `\|value\| ...` | uma função curta e sem nome (*closure*): recebe `value` e devolve o que vem depois. `\|&value\|` pega o próprio número, e não uma referência a ele | `variance.rs` |
| `.map(f)` | transforma cada valor com a função `f` | `.map(\|&value\| value / n)` em `mean.rs` |
| `.sum()` | soma todos os valores que o iterador entrega | `let sum: f64 = data.iter().sum();` |
| `.zip(y)` | anda por duas listas ao mesmo tempo, formando os pares (x[0], y[0]), (x[1], y[1]), ... | `covariance.rs` |
| `.all(f)` | "todos os valores passam no teste `f`?"; para no primeiro que falhar | `helpers.rs` |
| `.fold(inicio, f)` | começa com `inicio` e vai acumulando: a cada valor, `f` devolve o acumulado novo | `range.rs` |
| `.collect()` | junta os valores que o iterador entrega numa lista nova (`Vec`) | `helpers.rs` |
| `.chunk_by(f)` | corta uma lista em pedaços de vizinhos que passam no teste `f` (aqui: vizinhos iguais) | `mode.rs` |
| `.clamp(a, b)` | traz o número de volta para o intervalo de `a` a `b`, se ele tiver saído | `mean.rs`, `correlation.rs` |
| `while condição { ... }` | repete o bloco enquanto a condição for verdadeira | `quickselect.rs` |
| `count += 1` | o mesmo que `count = count + 1` | `quickselect.rs` |
| `?` | "se a resposta for `None`, pare aqui e devolva `None` também" | `let average = mean(data)?;` |
| `match` | escolhe um caminho conforme o valor: `Some(v) => ...` ou `None => ...` | `summary.rs` |
| `as f64`, `as usize` | converte um número de um tipo para outro (inteiro ↔ decimal) | `data.len() as f64` |
| `data.len()` | a quantidade de elementos da lista | `variance.rs` |
| `data[0]` e `&data[k + 1..]` | o primeiro elemento; a lista da posição `k + 1` em diante | `range.rs`, `helpers.rs` |
| `Vec<f64>` | uma lista que pode crescer | `helpers.rs` |
| `pub`, `pub(super)` ou nada | quem pode usar: qualquer parte do projeto; só a pasta `statistics`; só o próprio arquivo | `helpers.rs` |
| `mod` e `pub use` | em `mod.rs`: `mod` declara um arquivo do módulo, e `pub use` deixa a função acessível como `statistics::mean` | `mod.rs` |
| `struct` | uma "ficha": um pacote de valores com nomes | `Quartiles { q1, q2, q3 }` |
| `#[derive(...)]` | pede ao Rust para gerar sozinho habilidades simples: `Debug` (mostrar o conteúdo), `Clone` e `Copy` (copiar), `PartialEq` (comparar com `==`) | `quartiles.rs` |
| `impl Trait for Tipo` | "ensina" uma habilidade a um tipo. Um *trait* é um contrato, como "sei me comparar" (`Ord`) ou "sei me imprimir" (`Display`) | `helpers.rs`, `summary.rs` |
| `self` e `self.0` | o próprio valor; o primeiro campo de um tipo como `Sortable(f64)` | `helpers.rs` |
| `(a, b)` e `.0` | um **par** de valores; `.0` é o primeiro valor do par (e `.1`, o segundo) | `a.0 == b.0` em `kendall.rs` |
| `u64` | um número inteiro sem sinal (nunca negativo) de 64 bits, bom para contagens grandes | `kendall.rs` |
| `.saturating_sub(1)` | subtrai 1, mas para no 0 em vez de dar erro quando o número já é 0 | `kendall.rs` |
| `fn nome<T>(...)` | uma função que serve para **qualquer tipo** `T` (aqui: listas de números ou de pares) | `tied_pairs` em `kendall.rs` |
| `impl Fn(&T, &T) -> bool` | um parâmetro que é uma **função**: recebe dois valores e responde sim ou não | `tied_pairs` em `kendall.rs` |
| `.split_at_mut(k)` | corta a lista em duas partes (antes e depois da posição `k`) que podem ser alteradas separadamente | `kendall.rs` |
| `.copy_from_slice(outra)` | copia todos os valores de `outra` para dentro da lista, de uma vez | `kendall.rs` |
| `Ordering::Less`, `Greater`, `Equal` | a resposta de uma comparação: menor, maior ou igual | `helpers.rs` |
| `f64::NAN`, `f64::INFINITY` | os valores especiais "não é um número" e infinito | testes |
| `#[cfg(test)] mod tests` e `#[test]` | o bloco de testes, que só é compilado ao rodar `cargo test`; cada `#[test]` marca um teste | fim de cada arquivo |
| `assert_eq!(a, b)` e `assert!(c)` | o teste falha se `a` for diferente de `b`, ou se `c` for falso | testes |
| `37.0_f64` | o sufixo `_f64` diz que o número é um `f64` (necessário para usar `.sqrt()` nele) | testes |
| `//` e `///` | `//` é um comentário comum; `///` é documentação, que aparece na página do `cargo doc` | todos os arquivos |

---

## Como o quantil é calculado

Existem vários métodos para calcular quantis, e eles dão resultados um pouco diferentes. Este módulo usa a **interpolação linear entre vizinhos**:

```text
1. Ordene a lista. As posições são contadas a partir de 0.
2. Calcule a posição procurada: h = (n − 1) × p
3. Separe h em parte inteira (i) e parte decimal (f).
4. Se i é a última posição, o quantil é o valor da posição i.
5. Senão: quantil = valor[i] + f × (valor[i + 1] − valor[i])
```

Exemplo, Q3 (p = 0,75) de `[2, 4, 4, 5, 7, 9]`: h = 5 × 0,75 = 3,75, então i = 3 e f = 0,75. O resultado é 5 + 0,75 × (7 − 5) = **6,5**.

A mediana (p = 0,5), os quartis, o intervalo interquartílico e o resumo de cinco números usam todos esse mesmo método.

**A fórmula só precisa de dois valores**, os das posições i e i + 1. Por isso `quantile` e `median` não ordenam a lista: o `quickselect` acha o valor da posição i, e o da posição i + 1 é o menor valor que ficou à direita dele. Já quartis, IQR, resumo de cinco números e resumo completo leem os valores de uma lista ordenada uma única vez (veja a seção de complexidade). Os dois caminhos usam a mesma conta e dão **exatamente** o mesmo número (há um teste para isso em `summary.rs`).

**Cuidado nos extremos do `f64`.** Para `[−f64::MAX, f64::MAX]`, a diferença `valor[i + 1] − valor[i]` passa do maior `f64` e vira infinito, e infinito × 0 dá `NaN`. Por isso a conta (função `interpolate`, em `quantile.rs`):

- devolve `valor[i]` direto quando f = 0 (o que inclui p = 0 e p = 1);
- usa a forma equivalente `(1 − f) × valor[i] + f × valor[i + 1]`, que não calcula a diferença, só quando a diferença estoura.

---

## Complexidade dos algoritmos

### O que é complexidade

Complexidade responde a uma pergunta: **"se a lista ficar maior, quanto trabalho a mais o computador vai ter?"**

Ela não se mede em segundos, porque os segundos dependem do computador. Ela se mede em **número de operações**, em função de **n**, o tamanho da lista. O teste mais simples é: **dobre o n e veja o que acontece com o trabalho.**

São duas medidas:

- **Tempo:** quantas operações a função faz.
- **Espaço:** quanta memória **extra** a função precisa, além da própria lista que recebeu.

### Grupo 1: tempo O(n) e espaço O(1). As medidas que só "passam" pela lista

**Quais são:** média, variância, desvio padrão, coeficiente de variação, amplitude, covariância e correlação de Pearson.

**Por que O(n) de tempo.** Essas funções percorrem a lista do começo ao fim um **número fixo** de vezes. A variância, por exemplo: confere os dados (uma passada), calcula a média (outra passada) e soma os desvios ao quadrado (mais uma). Se a lista dobra de tamanho, cada passada dobra, e o trabalho total também dobra. O trabalho cresce **na mesma proporção** de n, e é isso que O(n) quer dizer.

**O número de passadas não muda a classe.** 2 passadas (2n), 3 passadas (3n) ou as várias passadas da correlação continuam O(n). A notação O ignora as constantes que multiplicam n e olha só **como** o trabalho cresce.

**Por que O(1) de espaço.** Essas funções guardam só alguns números: uma soma, uma média, o menor e o maior valor. Com 1.000 ou com 1.000.000 de valores, são as **mesmas poucas variáveis**.

**Não dá para fazer melhor.** Para calcular a média, é preciso olhar cada número **pelo menos uma vez**. Se um único número ficar de fora, a média pode sair errada. Então qualquer algoritmo precisa de pelo menos n operações, e estas funções já estão no melhor possível: são **Θ(n)**.

### Grupo 2: tempo O(n) e espaço O(n). Quantil e mediana, com o Quickselect

**Quais são:** quantil e mediana.

**A ideia.** A fórmula do quantil só precisa dos valores das posições i e i + 1 da lista ordenada. Ordenar a lista inteira para olhar dois valores é desperdício. O `quickselect` da biblioteca (`src/searching/quickselect.rs`) acha o valor de uma posição sem ordenar:

1. escolhe um **pivô**;
2. separa a lista em três partes: menores que o pivô, iguais e maiores;
3. continua **só na parte onde está a posição procurada**. As outras partes nunca mais são visitadas.

É a mesma separação do Quicksort, com uma diferença decisiva: o Quicksort continua nas **duas** partes, o Quickselect só em **uma**.

**Por que O(n) até no pior caso.** Com um pivô qualquer, o azar (pivô sempre na ponta) leva a O(n²). Para evitar isso, o pivô é a **mediana das medianas**: a lista é dividida em grupos de 5, cada grupo é ordenado pelo `insertion_sort` da biblioteca, e o pivô é a mediana das medianas dos grupos (achada pelo próprio `quickselect`, recursivamente). Esse pivô tem pelo menos 3/10 da lista de cada lado, então cada rodada descarta pelo menos 3/10. O custo segue a recorrência

```text
T(n) ≤ T(n/5) + T(7n/10) + c·n
      (pivô)   (o que sobra)  (grupos e separação)
```

O Teorema Mestre não se aplica direto (são dois subproblemas de tamanhos diferentes), mas a árvore de recursão resolve: como 1/5 + 7/10 = 9/10, o trabalho de cada nível é 90% do nível de cima, e a soma é uma progressão geométrica:

```text
c·n + 0,9·c·n + 0,81·c·n + ...  ≤  c·n ÷ (1 − 0,9)  =  10·c·n   →   O(n)
```

Depois do `quickselect`, o vizinho da posição i + 1 é o menor valor à direita (o `min` da biblioteca, mais uma passada de O(n)). No total, **Θ(n)**: não dá para fazer melhor, porque é preciso olhar cada valor pelo menos uma vez.

**Por que O(n) de espaço.** O `quickselect` reorganiza a lista que recebe. Para **não alterar os dados de quem chamou a função**, ele trabalha numa cópia.

### Grupo 3: tempo O(n log n) e espaço O(n). As medidas que leem a lista ordenada

**Quais são:** moda, quartis, intervalo interquartílico, resumo de cinco números e resumo completo.

**Por que O(n log n) de tempo.** O passo caro é **ordenar a cópia da lista**. A ordenação é o `merge_sort` da própria biblioteca: ele divide a lista em duas metades, ordena cada metade (chamando a si mesmo) e junta as duas metades ordenadas numa passada. O custo segue a recorrência

```text
T(n) = 2·T(n/2) + n
```

que, pelo Teorema Mestre (caso 2: a = 2, b = 2, f(n) = n = n^(log₂ 2)), dá **Θ(n log n)**. Depois de ordenar, o resto é barato:

- cada quantil só calcula uma posição e olha dois vizinhos, um trabalho **constante**, O(1);
- a moda percorre a lista ordenada uma vez, contando os blocos de valores iguais: O(n).

Somando: O(n log n) + O(n) = **O(n log n)**. A parcela que cresce mais rápido é a que manda.

**O que n log n significa na prática:**

| n | n (linear) | n · log₂ n | n² (quadrático) |
|---|---|---|---|
| 1.000 | 1.000 | ≈ 9.966 | 1.000.000 |
| 2.000 | 2.000 | ≈ 21.932 (**×2,2**) | 4.000.000 (**×4**) |
| 1.000.000 | 1.000.000 | ≈ 19.931.569 | 1.000.000.000.000 |
| 2.000.000 | 2.000.000 | ≈ 41.863.137 (**×2,1**) | 4.000.000.000.000 (**×4**) |

Ao dobrar n, o trabalho de n log n fica **um pouco mais que o dobro**. É pior que o linear, mas muito melhor que o quadrático, que **quadruplica**.

**Por que O(n) de espaço.** A cópia ordenada tem o mesmo tamanho da lista. A cópia existe para **não alterar os dados de quem chamou a função**. O preço é uma memória proporcional a n.

### Correlação de Kendall: de Θ(n²) para Θ(n log n)

**O jeito direto.** A correlação de Kendall compara todos os pares de observações: são n × (n − 1) ÷ 2 pares, então o trabalho cresce como **n²**. Ao dobrar n, ele quadruplica.

**A ideia de Knight (1966).** Depois de ordenar os pares (x, y) por x (e, quando x empata, por y), um par é discordante exatamente quando os seus y estão em ordem trocada, o que se chama uma **inversão**. E as inversões podem ser contadas **durante** um merge sort: na hora de juntar as duas metades, quando o próximo valor sai da metade da direita, ele forma uma inversão com cada valor que ainda resta na metade da esquerda, e a conta soma todos de uma vez.

Exemplo, com x já em ordem e y = [3, 1, 2, 5, 4]:

```text
dividir:        [3, 1]        [2, 5, 4]
dentro de cada:  (3, 1) → 1    (5, 4) → 1
juntar [1, 3] com [2, 4, 5]:
  sai 2 (direita), ainda resta o 3 na esquerda → +1, o par (3, 2)
total: 1 + 1 + 1 = 3 inversões → D = 3
```

**O custo.** A contagem é o próprio merge sort, com uma soma a mais na hora de juntar:

```text
T(n) = 2·T(n/2) + n
```

Pelo Teorema Mestre (caso 2: a = 2, b = 2, f(n) = n = n^(log₂ 2)), dá **Θ(n log n)**. A ordenação dos pares também custa n log n, e as contagens de empates são passadas de n. No total, **Θ(n log n)**.

**Medido.** Tempo em milissegundos, comparando a força bruta (que olha cada par) com o algoritmo de Knight, num Apple M5, compilado com `--release` (mediana de 5 rodadas):

| n | força bruta | Knight |
|---|---|---|
| 4.000 | 10,9 ms | 0,40 ms |
| 8.000 | 37,4 ms (×3,4) | 1,0 ms (×2,5) |
| 16.000 | 149,7 ms (×4,0) | 2,2 ms (×2,2) |
| 32.000 | 600,8 ms (×4,0) | 4,9 ms (×2,2) |
| 1.024.000 | — | 199,4 ms |

Ao dobrar n, a força bruta quadruplica e o Knight pouco mais que dobra. Com 1.024.000 valores, o Knight leva 0,2 segundo; a força bruta levaria cerca de 10 minutos (600,8 ms × 4⁵ ≈ 615 s).

### Por que o resumo completo ordena uma vez só

Se o `summary` simplesmente chamasse as funções públicas, a lista seria ordenada **4 vezes**: uma em `mode`, uma em `quartiles`, uma em `iqr` e uma em `five_number_summary`. Na notação O, 4 · n log n continua O(n log n), a mesma classe. **Na prática, porém, a parte da ordenação, que é a mais cara, ficaria cerca de 4 vezes mais lenta.** Por isso o `summary` ordena **uma vez** e reaproveita a lista ordenada com as funções internas `quantile_sorted` (O(1) por consulta) e `mode_sorted` (O(n)). A moda precisa da lista ordenada de qualquer forma, então, para o resumo, ordenar uma vez sai mais barato que chamar o `quickselect` várias vezes.

**Lição:** a notação O diz **como** o custo cresce. Mas as constantes continuam importando na prática.

### Existe algo mais rápido?

- **Quartis, IQR e resumo de cinco números:** poderiam usar o `quickselect` também (três ou cinco seleções de O(n) continuam O(n)). Eles leem a lista ordenada para manter o mesmo caminho do `summary`; é um próximo passo possível.
- **Moda:** com uma tabela hash, daria para contar as frequências em O(n) em média. Mas, no Rust, um `f64` não pode ser usado diretamente como chave de tabela hash (por causa do `NaN` e do 0,0 / −0,0).

### Tabela-resumo

| Medida | Tempo | Espaço extra | De onde vem o custo |
|---|---|---|---|
| Média | O(n) | O(1) | conferência dos dados + 1 passada somando (+3 passadas só se a soma estourar) |
| Variância e desvio padrão | O(n) | O(1) | conferência + média + passada dos desvios |
| Coeficiente de variação | O(n) | O(1) | média + desvio padrão |
| Amplitude | O(n) | O(1) | conferência + 1 passada guardando o mínimo e o máximo |
| Covariância | O(n) | O(1) | conferência + duas médias + passada dos produtos dos desvios |
| Correlação de Pearson | O(n) | O(1) | conferência + médias + maior valor absoluto + 3 passadas de somas |
| Correlação de Kendall | O(n log n) | O(n) | ordenação dos pares + merge sort que conta as inversões + passadas contando blocos |
| Quantil e mediana | O(n) | O(n) | cópia + `quickselect` (O(n) no pior caso) + 1 passada pelo vizinho |
| Moda | O(n log n) | O(n) | ordenação da cópia + 1 passada contando blocos |
| Quartis, IQR e resumo de 5 números | O(n log n) | O(n) | **uma** ordenação + 3 ou 5 consultas de O(1) |
| Resumo completo | O(n log n) | O(n) | **uma** ordenação + algumas passadas de O(n) |
