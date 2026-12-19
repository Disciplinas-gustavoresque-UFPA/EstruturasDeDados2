Segment Trees

1. Para que serve
Implementa uma SegmentTree<T, F> genérica parametrizada por um tipo T, um elemento neutro (identity) e uma operação associativa (op). Permite responder a consultas de agregação em intervalos arbitrários $[l, r]$ e atualizar elementos individuais em tempo logarítmico $O(\log n)$. Na função main, está instanciada para soma de intervalos sobre 15 posições

2. como usar

rustc segment-tree.rs -o segtree
./segtree

Comandos disponíveis no terminal interativo (índices de 0 a 14):

    set <idx> <val>: define o valor val na posição idx
    add <idx> <delta>: soma delta ao valor atual na posição idx
    query <l> <r>: calcula a soma no intervalo inclusivo [l, r]
    show: imprime o estado atual do vetor subjacente
    sair: encerra o programa

3. Aplicação prática

    Bancos de dados e sistemas de telemetria: consultas rápidas de soma, mínimo, máximo ou MDC sobre fatias de logs, métricas de servidores ou faturamento diário com atualizações frequentes.

    Geometria computacional e jogos: detecção de colisões em intervalos unidimensionais e cálculo dinâmico de placares acumulados por faixa de jogadores.