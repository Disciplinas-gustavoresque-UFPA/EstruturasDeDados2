# Árvore AVL

## O que faz e como funciona

É uma árvore binária de busca em que, em cada nó, as alturas das duas subárvores diferem em no máximo 1. Depois de inserir ou remover, os nós do caminho são rebalanceados com rotações (casos LL, RR, LR e RL). Ao remover um nó que tem subárvore direita, o menor valor dela ocupa o lugar. Valores repetidos são ignorados.

## Interface e exemplo

- `AvlTree::new()` cria uma árvore vazia.
- `insert(valor)` e `remove(&valor)` retornam `false` se nada mudou.
- `contains(&valor)`, `height()`, `len()` e `is_empty()` consultam a árvore.
- `print!("{tree}")` desenha a árvore deitada, com a raiz à esquerda.

```rust
use estruturas_de_dados::trees::AvlTree;

let mut tree = AvlTree::new();
for value in [10, 20, 30] {
    assert!(tree.insert(value));
}
assert_eq!(tree.height(), 2);
assert!(tree.remove(&20));
assert!(!tree.contains(&20));
```

## Arquivos

| Arquivo | Utilidade |
| --- | --- |
| `src/trees/avl.rs` | Implementação e testes. |
| `src/trees/mod.rs` | Exporta `AvlTree`. |
| `src/menu/avl.rs` | Uso interativo no terminal. |

## Análise de complexidade

A altura é **O(log n)**, então `insert`, `remove` e `contains` são **O(log n)**. `height`, `len` e `is_empty` são **O(1)**. O desenho visita os n nós e escreve o recuo de cada um: **O(n log n)**. A árvore ocupa **O(n)**, e a recursão, **O(log n)**.

## Testes e validação

Os 7 testes cobrem árvore vazia, repetidos, as quatro rotações, os casos de remoção, o desenho, a inserção de 1 a 1000 (altura 10) e 5.000 operações aleatórias comparadas com `BTreeSet`.

```text
cargo test trees::avl
```

## Limitações

Implementação didática: não tem iterador, consulta por intervalo nem pares chave-valor. O desenho fica longo em árvores grandes.

## Referências

- G. M. Adelson-Velsky e E. M. Landis, "An algorithm for the organization of information", 1962.
- https://doc.rust-lang.org/std/collections/struct.BTreeSet.html
