# Regressão linear simples

Esta pasta tem a regressão linear simples do projeto: um teste de correlação (com o p-valor da t de Student calculado à mão) e, quando ele é significativo, a reta `ŷ = β̂₀ + β̂₁·x`. Com uma tabela de várias colunas, a variável resposta é cruzada com cada outra coluna, uma de cada vez.

**O guia completo** está em [`docs/estatistica/regressao_linear_simples.md`](../../../docs/estatistica/regressao_linear_simples.md). Ele traz o vocabulário, um exemplo resolvido à mão, a conta do p-valor, as situações especiais ("e se for tudo zero?"), a complexidade e os testes.

## Arquivos

| Arquivo | O que tem |
|---|---|
| `mod.rs` | o índice da pasta (o que é público) |
| `student_t.rs` | `t_two_sided_p_value` e `t_critical_value`: o p-valor e o valor crítico da t de Student |
| `simple.rs` | `simple_linear_regression`: o teste e a reta de um par (x, y) |
| `table.rs` | `DataTable`: a tabela de dados (o "data frame"), lida de um texto de planilha |
| `analysis.rs` | `regress_on_each`: a resposta contra cada outra coluna, com os avisos |
| `plot.rs` | `scatter_plot_svg` e `residual_plot_svg`: os gráficos em SVG |
| `*_tests.rs` | os testes de cada arquivo |

Ela reaproveita `mean` e `correlation`, do módulo de estatística descritiva (`src/statistics/`). A lista completa do que vem de outras partes do projeto está na seção "Código reaproveitado" do guia.

## Como rodar

```text
cargo test regression
```

**A página no navegador:** veja `web/regressao_linear/` e a seção "A página no navegador" do guia.
