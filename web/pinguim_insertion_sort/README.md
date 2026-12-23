# O pinguim e os blocos de gelo (Insertion Sort)

Visualizador em 3D do `insertion_sort` do repositório (`src/sorting/insertion_sort.rs`).
Um pinguim feito de blocos arruma colunas de gelo da menor para a maior, um passo de cada vez.

## Como abrir

Abra o `index.html` no navegador. Não precisa instalar nada, mas precisa de internet,
porque o desenho 3D usa o [three.js](https://threejs.org/), baixado de um CDN.

- **Passo / Voltar:** anda um passo do algoritmo; a linha do código que está rodando fica destacada.
- **Tocar sozinho:** anda sozinho, na velocidade escolhida.
- **Embaralhar, Pior caso e Melhor caso:** trocam a fila.
- **Arrastar** gira a cena e **tocar no pinguim** faz ele grasnar. O botão **Som** desliga os sons.

No final, o pinguim comemora com confete. No pior caso (fila invertida), ele termina e deita de cansado.

## Quem ordena é o código em Rust

O algoritmo não foi reescrito em JavaScript. A pasta `ponte/` inclui o próprio
`insertion_sort.rs` com `#[path]`, compila para WebAssembly e ordena um tipo que anota
cada comparação (`<`) que o algoritmo faz. A página só transforma essas anotações em animação
e confere se a ordem final bate com a do Rust.

## Atualizar a página depois de mudar o algoritmo

```sh
rustup target add wasm32-unknown-unknown
python3 atualizar_pagina.py
```

O script troca só duas linhas do `index.html`: o WebAssembly e o código mostrado na tela.

## Testes

```sh
cd ponte && cargo test
```

Os testes conferem fila vazia, melhor caso, pior caso e empates (o algoritmo é estável).

## Complexidade

| Caso | Tempo | Comparações com n colunas |
|---|---|---|
| Melhor (já ordenada) | Ω(n) | n − 1 |
| Pior (invertida) | O(n²) | n(n − 1)/2 |

Espaço: O(1) no algoritmo. A ponte guarda o registro das comparações, O(n²).
Com 8 colunas: 7 comparações no melhor caso e 28 no pior.
