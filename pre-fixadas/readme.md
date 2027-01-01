Avaliador de expressões Prefixadas
1. para que serve

Implementa um analisador léxico (Lexer), um conversor de expressões matemáticas da notação infixa (padrão humano, ex.: (3 + 4) * 2) para a notação prefixa (notação polonesa, ex.: * + 3 4 2) e um avaliador baseado em pilha que calcula o resultado inteiro da expressão, respeitando precedência de operadores e parênteses.   

como usar 

rustc pre-fixadas.rs -o pre-fixadas
./pre-fixadas

No prompt interativo, digite expressões matemáticas contendo números inteiros, +, -, *, / e parênteses, o progama não aceita [] ou {}

3. Aplicação prática

    Compiladores e interpretadores: construção de Árvores Sintáticas Abstratas (AST) e geração de código intermediário sem necessidade de parênteses para desambiguação.

    Calculadoras científicas e motores de fórmulas: avaliação determinística de expressões algébricas em planilhas, sistemas financeiros ou motores de regras de negócio.