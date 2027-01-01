# Seleção do k-ésimo: BFPRT, seleção padrão e ordenação

Este experimento compara três caminhos para obter o elemento que ocuparia a
posição `k` de um vetor ordenado. `k` começa em zero. O BFPRT é a implementação
`searching::quickselect` do projeto, com garantia O(n) no pior caso; as outras
referências são `slice::select_nth_unstable` e `slice::sort_unstable` da versão
de Rust registrada no experimento. O benchmark não usa os tempos para provar
complexidade assintótica nem pressupõe que o BFPRT será o mais rápido.

## Matriz do experimento

- Tamanhos: 1.024 e 16.384 elementos i64.
- Entradas aleatórias determinísticas, crescentes, decrescentes e repetidas.
- Posições: primeiro, mediana superior (`n/2`) e último.
- Três métodos, totalizando 72 casos.
- A mesma entrada e a mesma posição são utilizadas pelos três métodos.
- Semente hexadecimal `0x20261231`, sem depender do relógio ou de um PRNG externo.

Antes de medir, cada caso confere o valor contra uma ordenação de referência e
verifica a partição. Dentro da medição fica somente a seleção/ordenação e o
consumo do resultado por `black_box`. `iter_batched_ref` prepara as cópias fora
do cronômetro e mantém a destruição dessas cópias fora da rotina medida.

## Execução reproduzível

Na raiz do repositório:

```text
rustc -Vv
cargo -V
git rev-parse HEAD
cargo bench --locked --bench selection_benchmark -- --test
cargo bench --locked --bench selection_benchmark
```

O primeiro comando de benchmark é uma execução curta de validação dos 72 casos;
não produz uma série de medições. O segundo coleta amostras com 200 ms de
aquecimento, 500 ms de medição e 20 amostras por caso. O Criterion pode prolongar
a coleta se uma rotina exigir mais tempo. Para alterar esses parâmetros, use
as opções de linha de comando do Criterion e registre-as junto dos resultados.

As estimativas JSON ficam em `target/criterion/`, ou no diretório definido em
`CARGO_TARGET_DIR`. Registre sistema, CPU, toolchain, commit e parâmetros. Compare
os mesmos tamanhos, posições e formas de entrada. A geração dos dados e a cópia
fora do cronômetro fazem parte do custo de um programa real, mas foram excluídas
deliberadamente desta pergunta experimental: o custo da seleção sobre uma
entrada mutável já disponível.

Entradas crescentes podem favorecer otimizações adaptativas da biblioteca
padrão; repetição e posição de k também alteram as constantes. Execuções na
mesma máquina, sem compilação concorrente, são mais comparáveis. Os arquivos
gerados não precisam ser versionados com o benchmark.
