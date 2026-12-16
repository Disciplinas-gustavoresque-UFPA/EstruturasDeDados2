Pilha com Mínimo e Máximo em $O(1)$
1. Para que serve
Implementa uma pilha (SpecialStack) que, além das operações tradicionais de inserção (push), remoção (pop) e consulta ao topo (peek), mantém o rastreamento instantâneo em tempo constante $O(1)$ do menor e do maior valor armazenados na estrutura a qualquer momento, armazenando tuplas (valor, min_atual, max_atual) em cada nível.   

2. como usar

rustc stack-min-max.rs -o stack_minmax
./stack_minmax

Comandos disponíveis no terminal interativo:

    add <numero>: empilha um inteiro i32 e atualiza os limites mínimo e máximo
    pop: remove o elemento do topo da pilha
    topo: exibe o valor no topo (ou -1 se vazia)
    min: exibe o menor valor presente na pilha
    max: exibe o maior valor presente na pilha
    status: exibe simultaneamente topo, mínimo e máximo
    sair: encerra o programa

3. Aplicação prática

    Análise de séries temporais e mercado financeiro: monitoramento de cotações de ações ou sensores em janelas deslizantes onde é preciso saber o pico e o vale atuais sem reescanear o histórico.

    Sistemas de desfazer/refazer (Undo/Redo): rastreamento de estados extremos (como nível máximo de memória ou zoom) conforme ações são empilhadas e revertidas.