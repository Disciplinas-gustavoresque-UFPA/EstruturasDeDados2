# Regressão linear simples

Este guia explica a regressão linear simples do projeto: o que ela responde, como cada número é calculado (com um exemplo feito à mão), como usar o código e a página no navegador, e o que acontece nas situações estranhas. Não é preciso saber estatística para acompanhar.

O código está em `src/statistics/regression/`. Ele reaproveita a média e a correlação do módulo de estatística descritiva (`src/statistics/`); a seção "Código reaproveitado" lista tudo o que vem de outras partes do projeto.

## Para que serve

A pergunta é sempre do mesmo tipo: **quando uma coisa aumenta, a outra tende a aumentar (ou diminuir) junto?** Por exemplo: alunos que estudam mais horas tiram notas maiores?

A regressão responde em duas etapas:

1. **O teste:** a relação que aparece nos dados é forte o bastante para não ser só obra do acaso?
2. **A reta:** se for, qual é a reta que melhor descreve a relação? Com ela dá para dizer "cada hora a mais de estudo vale, em média, 0,35 ponto na nota".

Quando o usuário passa uma tabela com várias colunas, ele escolhe uma delas como **variável resposta** (a que quer explicar, como a nota). A análise faz uma regressão simples da resposta contra **cada outra coluna, uma de cada vez**.

## O vocabulário

| Termo | O que significa |
|---|---|
| **Variável resposta** (ou dependente), y | O que queremos explicar ou prever. Ex.: a nota. |
| **Variável explicativa** (ou independente, ou preditora), x | O que usamos para explicar. Ex.: as horas de estudo. |
| **Correlação**, r | Número de −1 a 1 que mede a força da relação **em linha reta**. Perto de 1: sobem juntos; perto de −1: um sobe e o outro desce; perto de 0: sem relação linear. |
| **ρ** (rô) | A correlação "verdadeira", da população inteira. A amostra só dá uma estimativa dela, o r. |
| **Hipótese nula**, H₀ | A suposição de que **não** há relação (ρ = 0). O teste verifica se os dados contradizem essa suposição. |
| **p-valor** | A chance de, se não houvesse relação nenhuma, aparecer nos dados uma relação tão forte quanto a observada. p-valor pequeno = difícil de ser acaso. |
| **Nível de significância**, α | O limite combinado antes de olhar os dados (o usual é 0,05). Se p-valor < α, concluímos que há evidência de relação. |
| **Graus de liberdade**, gl | Na regressão simples, n − 2 (n = número de linhas). Eles definem a forma exata da curva usada no teste. |
| **Intercepto**, β₀ | Onde a reta corta o eixo vertical: o valor previsto de y quando x = 0. |
| **Inclinação**, β₁ | Quanto y muda, em média, quando x aumenta 1 unidade. |
| **β̂ ("beta chapéu")** | O chapéu indica **estimativa**: β̂₁ é o valor calculado a partir dos dados para o β₁ desconhecido. |
| **Resíduo**, e | A diferença entre o valor observado e o valor previsto pela reta: e = y − ŷ. |
| **R²** | A fração da variação de y que a reta explica (de 0 a 1). |
| **Erro-padrão**, EP | O quanto uma estimativa "balançaria" se repetíssemos o estudo com outra amostra. |
| **Intervalo de confiança** | Uma faixa de valores plausíveis para o parâmetro. "Intervalo de 95%" quer dizer que o método acerta em 95% das amostras. |

## Como a análise funciona

```text
tabela de dados + nome da resposta + α
        │
        ▼
 conferir a tabela ──── problema? → para, e a mensagem diz qual e o que fazer
        │
        ▼
 para cada outra coluna (x):
        │
        ├─ conferir x ──── constante ou escala extrema? → "não calculável" (as outras seguem)
        │
        ├─ calcular r, a reta candidata e os resíduos
        │
        ├─ testar:  t = β̂₁ ÷ EP(β̂₁),  com n − 2 graus de liberdade  →  p-valor
        │
        └─ decidir:  p-valor < α ?
                 sim → devolve o teste e o modelo (β̂₀, β̂₁, erros-padrão, intervalos, R²)
                 não → devolve só o teste ("sem evidência de relação linear")
        │
        ▼
 avisos: amostra pequena, ajuste perfeito, vários testes de uma vez
```

## Exemplo resolvido à mão

Cinco alunos, com horas de estudo (x) e nota (y):

| Aluno | x | y | x − x̄ | y − ȳ | (x − x̄)² | (y − ȳ)² | (x − x̄)(y − ȳ) |
|---|---|---|---|---|---|---|---|
| 1 | 1 | 2 | −2 | −3,2 | 4 | 10,24 | 6,4 |
| 2 | 2 | 4 | −1 | −1,2 | 1 | 1,44 | 1,2 |
| 3 | 3 | 5 | 0 | −0,2 | 0 | 0,04 | 0 |
| 4 | 4 | 7 | 1 | 1,8 | 1 | 3,24 | 1,8 |
| 5 | 5 | 8 | 2 | 2,8 | 4 | 7,84 | 5,6 |
| **Soma** | 15 | 26 | | | **Sxx = 10** | **Syy = 22,8** | **Sxy = 15** |

As médias são x̄ = 15 ÷ 5 = 3 e ȳ = 26 ÷ 5 = 5,2.

**Passo 1: a correlação.**

```text
r = Sxy ÷ √(Sxx × Syy) = 15 ÷ √(10 × 22,8) = 15 ÷ 15,0997 = 0,9934
```

**Passo 2: a reta candidata (método dos mínimos quadrados).** É a reta que deixa a menor soma dos quadrados dos resíduos:

```text
β̂₁ = Sxy ÷ Sxx = 15 ÷ 10 = 1,5
β̂₀ = ȳ − β̂₁ × x̄ = 5,2 − 1,5 × 3 = 0,7
reta: ŷ = 0,7 + 1,5·x
```

**Passo 3: os resíduos.**

| x | y | ŷ = 0,7 + 1,5x | resíduo e = y − ŷ | e² |
|---|---|---|---|---|
| 1 | 2 | 2,2 | −0,2 | 0,04 |
| 2 | 4 | 3,7 | 0,3 | 0,09 |
| 3 | 5 | 5,2 | −0,2 | 0,04 |
| 4 | 7 | 6,7 | 0,3 | 0,09 |
| 5 | 8 | 8,2 | −0,2 | 0,04 |
| | | | **SQRes =** | **0,30** |

```text
erro-padrão residual   s = √(SQRes ÷ (n − 2)) = √(0,30 ÷ 3) = 0,3162
erro-padrão de β̂₁      EP(β̂₁) = s ÷ √Sxx = 0,3162 ÷ √10 = 0,1
```

**Passo 4: o teste.**

```text
t = β̂₁ ÷ EP(β̂₁) = 1,5 ÷ 0,1 = 15          graus de liberdade = 5 − 2 = 3
```

O p-valor de t = 15 com 3 graus de liberdade é 0,00064 (a conta está na seção "Como o computador calcula o p-valor"). Como 0,00064 < 0,05, **há evidência de relação linear**: estudar mais está associado a notas maiores.

**Passo 5: o restante do modelo.**

```text
R² = 1 − SQRes ÷ Syy = 1 − 0,30 ÷ 22,8 = 0,9868        (a reta explica 98,7% da variação)
valor crítico da t (95%, 3 gl): t* = 3,1824
intervalo de 95% para β₁: 1,5 ± 3,1824 × 0,1 = de 1,18 a 1,82
EP(β̂₀) = s × √(1/n + x̄² ÷ Sxx) = 0,3162 × √(0,2 + 0,9) = 0,3317
```

Leitura: cada hora a mais de estudo está associada, em média, a 1,5 ponto a mais na nota (de 1,18 a 1,82, com 95% de confiança).

Esses mesmos números são conferidos no teste `test_hand_example_model`, em `simple_tests.rs`.

## Por que o teste da correlação e o da inclinação são o mesmo

Testar "a correlação é zero?" (ρ = 0) e "a inclinação é zero?" (β₁ = 0) parecem perguntas diferentes, mas na regressão **simples** dão exatamente o mesmo t:

```text
t = β̂₁ ÷ EP(β̂₁) = r × √(n − 2) ÷ √(1 − r²)
```

No exemplo: 0,9934 × √3 ÷ √(1 − 0,9934²) = 15, o mesmo valor. Também vale R² = r² (0,9934² = 0,9868). Por isso o código faz um teste só, e o t e o p-valor da inclinação são os do teste de correlação. Consequência prática: quando o teste é significativo, o intervalo de confiança de β₁ **nunca** contém o zero.

O código calcula t pela forma com os resíduos (β̂₁ ÷ EP(β̂₁)). Ela é mais precisa quando r está muito perto de ±1: a outra forma subtrai 1 − r² com r ≈ 1 e perde quase todos os dígitos.

**Por que n − 2 graus de liberdade?** Para calcular os resíduos, dois números foram estimados a partir dos próprios dados (β̂₀ e β̂₁). Com n pontos, sobram n − 2 "informações livres" para medir o quanto os pontos se espalham em volta da reta. Com n = 2, a reta passa exatamente pelos dois pontos e não sobra nada: por isso a análise exige pelo menos 3 linhas.

## Como o computador calcula o p-valor

O p-valor é a área nas duas pontas da curva t de Student, além de −|t| e de |t|. Os livros trazem essa área numa tabela impressa. O código a calcula com uma fórmula exata para graus de liberdade inteiros (Abramowitz e Stegun, fórmulas 26.7.3 e 26.7.4):

```text
θ = arco-tangente(t ÷ √gl)

gl = 1:         A = (2/π)·θ
gl ímpar ≥ 3:   A = (2/π)·[θ + sen θ·cos θ·(1 + (2/3)cos²θ + (2·4)/(3·5)cos⁴θ + …)]
gl par:         A = sen θ·[1 + (1/2)cos²θ + (1·3)/(2·4)cos⁴θ + …]

p-valor = 1 − A
```

A é a área do meio da curva, entre −t e t. A soma entre colchetes tem um número fixo de parcelas, cerca de gl/2.

No exemplo (t = 15, gl = 3, ímpar):

```text
θ = arco-tangente(15 ÷ √3) = 1,45584 radiano
sen θ = 0,99340      cos θ = 0,11471      sen θ × cos θ = 0,11395
gl = 3: a soma entre colchetes tem só o 1
A = (2/π) × (1,45584 + 0,11395 × 1) = 0,999357
p-valor = 1 − 0,999357 = 0,000643
```

Dois cuidados do código, explicados na documentação de `student_t.rs`:

- **Um atalho seguro:** com muitos graus de liberdade, as parcelas ficam minúsculas. A soma para quando tudo o que falta somar já não muda nenhum dígito do resultado.
- **P-valores muito pequenos:** a conta `1 − A` perderia todos os dígitos quando A é quase 1. Por isso, quando o p-valor é menor que 0,001, o código soma direto as parcelas que a soma finita deixou de fora, todas positivas, sem subtração. O resultado fica exato até os menores números que o computador guarda (conferido contra valores de referência de 10⁻³⁰⁰ até 1, com 1 a 100 000 graus de liberdade). A página mostra "< 0,0001" só para facilitar a leitura.

O **valor crítico** t\* (usado nos intervalos de confiança) é achado "de trás para a frente", por bissecção: o código procura o t cujo p-valor é exatamente α, cortando o intervalo de busca ao meio até não poder mais.

## Como usar no código

O módulo `statistics` está declarado no `src/main.rs`. Dentro do projeto, a regressão é usada assim:

```rust
use crate::statistics::regression::{simple_linear_regression, DataTable, regress_on_each};

// 1. Um par de listas (x, y), com α = 0,05.
let horas = [1.0, 2.0, 3.0, 4.0, 5.0];
let notas = [2.0, 4.0, 5.0, 7.0, 8.0];
let resultado = simple_linear_regression(&horas, &notas, 0.05).unwrap();
println!("r = {}, p-valor = {}", resultado.test.r, resultado.test.p_value);
if let Some(modelo) = &resultado.model {
    println!("ŷ = {} + {}·x", modelo.intercept.estimate, modelo.slope.estimate);
    println!("previsão para 6 horas: {}", modelo.predict(6.0));
}

// 2. Uma tabela inteira: a resposta contra cada outra coluna.
let tabela = DataTable::from_text("horas;nota;sono\n1;2;7\n2;4;5\n3;5;8\n4;7;6\n5;8;7").unwrap();
let analise = regress_on_each(&tabela, "nota", 0.05).unwrap();
for variavel in &analise.results {
    match &variavel.outcome {
        Ok(r) => println!("{}: p-valor = {}", variavel.explanatory, r.test.p_value),
        Err(erro) => println!("{}: {erro}", variavel.explanatory),
    }
}
for aviso in &analise.warnings {
    println!("aviso: {aviso}");
}
```

| Função ou tipo | Arquivo | O que faz |
|---|---|---|
| `t_two_sided_p_value(t, gl)` | `student_t.rs` | p-valor bilateral da t de Student |
| `t_critical_value(α, gl)` | `student_t.rs` | valor crítico bilateral (para os intervalos) |
| `simple_linear_regression(x, y, α)` | `simple.rs` | teste + modelo de um par (x, y) |
| `DataTable` | `table.rs` | a tabela de dados: `from_text`, `add_column`, `column`, `column_names` |
| `regress_on_each(tabela, resposta, α)` | `analysis.rs` | a resposta contra cada outra coluna, com avisos |
| `scatter_plot_svg`, `residual_plot_svg` | `plot.rs` | gráficos de dispersão e de resíduos em SVG |

Todos os erros têm uma mensagem em português, que diz o problema e onde ele está: `println!("{erro}")`.

## A tabela de dados ("data frame")

Rust não tem um "data frame" pronto sem pacotes externos, então o módulo traz uma tabela mínima, a `DataTable`: colunas numéricas com nome, todas do mesmo tamanho. Ela lê o texto de uma planilha:

- a **primeira linha** tem os nomes; as outras, os valores;
- o **separador** é descoberto sozinho: tabulação (ao copiar células de uma planilha), ponto e vírgula com **vírgula decimal** (`70,5;1,75`, o padrão brasileiro) ou vírgula com **ponto decimal** (`70.5,1.75`);
- espaços, aspas em volta dos nomes ou dos valores, linhas em branco e o fim de linha do Windows são ignorados;
- um campo **entre aspas** pode ter o separador dentro: `"nota, final"` é um nome só, e duas aspas seguidas valem uma aspa. Aspas abertas e nunca fechadas dão erro com o número da linha, e um campo entre aspas não pode ocupar mais de uma linha.

Uma tabela criada sem erro sempre tem nomes únicos, colunas do mesmo tamanho e só números finitos.

## A página no navegador

A pasta `web/regressao_linear/` tem uma página que roda a análise no navegador. O código Rust é compilado para **WebAssembly**, sem nenhum pacote externo:

```text
rustup target add wasm32-unknown-unknown    (uma vez só)
cd web/regressao_linear
python3 gerar_pagina.py
```

O script compila a ponte (`ponte/src/lib.rs`) e gera `regressao_linear.html`, que abre com dois cliques. Esse arquivo é gerado (leva o WebAssembly embutido) e, por isso, não fica no repositório: quem quiser ver a página roda o script. O script precisa do Python 3. Sem Python, dá para fazer os mesmos passos à mão: compilar a ponte (`cargo build --release --target wasm32-unknown-unknown`, dentro de `ponte/`) e, numa cópia de `pagina.html`, trocar `%WASM_BASE64%` pelo arquivo `ponte_regressao.wasm` em base64 e `%NOTAS_CSV%` pelo conteúdo de `exemplos/notas_ficticias.csv`, com as quebras de linha escritas como `\n`. A página:

1. recebe a tabela (colada ou de um exemplo, como as notas fictícias e o quarteto de Anscombe);
2. deixa escolher a resposta e o α;
3. mostra uma linha por variável explicativa (r, t, p-valor, decisão, reta e R²) e, para a variável escolhida:
   - o veredito numa frase e uma "régua" que mostra onde o p-valor cai em relação ao α;
   - a equação, a leitura de cada número em palavras e a tabela dos parâmetros;
   - um campo para prever y, que avisa quando o x está fora da faixa observada;
   - os gráficos de dispersão (com a reta) e de resíduos.

O menu "Testar uma situação especial" carrega de uma vez cada caso da seção a seguir.

**Como a ponte funciona:** o navegador só troca números com o WebAssembly. A página escreve os textos (a tabela, o nome da resposta) num espaço de memória que a ponte reserva, chama a função e lê a resposta em formato JSON. Todas as contas são da biblioteca; a página só mostra.

A ponte é um pacote separado, sem nenhuma dependência, porque a estatística fica no programa (`src/main.rs`), e não na biblioteca (`src/lib.rs`). Ela inclui, pelo caminho dos arquivos, só o que a página usa: o módulo de estatística e quatro arquivos de busca e ordenação (`min`, `quickselect`, `insertion_sort` e `merge_sort`). As pastas inteiras de busca e ordenação ficam de fora, porque outros arquivos delas usam pacotes externos (`serde` e `rand`).

## Situações especiais

A turma sempre pergunta "e se for tudo zero?". Esta é a lista completa do que acontece.

**Param a análise.** A mensagem diz o problema e pede para corrigir os dados ou trocar de conjunto de dados:

| Situação | Mensagem (resumida) |
|---|---|
| texto vazio | Nenhum dado foi informado. |
| só a linha dos nomes | Faltam as linhas com os valores. |
| primeira linha só com números | A primeira linha deve ter os nomes das colunas. |
| nome vazio ou repetido | A coluna está sem nome / há duas colunas com o mesmo nome. |
| linha com valores a mais ou a menos | Linha 3: esperava 3 valores, encontrou 2. |
| valor faltando | Linha 3: falta o valor da coluna "y". |
| texto no lugar de número | Linha 3: o valor "quatro" não é um número. |
| `NaN` ou infinito | Linha 3: a coluna tem um valor infinito ou NaN. |
| aspas abertas e nunca fechadas | Linha 3: há aspas abertas e não fechadas. |
| resposta inexistente | A variável resposta não está na tabela. |
| só a coluna da resposta | É preciso pelo menos mais uma coluna. |
| menos de 3 linhas | A regressão precisa de pelo menos 3 (gl = n − 2). |
| **resposta constante** (tudo 0, tudo 1…) | Não há variação para explicar. |
| α fora de (0, 1) | α precisa estar entre 0 e 1. |

**Uma coluna não roda, mas as outras sim:**

| Situação | O que aparece |
|---|---|
| **explicativa constante** (tudo 0, tudo 1…) | "não calculável": sem variação em x, não existe inclinação. |
| escalas extremas (x ~ 10⁻²⁰⁰ e y ~ 10²⁰⁰) | "não calculável": a inclinação (~10⁴⁰⁰) não cabe no computador; sugere mudar a unidade. |

**Rodam, com aviso:**

| Situação | O que acontece |
|---|---|
| menos de 10 linhas | Aviso de amostra pequena: o teste tem pouco poder. |
| reta perfeita (ex.: y = 2x + 1) | r = ±1, t infinito, p-valor 0, erros-padrão 0. Aviso: confira se a coluna não é a própria resposta. |
| várias explicativas | Aviso de comparações múltiplas: com k testes a 5%, a chance de pelo menos um falso "significativo" é 1 − 0,95ᵏ (10% com 2, 23% com 5, 40% com 10). |

**Rodam normalmente:**

| Situação | O que acontece |
|---|---|
| números enormes (10³⁰⁰) ou minúsculos (10⁻³⁰⁰) | As contas são feitas com os dados divididos pelo maior valor (a mesma técnica da `correlation`), sem estourar. |
| relação curva (ex.: uma parábola) | r ≈ 0 e "sem evidência de relação linear". O gráfico mostra a curva: a relação existe, mas não é uma reta. |
| tabela grande (100 mil linhas) | Roda; o gráfico desenha uma amostra de 5.000 pontos e avisa. |

## Complexidade

Com n linhas, k colunas explicativas e gl = n − 2:

| Etapa | Tempo | Espaço extra |
|---|---|---|
| ler a tabela (`from_text`) | O(tamanho do texto) | O(n·k) para guardar os números |
| números-resumo e resíduos de um par | O(n), um número fixo de passadas | O(1) |
| p-valor | O(gl) no pior caso; em geral bem menos, por causa do atalho | O(1) |
| valor crítico (bissecção, ~60 a 70 voltas) | O(gl) por volta | O(1) |
| análise completa | O(k·n) | O(k) para os resultados |
| gráficos | O(n) | texto O(min(n, 5.000)) |

## Testes e validação

- **81 testes automáticos** em `src/statistics/regression/`, organizados assim:

  | Arquivo | Testes | O que conferem |
  |---|---|---|
  | `student_t.rs` | 14 | p-valores (inclusive os minúsculos, até 10⁻¹⁵²) e valores críticos contra uma tabela de referência |
  | `simple_tests.rs` | 22 | o exemplo deste guia, o quarteto de Anscombe e cada erro |
  | `table_tests.rs` | 22 | cada formato de texto (inclusive campos entre aspas) e cada erro de leitura |
  | `analysis_tests.rs` | 14 | a ordem dos resultados, os avisos e uma tabela de 100 mil linhas |
  | `plot_tests.rs` | 9 | um círculo por ponto e os pontos de uma reta perfeita desenhados sobre a reta |

- **Comparação em massa:** 3.000 conjuntos sorteados de 10 tipos, com n de 3 a 500 (relação forte, fraca, nula, negativa, com ponto discrepante, números inteiros, escalas de 10²⁵⁰ e 10⁻²⁵⁰ e retas quase perfeitas). O resultado:
  - **Decisões:** nenhuma diferente da referência.
  - **Coeficientes e intervalos:** concordam em pelo menos 10 algarismos significativos.
  - **Desempate por aritmética exata** (frações, sem arredondamento), nos poucos casos em que houve diferença:
    - **retas quase perfeitas:** o erro-padrão deste código ficou mais perto do valor exato;
    - **retas exatas:** este código deu r = ±1 e erro-padrão 0, enquanto a referência deu ruído de arredondamento;
    - **n = 3 com reta quase perfeita:** este código acertou o t exato (por exemplo, −8,09·10⁷), e a referência, que calcula t a partir de r, perdeu os dígitos.
  - **Onde o ruído é deste código:** num conjunto com r exatamente 0, ele deu r = 3·10⁻¹⁶. Isso não muda nada: o p-valor fica perto de 1 e não há modelo.
- **No navegador:** cada situação especial da tabela acima foi aberta no Chrome, assim como as interações (clicar em outra variável, prever, trocar o α, colar texto com vírgula decimal).

Para rodar:

```text
cargo test regression
```

## Limitações e próximos passos

Esta versão faz de propósito o mínimo necessário para o teste e a reta. **Não** verifica:

- os **pressupostos** da regressão: erros com distribuição normal, variância constante (sem "funil" no gráfico de resíduos) e observações independentes;
- a **análise formal dos resíduos** (o gráfico de resíduos está lá só para olhar);
- **pontos influentes**: um único ponto pode puxar a reta (é o caso do quarteto de Anscombe IV);
- **relações curvas**: uma relação forte, mas não linear, pode dar r ≈ 0;
- **comparações múltiplas**: só avisa, sem correção como a de Bonferroni;
- **multicolinearidade** e **regressão múltipla**: cada explicativa é olhada sozinha.

O **quarteto de Anscombe**, que está nos exemplos da página, mostra por que isso importa. São quatro conjuntos com a mesma correlação (0,816), a mesma reta (ŷ ≈ 3 + 0,5x) e o mesmo p-valor, mas com formas completamente diferentes no gráfico. Os números sozinhos não bastam: é preciso olhar os gráficos e, numa próxima versão, analisar os resíduos.

## Código reaproveitado

| De onde | O quê | Como é usado |
|---|---|---|
| Estatística descritiva, `src/statistics/` (PR #53) | `mean` e `correlation` | a regressão chama as duas diretamente: a média de x e de y, e o r |
| Ordenação, `src/sorting/merge_sort.rs` (emanumc, PR #5) | `merge_sort` | usado pelo módulo de estatística (mediana e quantis); a regressão não o chama, mas ele entra na compilação da página, porque a ponte inclui o módulo de estatística inteiro |
| Busca, `src/searching/min.rs` (emanumc, PR #5) e `src/searching/quickselect.rs` (PR #53) | `min` e `quickselect` | o mesmo caso do `merge_sort` |
| Ordenação, `src/sorting/insertion_sort.rs` (emanumc, PR #5) | `insertion_sort` | usado pelo `quickselect`; entra na página pelo mesmo motivo |

Ideias aproveitadas, sem copiar código:

- **Gráficos em SVG montados como texto, só com a biblioteca padrão:** a mesma técnica dos gráficos do benchmark de busca em texto do PR #115 (artoriuos). As funções de lá são próprias para aquele benchmark, então os gráficos daqui foram escritos do zero.
- **A organização deste guia:** o exemplo resolvido numa tabela e a tabela de custos seguem o guia de contagem de inversões (PR #119, henriquemascarenhas7); a parte de como usar e como rodar segue o guia do Rabin–Karp (PR #110, Motaromc); testes, limitações e referências seguem os guias de criptografia em `docs/criptografia/` (tiagoguerreirodev).

## Referências

- Abramowitz, M.; Stegun, I. A. *Handbook of Mathematical Functions*. National Bureau of Standards, 1964. Seção 26.7, fórmulas 26.7.3 e 26.7.4 (área da t de Student para graus de liberdade inteiros).
- Anscombe, F. J. Graphs in Statistical Analysis. *The American Statistician*, v. 27, n. 1, p. 17–21, 1973.
- Bussab, W. O.; Morettin, P. A. *Estatística Básica*. 9. ed. São Paulo: Saraiva, 2017. Capítulo de correlação e regressão.
- Montgomery, D. C.; Peck, E. A.; Vining, G. G. *Introduction to Linear Regression Analysis*. 6. ed. Wiley, 2021. Capítulo 2 (regressão linear simples).
