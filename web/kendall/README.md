# Correlação de Kendall no navegador

Esta pasta serve para **ver a função `statistics::kendall_tau_details` funcionando**, com exemplos prontos ou com os **seus dados**, sem escrever código.

> **A conta não está aqui.** O tau-b e as contagens de pares são calculados em
> [`src/statistics/kendall.rs`](../../src/statistics/kendall.rs). Esta pasta só lê a tabela,
> chama a biblioteca e desenha o resultado.
>
> **Para revisar a estatística, vá direto para `src/statistics/kendall.rs`.** O arquivo começa
> com uma mini-aula: o que são pares concordantes e discordantes, a fórmula do tau-b e o
> algoritmo de Knight (n log n). As funções públicas são `kendall_tau`, `kendall_tau_details`
> e a struct `KendallTau`.

---

## Como abrir

Você precisa do Rust (instalado com o `rustup`) e do Python 3. Não precisa de internet.

**Uma vez só**, ensine o Rust a compilar para o navegador:

```sh
rustup target add wasm32-unknown-unknown
```

**Para gerar a página**, dentro desta pasta (`web/kendall`):

```sh
python3 gerar_pagina.py
```

No fim, aparece `Página gerada: .../kendall.html`. Abra esse arquivo no navegador (dois cliques).
No macOS, também dá para abrir pelo terminal:

```sh
open kendall.html
```

**O que acontece por baixo.** O script entra na pasta `ponte/` e roda:

```sh
cargo build --release --target wasm32-unknown-unknown
```

Isso gera `ponte/target/wasm32-unknown-unknown/release/ponte_kendall.wasm`. O script coloca esse
arquivo (em base64) no lugar do marcador `%WASM_BASE64%` de `pagina.html` e grava o resultado em
`kendall.html`. O WebAssembly vai dentro da página porque o navegador não deixa uma página aberta
como arquivo (`file://`) baixar outro arquivo ao lado dela.

O `kendall.html` é gerado, por isso não vai para o git (está no `.gitignore` desta pasta).

---

## Use os seus dados

1. **Coloque a tabela na página.** Há dois jeitos:
   - colar a tabela na caixa de texto (vale copiar células de uma planilha); ou
   - clicar em **Abrir um arquivo CSV** e escolher o arquivo (`.csv`, `.txt` ou `.tsv`).
2. **Escolha as duas colunas** (coluna x e coluna y).
3. Clique em **Calcular**.

Ao abrir um arquivo, a página já calcula as duas primeiras colunas. Para comparar outras, escolha
e clique em Calcular. x e y precisam ser colunas diferentes: a página avisa se as duas forem a
mesma.

Arquivos salvos pelo Excel são reconhecidos nos três formatos de texto mais comuns: UTF-8,
Windows-1252 (o padrão de planilhas antigas no Windows) e "Texto Unicode" (UTF-16).

**Formatos aceitos:**

| Separador | Decimal | Exemplo |
|---|---|---|
| vírgula | ponto | `1.5,4.5` |
| ponto e vírgula | vírgula | `1,5;4,5` |
| tabulação (o que vem ao copiar de uma planilha) | vírgula ou ponto | `1,5` (tab) `4,5` |

- A **primeira linha** tem os nomes das colunas.
- Cada linha precisa estar completa: valor faltando, texto no lugar de número e infinito viram
  mensagem de erro, com o número da linha.
- Não use separador de milhar (`1.234,5`): escreva `1234,5`.

**Arquivo de exemplo:** [`exemplos/horas_e_notas.csv`](exemplos/horas_e_notas.csv) (12 linhas,
com ponto e vírgula e vírgula decimal). O resultado esperado é:

| tau-b | C | D | n₁ | n₂ | n₃ |
|---|---|---|---|---|---|
| 0,840 | 60 | 5 | 0 | 1 | 0 |

**Nenhum dado sai do seu computador.** O navegador lê o arquivo ali mesmo, e a conta roda na
própria página.

---

## O que a página mostra

Depois de clicar em Calcular:

- uma frase com a tendência (mesmo sentido, sentidos opostos ou equilíbrio) e quantos pares são
  concordantes, discordantes e empatados, em número e em porcentagem;
- um aviso quando há mais pares empatados do que não empatados (veja o Anscombe IV);
- o **tau-b**, com 3 casas decimais;
- a **régua** de −1 a 1, com o Kendall (azul) e o **Pearson** (cinza) lado a lado;
- a **barra dos pares**: concordantes (verde), discordantes (rosa) e empatados (cinza);
- a tabela **"De onde vem o número"**: n, n₀, C, D, n₁, n₂ e n₃;
- a **fórmula do tau-b preenchida** com esses números, e de onde vem o C;
- "Como ler": o que o sinal quer dizer, o efeito dos empates, a comparação com o Pearson e o
  tempo que a conta levou no navegador;
- o **gráfico de dispersão** (cada ponto é uma linha da tabela).

Um tau-b entre −0,1 e 0,1 aparece como "quase nenhuma tendência". É só uma convenção de leitura
da página, e ela avisa isso na tela.

Quando não há resposta, a página mostra **Sem resultado**, com o motivo e uma dica.

---

## Exemplos prontos e situações especiais

Todos abrem pelos botões e pelo menu **Testar uma situação especial**. Para abrir um caso direto,
acrescente o código ao fim do endereço da página (por exemplo, `kendall.html#especial=u`) e
recarregue a página. Sem nada depois de `kendall.html`, a página abre com o exemplo dos dois juízes.

### Os 6 exemplos

| Botão | Link | tau-b esperado | O que observar |
|---|---|---|---|
| Dois juízes (fictício) | `#exemplo=juizes` | 0,822 | C = 41, D = 4 |
| Notas de 1 a 5 (muitos empates) | `#exemplo=satisfacao` | 0,752 | C = 125, D = 7, 58 pares empatados |
| Anscombe I | `#exemplo=anscombe-1` | 0,636 | |
| Anscombe II | `#exemplo=anscombe-2` | 0,564 | |
| Anscombe III | `#exemplo=anscombe-3` | 0,964 | |
| Anscombe IV | `#exemplo=anscombe-4` | 0,426 | aviso: a maioria dos pares (45 de 55) está empatada |

Os quatro conjuntos de Anscombe têm quase o mesmo Pearson (de 0,816 a 0,817). O Kendall muda,
porque olha a ordem dos pontos.

### As 19 situações especiais

| Link | No menu | Esperado |
|---|---|---|
| `#especial=tudo-zero` | Tabela toda zerada | Sem resultado: todos os valores das duas colunas são iguais (a conta fica 0 ÷ 0) |
| `#especial=coluna-constante` | Uma coluna constante (y todo igual a 1) | Sem resultado: todos os valores de "y" são iguais |
| `#especial=uma-linha` | Uma linha só | Sem resultado: são necessárias pelo menos 2 linhas |
| `#especial=duas-linhas` | Só duas linhas | −1 (um único par, discordante) |
| `#especial=curva-crescente` | Sempre crescente, mas curva (y = eˣ) | 1 (Pearson 0,717) |
| `#especial=curva-decrescente` | Sempre decrescente, mas curva (y = 1/x) | −1 (Pearson −0,809) |
| `#especial=u` | Relação em U (y = x²) | 0: 25 concordantes, 25 discordantes, 5 empatados (Pearson 0) |
| `#especial=extremo` | Um valor extremo (1 milhão) | 0,822, o mesmo de quando o último valor era 10 (Pearson 0,522) |
| `#especial=zero-negativo` | 0 e −0 na mesma coluna | 0,816: o 0 e o −0 empatam (n₁ = 1) |
| `#especial=enormes` | Números enormes (10³⁰⁰) | 0,956 |
| `#especial=escalas` | Escalas extremas (10⁻²⁰⁰ e 10²⁰⁰) | 0,956, o mesmo dos números enormes |
| `#especial=vazia` | Tabela vazia | Erro de leitura: o texto está vazio |
| `#especial=so-nomes` | Só os nomes, sem nenhuma linha | Erro de leitura: faltam as linhas com os valores |
| `#especial=faltando` | Valor faltando | Erro de leitura na linha 3: falta o valor da coluna "y" |
| `#especial=texto` | Texto no lugar de número | Erro de leitura na linha 3: "quatro" não é um número |
| `#especial=infinito` | Infinito (inf) | Erro de leitura na linha 3: valor infinito |
| `#especial=sem-nomes` | Primeira linha sem nomes | Erro de leitura: a primeira linha só tem números |
| `#especial=linhas-tortas` | Linha com valores a menos | Erro de leitura na linha 3: esperava 3 valores, encontrou 2 |
| `#especial=grande` | Muitas linhas (100 mil) | 0,499, em uma fração de segundo |

As linhas são contadas como num editor de texto: a linha dos nomes é a linha 1.

---

## Como a ponte funciona

O navegador roda WebAssembly, mas só troca **números** com ele. Para passar textos (a tabela e
os nomes das colunas), a página e a ponte (`ponte/src/lib.rs`) seguem um caminho simples:

1. **`reservar(tamanho)`**: a ponte separa um espaço na memória. A página escreve ali os textos,
   um depois do outro.
2. **`colunas(...)`** ou **`calcular(...)`**: a página diz onde começa cada texto e qual o
   tamanho dele. A função faz o trabalho, guarda a resposta em JSON e devolve o tamanho da
   resposta.
3. **`saida()`**: diz onde está a resposta. A página lê esse trecho e o transforma em JSON.

`colunas` devolve os nomes das colunas e o número de linhas. `calcular` devolve o resultado, ou
`{"ok": false, "erro": ..., "dica": ...}`.

**De onde vem cada coisa:**

| O que aparece | Quem calcula |
|---|---|
| tau-b e contagens de pares | `statistics::kendall_tau_details` (`src/statistics/kendall.rs`) |
| Pearson | `statistics::correlation` (`src/statistics/correlation.rs`) |
| leitura da tabela | `DataTable::from_text` (`src/statistics/regression/table.rs`) |
| gráfico de dispersão | `scatter_plot_svg` (`src/statistics/regression/plot.rs`) |
| régua e barra dos pares | a página, com os números que recebeu |

A ponte só copia os campos de `KendallTau` para o JSON:

| JSON | `KendallTau` |
|---|---|
| `tau` | `tau_b` |
| `n` | `n` |
| `pares` | `pairs` (n₀) |
| `c` | `concordant` (C) |
| `d` | `discordant` (D) |
| `ex` | `tied_x` (n₁) |
| `ey` | `tied_y` (n₂) |
| `e2` | `tied_both` (n₃) |

Antes de chamar a biblioteca, a ponte confere os dois casos em que ela responderia `None` com uma
tabela já lida (menos de 2 linhas e coluna constante). Assim a página consegue explicar o motivo.

**Como a ponte chega ao código do repositório.** Ela não copia nada: inclui os arquivos com
`#[path]`. Entram a pasta `src/statistics/` (pelo `mod.rs`) e quatro arquivos de busca e
ordenação que a estatística usa: `src/searching/min.rs`, `src/searching/quickselect.rs`,
`src/sorting/insertion_sort.rs` e `src/sorting/merge_sort.rs`. As pastas inteiras não entram
porque outros arquivos delas usam pacotes externos, e a ponte não tem dependências.

### Os arquivos

| Arquivo | O que faz |
|---|---|
| `pagina.html` | O molde da página: textos, exemplos, régua e barra. O marcador `%WASM_BASE64%` é trocado pelo WebAssembly. |
| `gerar_pagina.py` | Compila a ponte para WebAssembly e grava `kendall.html`. |
| `kendall.html` | A página pronta. É gerada, por isso fica fora do git. |
| `.gitignore` | Tira `kendall.html` do git. |
| `ponte/Cargo.toml` | O pacote `ponte_kendall`: sem dependências e com `[workspace]` próprio, separado do projeto principal. |
| `ponte/Cargo.lock` | Arquivo do Cargo que registra as versões (aqui, só o próprio pacote). |
| `ponte/src/lib.rs` | Inclui os arquivos do repositório e expõe `reservar`, `colunas`, `calcular` e `saida`. Tem 6 testes. |
| `exemplos/horas_e_notas.csv` | Arquivo de exemplo para o botão Abrir um arquivo CSV. |

---

## Testes da ponte

Dentro desta pasta:

```sh
cd ponte && cargo test
```

Isso roda os **6 testes da ponte** e também os testes dos arquivos que ela inclui: os de
`src/statistics/` (entre eles, os do Kendall) e os dos quatro arquivos de busca e ordenação. No
fim deve aparecer `test result: ok.` (hoje são 326 testes; o número pode mudar).

Os 6 testes da ponte conferem:

- textos com aspas e quebras de linha viram JSON válido;
- o Anscombe IV traz as contagens certas (C = 10, D = 0, n₁ = 45);
- uma tabela com ponto e vírgula e vírgula decimal é lida e calculada;
- uma coluna constante dá uma mensagem que explica o motivo;
- uma tabela com uma linha só pede pelo menos 2 linhas;
- um erro de leitura vem com a dica.

---

## O que esta versão não faz

- Não calcula **valor-p** nem **intervalo de confiança**: mostra o tamanho da associação, sem
  teste de hipótese.
- Calcula só o **tau-b** (a versão com correção para empates). O tau-a e o tau-c não estão aqui.
- Não aceita **valores faltantes**: a linha inteira precisa estar completa.

---

## Usar a função no seu código (opcional)

Dentro do projeto, com o mesmo `use` do guia [`src/statistics/README.md`](../../src/statistics/README.md):

```rust
use crate::statistics::kendall_tau_details;

let x = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0];
let y = [1.0, 3.0, 2.0, 5.0, 6.0, 8.0];

if let Some(k) = kendall_tau_details(&x, &y) {
    println!("tau-b = {:.4}", k.tau_b); // tau-b = 0.9661
    println!("C = {}, D = {}, n₁ = {}", k.concordant, k.discordant, k.tied_x); // C = 14, D = 0, n₁ = 1
}
```

A função responde `None` quando as listas têm tamanhos diferentes, há menos de 2 pares, aparece
`NaN` ou infinito, ou uma das listas é constante.
