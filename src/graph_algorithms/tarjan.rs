//! Algoritmo de Tarjan para componentes fortemente conexos (SCC).
//!
//! Tempo: O(V + E). Espaco auxiliar: O(V).
//! A versao e iterativa para nao estourar a pilha em grafos muito profundos.

use crate::graph_core::{Graph, NodeId};

/// Retorna os componentes fortemente conexos de `graph`.
///
/// Os componentes saem em ordem topologica reversa: um componente aparece
/// antes dos componentes que possuem arestas apontando para ele.
/// Os vertices de cada componente sao ordenados por `NodeId`.
/// Em grafos nao direcionados, o resultado sao os componentes conexos.
#[must_use]
pub fn tarjan_scc<N, E>(graph: &Graph<N, E>) -> Vec<Vec<NodeId>> {
    let n = graph.node_count();
    // Ordem de descoberta de cada vertice.
    let mut index: Vec<Option<usize>> = vec![None; n];
    // Menor ordem de descoberta alcancavel a partir do vertice.
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut components = Vec::new();
    let mut counter = 0;

    for root in graph.nodes() {
        if index[root.index()].is_some() {
            continue;
        }

        // Substitui a recursao: (vertice, vizinhos que faltam visitar).
        let mut calls = vec![(root, graph.neighbors(root))];
        index[root.index()] = Some(counter);
        low[root.index()] = counter;
        counter += 1;
        stack.push(root);
        on_stack[root.index()] = true;

        while let Some((node, neighbors)) = calls.last_mut() {
            let v = *node;

            if let Some(next) = neighbors.next() {
                let w = next.index();
                match index[w] {
                    None => {
                        index[w] = Some(counter);
                        low[w] = counter;
                        counter += 1;
                        stack.push(next);
                        on_stack[w] = true;
                        calls.push((next, graph.neighbors(next)));
                    }
                    Some(found) if on_stack[w] => {
                        low[v.index()] = low[v.index()].min(found);
                    }
                    Some(_) => {}
                }
                continue;
            }

            // Todos os vizinhos de `v` foram visitados.
            calls.pop();
            if let Some((parent, _)) = calls.last() {
                let p = parent.index();
                low[p] = low[p].min(low[v.index()]);
            }

            // `v` e a raiz de um componente: desempilha todos os membros.
            if index[v.index()] == Some(low[v.index()]) {
                let mut component = Vec::new();
                while let Some(member) = stack.pop() {
                    on_stack[member.index()] = false;
                    component.push(member);
                    if member == v {
                        break;
                    }
                }
                component.sort_unstable();
                components.push(component);
            }
        }
    }

    components
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(n: usize, edges: &[(usize, usize)]) -> (Graph<(), ()>, Vec<NodeId>) {
        let mut graph = Graph::new_directed();
        let ids: Vec<NodeId> = (0..n).map(|_| graph.add_node(())).collect();
        for &(a, b) in edges {
            graph.add_edge(ids[a], ids[b], ()).expect("aresta valida");
        }
        (graph, ids)
    }

    #[test]
    fn grafo_vazio() {
        let (graph, _) = build(0, &[]);
        assert!(tarjan_scc(&graph).is_empty());
    }

    #[test]
    fn melhor_caso_sem_arestas() {
        let (graph, ids) = build(3, &[]);
        assert_eq!(
            tarjan_scc(&graph),
            vec![vec![ids[0]], vec![ids[1]], vec![ids[2]]]
        );
    }

    #[test]
    fn dois_ciclos_ligados() {
        let (graph, v) = build(5, &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 3)]);
        assert_eq!(
            tarjan_scc(&graph),
            vec![vec![v[3], v[4]], vec![v[0], v[1], v[2]]]
        );
    }

    #[test]
    fn pior_caso_grafo_completo() {
        let n = 50;
        let edges: Vec<(usize, usize)> = (0..n)
            .flat_map(|a| (0..n).filter(move |&b| a != b).map(move |b| (a, b)))
            .collect();
        let (graph, ids) = build(n, &edges);
        assert_eq!(tarjan_scc(&graph), vec![ids]);
    }

    #[test]
    fn cadeia_longa_nao_estoura_a_pilha() {
        let n = 100_000;
        let edges: Vec<(usize, usize)> = (1..n).map(|i| (i - 1, i)).collect();
        let (graph, _) = build(n, &edges);
        assert_eq!(tarjan_scc(&graph).len(), n);
    }
}
