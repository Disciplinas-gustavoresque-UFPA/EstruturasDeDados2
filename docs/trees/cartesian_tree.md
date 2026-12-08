# Árvore cartesiana mínima

Dada uma sequência, sua árvore cartesiana tem um nó por posição. O percurso em ordem visita os índices originais da esquerda para a direita. Ao longo de cada aresta, o pai tem prioridade menor que o filho. Aqui a prioridade é o par **(valor, índice original)** em ordem lexicográfica. Assim, a raiz é a primeira ocorrência do mínimo global.

Essas condições determinam uma única árvore. A raiz de cada subárvore só pode ser o primeiro mínimo de seu intervalo. O percurso em ordem obriga todos os índices anteriores a ficarem à esquerda dessa raiz e todos os posteriores, à direita. Aplicar o mesmo argumento aos dois intervalos menores determina cada vínculo, inclusive para uma sequência de valores iguais.

## Exemplo executável

```rust
use estruturas_de_dados_2::cartesian_tree::CartesianTree;

let tree = CartesianTree::new(vec![3, 5, 4, 1, 1, 2]);
assert_eq!(tree.root(), Some(3)); // primeiro dos dois mínimos
assert_eq!((tree.left_child(3), tree.right_child(3)), (Some(0), Some(4)));
assert_eq!(tree.parent(1), Some(2));
assert_eq!(tree.value(4), Some(&1));
let indices: Vec<_> = tree.inorder_indices().collect();
assert_eq!(indices, [0, 1, 2, 3, 4, 5]);
println!("{indices:?}");
```

## Construção em uma passagem

Após cada prefixo, a pilha contém o caminho da raiz até o último índice, seguindo filhos direitos. As prioridades crescem da base para o topo. Para inserir o próximo índice, retiramos do topo apenas valores **estritamente maiores**. Um valor igual já presente tem índice menor e permanece no caminho.

| Índice | Valor | Índices removidos, na ordem | Vínculo estabelecido | Pilha após inserir |
|---:|---:|---|---|---|
| 0 | 3 | nenhum | 0 é a raiz | 0 |
| 1 | 5 | nenhum | 1 à direita de 0 | 0, 1 |
| 2 | 4 | 1 | 2 à direita de 0, com 1 à esquerda de 2 | 0, 2 |
| 3 | 1 | 2, 0 | 3 torna-se raiz, com a antiga raiz 0 à esquerda | 3 |
| 4 | 1 | nenhum | 4 à direita de 3, por desempate | 3, 4 |
| 5 | 2 | nenhum | 5 à direita de 4 | 3, 4, 5 |

Na quarta linha, o último índice removido é 0. Sua subárvore inteira passa para a esquerda de 3, preservando inclusive o filho 1 de 2. Quando um vínculo muda, a construção registra também o novo pai.

### Correção por indução

O prefixo vazio tem raiz ausente e caminho direito vazio. Suponha que a árvore do prefixo seja válida e que a pilha descreva exatamente o caminho direito. Ao retirar o sufixo de prioridades maiores, o último nó retirado é o mais próximo da raiz entre os retirados. Ele encabeça toda a parte deslocada, que ocupava a posição de filho direito do topo sobrevivente ou era a árvore inteira. Se ninguém saiu, essa parte é vazia.

O novo índice ocupa a antiga posição dessa parte e a recebe como filho esquerdo. Assim, a sequência em ordem conserva todos os índices anteriores e termina no novo. O topo sobrevivente, se houver, tem prioridade menor que a nova. A raiz deslocada, se houver, tem prioridade maior. As demais arestas conservam suas prioridades. Reconectar a subárvore por sua raiz mantém um único pai por nó não raiz e preserva alcance e ausência de ciclos. O novo nó termina o caminho direito, exatamente a pilha após a inserção. Isso estabelece a hipótese para o próximo prefixo.

## Representação e consultas

`CartesianTree::new(Vec<T>)` consome a sequência e requer apenas `T: Ord`. Os valores ocupam uma fatia própria contígua e cada posição tem um registro com três índices opcionais (esquerda, direita e pai). Os campos são privados. A árvore vazia tem comprimento zero e percurso vazio.

| Consulta | Resultado |
|---|---|
| `len()`, `is_empty()` | Quantidade de nós e indicação de sequência vazia |
| `root()` | Índice do primeiro mínimo global ou `None` na árvore vazia |
| `value(i)` | Referência compartilhada ao valor original ou `None` fora dos limites |
| `left_child(i)`, `right_child(i)`, `parent(i)` | Índice do vínculo ou `None` quando o índice é inválido ou o vínculo está ausente |
| `inorder_indices()` | Iterador que segue os vínculos em ordem esquerda–nó–direita |

A raiz tem pai ausente. A topologia é estática. Valores com mutabilidade interior devem conservar sua ordenação relativa enquanto a árvore estiver em uso. Alterá-la pode invalidar a propriedade de heap.

## Custos

Para n positivo e comparações de custo constante, a construção custa **Θ(n)** em qualquer ordem de entrada. Cada índice entra na pilha uma vez e sai no máximo uma vez. Cada comparação bem-sucedida que remove um topo é cobrada a essa saída, e cada inserção encerra no máximo uma comparação adicional. A pilha temporária ocupa O(n) no pior caso. A árvore retém Θ(n) posições de valor e de vínculos, desconsiderando alocações internas do próprio tipo T. Comparações de chaves como strings podem depender do tamanho delas.

As consultas individuais de tamanho, vazio, raiz, valor, pai e filhos custam O(1). O iterador começa em O(1). Durante o percurso completo cada nó entra e sai da pilha de visita uma vez, para um total Θ(n), com O(h) índices auxiliares se a altura em nós é h. Uma chamada individual a `next` pode descer h níveis. Coletar os resultados em um vetor acrescenta Θ(n) posições do consumidor. Com n = 0, construção, armazenamento da estrutura vazia e verificação de fim do iterador custam O(1).

Entradas crescentes e iguais formam cadeias direitas, e entradas estritamente decrescentes formam cadeias esquerdas. Em ambos os sentidos a altura chega a n. A construção continua linear. Construção, percurso e descarte dos vínculos usam armazenamento plano e dispensam chamadas recursivas por nível.

## Relação com outras estruturas

- **BST, AVL e rubro-negra.** Uma árvore de busca organiza as chaves para pesquisa por valor. AVL e rubro-negra também restringem a altura. Na cartesiana, a chave de ordem em percurso é a posição, e os valores determinam as prioridades.
- **Treap.** Também combina ordem por chave e ordem por prioridade. A versão aleatorizada de dicionário atribui prioridades aleatórias para obter balanceamento esperado. Aqui a posição já fixa a chave e a entrada fixa toda a topologia.
- **Heap binário convencional.** Organiza prioridades em uma árvore completa e pode rearranjar os elementos. Preservar sua ordem original em percurso é uma exigência adicional da cartesiana.
- **Árvore de segmentos.** Divide intervalos em partes predeterminadas e armazena agregados. A divisão cartesiana depende da posição do primeiro mínimo em cada intervalo.

## Mínimos de intervalo e ancestral comum

Para índices válidos i ≤ j, o ancestral comum mais baixo (LCA) dos nós i e j é o índice do primeiro mínimo de [i, j]. De fato, o índice do LCA está no intervalo: ele coincide com uma extremidade ou separa as extremidades entre suas duas subárvores. Sua subárvore ocupa um intervalo contíguo que contém ambas as extremidades e, portanto, todo o trecho. Pela propriedade de heap, sua prioridade é a menor nesse trecho. No exemplo, LCA(1, 4) é 3, o primeiro índice de valor 1 no intervalo.

Isso permite usar a árvore como etapa de uma solução de *range minimum query* (RMQ) estática. A Sparse Table da C03 pré-calcula mínimos para blocos de potências de dois em O(n log n) e oferece consultas em O(1). A API desta árvore expõe a topologia. Uma solução de LCA com consulta constante exigiria pré-processamento adicional. Outra aplicação direta da topologia é decompor uma sequência por mínimos sucessivos sem procurar repetidamente o mínimo de cada subintervalo.

## Referências

- CP-Algorithms, *Solve RMQ (Range Minimum Query) by finding LCA (Lowest Common Ancestor)*. Fundamenta a redução e a construção pelo caminho direito. O pseudocódigo dessa fonte remove empates; a política desta implementação preserva o primeiro mínimo. [Texto consultado](https://github.com/cp-algorithms/cp-algorithms/blob/57b96955b0d5f55c882592a168ee2a15d6f44e74/src/graph/rmq_linear.md)
- OI Wiki, *笛卡尔树* (árvore cartesiana). Descreve a relação entre chaves e prioridades, o caminho direito e a análise amortizada da pilha. [Texto consultado](https://github.com/OI-wiki/OI-wiki/blob/39223a9ddf72e61a6d34659031278a4eb96881f9/docs/ds/cartesian-tree.md)
