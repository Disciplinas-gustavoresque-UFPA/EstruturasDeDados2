# Sparse Set para um universo fixo

Um Sparse Set representa um subconjunto de inteiros do intervalo `0..U`. Ele é útil quando uma aplicação conhece o limite dos identificadores, precisa responder rapidamente se um deles está ativo e percorre os ativos com frequência. Em uma análise de fluxo de dados de um compilador, por exemplo, variáveis numeradas podem compor conjuntos temporários que são enumerados e esvaziados a cada etapa.

## Dois vetores e uma condição de pertencimento

O vetor `dense` armazena os `n` valores presentes, um por posição. O vetor `sparse` tem comprimento `U`. Sua entrada para cada valor é um índice candidato em `dense`. A construção inicializa essas entradas com zero. Zero também é um índice legítimo; a verificação cruzada dispensa uma sentinela.

As invariantes são:

1. O comprimento de `dense` está entre zero e `U`, e sua capacidade é pelo menos `U`.
2. Para cada posição ativa `i`, o valor `v = dense[i]` pertence ao universo e satisfaz `sparse[v] == i`. Isso impede repetição: um mesmo `v` só pode apontar de volta a uma posição.
3. Um valor `v` pertence ao conjunto se, e somente se, `v < U`, `sparse[v] < n` e `dense[sparse[v]] == v`. Entradas esparsas de valores ausentes podem conservar índices antigos. A consulta usa acessos verificados antes de aceitar a igualdade.

## Operações e preservação das invariantes

A construção começa com o vetor denso vazio. `new(U)` reserva os dois vetores; `try_new(U)` permite tratar erros de capacidade ou reserva. O universo zero produz um conjunto vazio válido. `universe_size()` consulta o limite fixo; `len()` e `is_empty()` consultam o comprimento do denso.

A inserção de um valor válido e ausente registra o próximo índice e anexa o valor ao denso. O novo par satisfaz a relação inversa, e os pares anteriores conservam seus índices. Por exemplo, para `U = 8`, inserir 6, 2 e 4 produz `dense = [6, 2, 4]`. Os índices correspondentes são `sparse[6] = 0`, `sparse[2] = 1` e `sparse[4] = 2`. Inserir 2 novamente retorna `false`. Quando o conjunto está cheio, todo valor válido já está presente.

Remover 2 troca a posição 1 pelo último valor e encurta o denso para `[6, 4]`. Uma única escrita, `sparse[4] = 1`, corrige o índice do valor movido. O candidato antigo de 2 ainda é 1, mas `dense[1] == 4`: a consulta rejeita 2. Ao remover a última posição, o novo comprimento já a exclui. As demais posições conservam seus pares. A remoção permite reinserção e pode alterar a ordem da iteração.

`contains`, `insert` e `remove` retornam `false` para valores fora do universo, inclusive `usize::MAX`. Remover um ausente também retorna `false`. As mutações retornam `true` quando alteram o conjunto.

A limpeza zera o comprimento do denso. Nenhum índice candidato passa na checagem de limites até a próxima inserção. Quando uma posição volta a ser usada, a comparação de valores continua protegendo a consulta. Como os elementos são `usize`, não há destrutores individuais a executar.

## Uso no projeto

O módulo é declarado em `src/main.rs`. O trecho abaixo pode ser usado no corpo de uma função do binário.

```rust
use crate::data_structures::sparse_set::SparseSet;

let mut ativos = SparseSet::new(8);
for id in [6, 2, 4] {
    assert!(ativos.insert(id));
}
assert!(!ativos.insert(2));
assert!(ativos.remove(2));
assert!(ativos.contains(4));
assert!(!ativos.contains(2));
let mut presentes: Vec<_> = ativos.iter().collect();
presentes.sort_unstable();
assert_eq!(presentes, [4, 6]);
ativos.clear();
assert!(ativos.is_empty());
assert!(ativos.insert(2));
```

## Complexidade e escolha da representação

| Operação | Tempo | Justificativa |
| --- | --- | --- |
| Construir | O(U) | Inicializa U candidatos e reserva espaço denso suficiente para U valores. |
| Consultar universo, tamanho ou vazio | O(1) | Lê comprimentos dos vetores. |
| Testar pertencimento | O(1) | Faz até dois acessos por índice. |
| Inserir | O(1) no pior caso | Um novo valor implica n < U, logo o denso já tem capacidade para o próximo elemento. |
| Remover | O(1) no pior caso | Move no máximo um valor e atualiza no máximo um índice. |
| Limpar | O(1) | Mantém as alocações e descarta o comprimento ativo de um vetor de inteiros. |
| Criar iterador / percorrer todos | O(1) / O(n) | Cada posição ativa é visitada uma vez, com O(1) de espaço auxiliar. |

O armazenamento é O(U), inclusive com o conjunto vazio. O custo de construção e o de percorrer todos os elementos crescem com U e n, respectivamente; as operações pontuais têm tempo constante no melhor e no pior caso no modelo de acesso direto à memória.

Um vetor de bits convencional economiza espaço por identificador, mas enumerar membros pode exigir examinar todo o mapa de bits. Uma tabela hash aceita chaves sem um limite pequeno conhecido e costuma oferecer acesso constante em média. Uma árvore de busca balanceada mantém as chaves ordenadas e tem custo logarítmico para consulta e alteração. O Sparse Set favorece iteração pelos ativos e limpeza frequente quando há memória para o universo. Um universo muito grande e pouco ocupado torna a reserva integral cara. A ordem de iteração é a ordem física do vetor denso.

## Referências

- Preston Briggs e Linda Torczon. *An Efficient Representation for Sparse Sets*. ACM Letters on Programming Languages and Systems, 1993. <https://doi.org/10.1145/176454.176484>
- Russ Cox. *Using Uninitialized Memory for Fun and Profit*, 2008. Apresentação da verificação cruzada e da limpeza lógica. <https://research.swtch.com/sparse>
- Rust, biblioteca padrão. *Vec*, garantias de capacidade e operações `try_reserve_exact`, `swap_remove` e `clear`. <https://doc.rust-lang.org/std/vec/struct.Vec.html>
