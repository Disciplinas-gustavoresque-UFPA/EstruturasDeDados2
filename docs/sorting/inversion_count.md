# Contagem de inversões por intercalação

Uma inversão de uma sequência de tamanho `n` é um par de **posições** `(i, j)` com `0 ≤ i < j < n` e `values[i] > values[j]`. Em `[2, 2, 1]`, as posições `(0, 2)` e `(1, 2)` formam as duas inversões. O empate em `(0, 1)` contribui zero. Uma sequência não decrescente tem zero inversões.

## Do exame de pares à intercalação

O método direto percorre cada posição e compara seu valor com cada sucessor. Faz exatamente `n(n−1)/2` comparações, leva Θ(n²) tempo com comparações de custo constante e usa Θ(1) espaço adicional. Os testes usam esse método como oráculo.

A função `count_inversions<T: Ord>(values: &[T]) -> u128` começa com os índices em ordem de posição. Divide esse vetor em duas metades contíguas, conta recursivamente as inversões internas e recebe cada metade ordenada pelo valor apontado. Se o último valor da esquerda for menor ou igual ao primeiro da direita, a concatenação já está ordenada. Caso contrário, intercala os índices em um vetor auxiliar e copia o resultado para o trecho de origem.

Os índices permitem mover uma palavra de máquina por posição, preservar a entrada e receber valores sem exigir `Copy` ou `Clone`. A contrapartida é o acesso indireto aos dados, que pode piorar a localidade. Os dois vetores de índices são alocados uma vez e suas fatias são reutilizadas durante a recursão.

## Exemplo de intercalação

Em `[3, 1, 2, 1]`, a esquerda `[3, 1]` e a direita `[2, 1]` contribuem uma inversão interna cada. A tabela mostra as metades já ordenadas por valor. Os subscritos indicam as **posições originais**.

| Esquerda restante | Direita restante | Próximo índice emitido | Novas inversões cruzadas |
|---|---|---|---|
| 1₁, 3₀ | 1₃, 2₂ | 1 (valor 1, empate) | 0 |
| 3₀ | 1₃, 2₂ | 3 (valor 1) | 1, par (0, 3) |
| 3₀ | 2₂ | 2 (valor 2) | 1, par (0, 2) |
| 3₀ | vazia | 0 (valor 3) | 0 |

O total é **4**. Uma única escolha também pode acrescentar vários pares. Ao intercalar `[3, 4]` com `[1, 2]`, tanto 1 quanto 2 precedem em valor os dois elementos da esquerda. Cada escolha soma 2.

## Por que a contagem é exata

**Caso base.** Um trecho com zero ou uma posição já está ordenado e contém zero pares.

**Hipótese de indução.** Cada chamada nas duas metades devolve o número exato de inversões internas e organiza os índices por valor. Todo par do trecho pertence a exatamente uma de três classes disjuntas. Suas duas posições estão na esquerda, ambas na direita ou uma em cada metade. No último caso, a posição original da esquerda sempre antecede a da direita.

**Invariante da intercalação.** Antes de preencher cada posição do auxiliar, o prefixo emitido é a intercalação ordenada dos prefixos consumidos. O acréscimo ao contador equivale a todos os pares cruzados cujo índice direito já foi emitido. Inicialmente os prefixos são vazios. Se o próximo valor da direita for estritamente menor que o corrente da esquerda, ele é menor que todos os valores restantes da esquerda. Os valores já consumidos da esquerda são menores ou iguais a ele. Emitir a direita acrescenta exatamente o tamanho do sufixo esquerdo. Se a esquerda estiver esgotada, esse tamanho é zero. Ao emitir a esquerda, inclusive no empate, nenhuma posição direita nova foi consumida.

Ao fim, cada posição direita foi processada uma vez e o prefixo ocupa todo o trecho. O atalho de fronteira tem a mesma pós-condição, pois o máximo esquerdo é menor ou igual ao mínimo direito. Somar os três subtotais prova o passo indutivo. A partição disjunta e a emissão única impedem contagem dupla.

## Custos e limites

| Situação | Tempo com comparações de custo constante |
|---|---|
| Vazia ou unitária | Θ(1), sem alocação |
| Melhor caso, entrada não decrescente | Θ(n). Há inicialização linear e uma comparação de fronteira em cada um dos n−1 nós internos |
| Pior caso, por exemplo, estritamente decrescente | Θ(n log n). Cada nível processa Θ(n) índices e há Θ(log n) níveis |

Para `n ≥ 2`, o espaço auxiliar em vetores é Θ(n), com `2n` posições de tipo `usize`. A pilha ocupa Θ(log n) quadros. Se uma comparação custa até `C`, os limites superiores de tempo são O(n(1+C)) no melhor cenário de ordem e O(n log n (1+C)) no pior. Isso importa, por exemplo, para strings com prefixos comuns longos.

Há no máximo um par para cada escolha de duas posições. Logo, `I ≤ n(n−1)/2`, com igualdade para uma sequência estritamente decrescente. Nos alvos Rust com `usize` de até 64 bits, `n ≤ 2⁶⁴−1` e o limite é menor que `2¹²⁷`. Cada soma parcial conta pares disjuntos do trecho, portanto cabe em `u128`. O algoritmo não calcula o produto. Converte a diferença `left.len() - i` após garantir `i ≤ left.len()`. Os cursores só avançam ao consumir posições existentes e podem atingir, no máximo, o comprimento de sua metade. O corte por divisão evita somar extremos de índices.

A contagem mede desordem relativa e dá o número mínimo de trocas adjacentes para ordenar. Para dois rankings sem empates dos mesmos itens, contar as inversões das posições de um ranking na ordem do outro dá a distância de Kendall. Empates em rankings exigem convenção própria. A API requer ordem total consistente, memória para os vetores e acesso a toda a fatia. Ela devolve o total agregado. Listar os pares pode exigir uma saída quadrática.

## Exemplo executável

No projeto, o reexport é `sorting::count_inversions` no alvo binário. Para experimentar o módulo isoladamente, salve o bloco como `exemplo.rs` na raiz do checkout e execute `rustc --edition=2024 exemplo.rs -o /tmp/exemplo_c04 && /tmp/exemplo_c04`.

```rust
#[path = "src/sorting/inversion_count.rs"]
mod inversion_count;

use inversion_count::count_inversions;

fn main() {
    let notas = [3, 1, 2, 1];
    let total = count_inversions(&notas);
    assert_eq!(total, 4);
    assert_eq!(notas, [3, 1, 2, 1]);
    println!("{total} inversões");
}
```

## Referências

- Robert Sedgewick e Kevin Wayne. *Algorithms, 4th Edition*, material de apoio à seção 2.2. Definição de inversão e contagem por intercalação. [Inversions.java](https://github.com/kevin-wayne/algs4/blob/master/src/main/java/edu/princeton/cs/algs4/Inversions.java)
- The Rust Project. *The Rust Reference*, tipos inteiros. Intervalo de `u128` e relação entre `usize` e largura de ponteiro. [Numeric types](https://github.com/rust-lang/reference/blob/master/src/types/numeric.md)
