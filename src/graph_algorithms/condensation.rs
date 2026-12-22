use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CondensationDag {
    pub components: Vec<Vec<usize>>,
    pub node_to_component: Vec<usize>,
    pub dag_adj: Vec<Vec<usize>>,
    pub in_degree: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CondensationError {
    CycleInTopologicalSort,
}

#[must_use]
pub fn tarjan_scc_adj(adj: &[Vec<usize>]) -> (Vec<Vec<usize>>, Vec<usize>) {
    let n = adj.len();
    let mut index_counter: usize = 0;
    let mut indices: Vec<Option<usize>> = vec![None; n];
    let mut lowlink: Vec<usize> = vec![0; n];
    let mut on_stack: Vec<bool> = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut components: Vec<Vec<usize>> = Vec::new();
    let mut node_to_component: Vec<usize> = vec![0; n];

    // (vértice, próximo_índice_vizinho, pai_opcional)
    let mut call_stack: Vec<(usize, usize, Option<usize>)> = Vec::new();

    for start in 0..n {
        if indices[start].is_some() {
            continue;
        }

        indices[start] = Some(index_counter);
        lowlink[start] = index_counter;
        index_counter += 1;
        stack.push(start);
        on_stack[start] = true;
        call_stack.push((start, 0, None));

        while let Some((v, edge_idx, parent)) = call_stack.last_mut() {
            let v = *v;
            let parent = *parent;

            if *edge_idx < adj[v].len() {
                let w = adj[v][*edge_idx];
                *edge_idx += 1;

                if indices[w].is_none() {
                    indices[w] = Some(index_counter);
                    lowlink[w] = index_counter;
                    index_counter += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    call_stack.push((w, 0, Some(v)));
                } else if on_stack[w] {
                    let w_idx = indices[w].unwrap_or(0);
                    if w_idx < lowlink[v] {
                        lowlink[v] = w_idx;
                    }
                }
            } else {
                if let Some(p) = parent
                    && lowlink[v] < lowlink[p]
                {
                    lowlink[p] = lowlink[v];
                }

                if lowlink[v] == indices[v].unwrap_or(0) {
                    let comp_id = components.len();
                    let mut comp = Vec::new();
                    while let Some(node) = stack.pop() {
                        on_stack[node] = false;
                        node_to_component[node] = comp_id;
                        comp.push(node);
                        if node == v {
                            break;
                        }
                    }
                    components.push(comp);
                }

                call_stack.pop();
            }
        }
    }

    (components, node_to_component)
}

#[must_use]
pub fn condense_scc(adj: &[Vec<usize>]) -> CondensationDag {
    let (components, node_to_component) = tarjan_scc_adj(adj);
    let k = components.len();
    let mut dag_adj: Vec<Vec<usize>> = vec![Vec::new(); k];
    let mut in_degree: Vec<usize> = vec![0; k];
    let mut seen_edges: HashSet<(usize, usize)> = HashSet::new();

    for (u, neighbors) in adj.iter().enumerate() {
        let cu = node_to_component[u];
        for &v in neighbors {
            let cv = node_to_component[v];
            if cu != cv && seen_edges.insert((cu, cv)) {
                dag_adj[cu].push(cv);
                in_degree[cv] += 1;
            }
        }
    }

    CondensationDag {
        components,
        node_to_component,
        dag_adj,
        in_degree,
    }
}

pub fn topological_order(dag: &CondensationDag) -> Result<Vec<usize>, CondensationError> {
    let k = dag.components.len();
    let mut deg = dag.in_degree.clone();
    let mut queue: VecDeque<usize> = VecDeque::new();

    for (comp_id, &d) in deg.iter().enumerate() {
        if d == 0 {
            queue.push_back(comp_id);
        }
    }

    let mut order = Vec::with_capacity(k);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &dag.dag_adj[u] {
            deg[v] -= 1;
            if deg[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    if order.len() != k {
        return Err(CondensationError::CycleInTopologicalSort);
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn condensacao_dois_ciclos_e_topo() {
        let adj = vec![vec![1], vec![0, 2], vec![3], vec![2, 4], vec![]];
        let dag = condense_scc(&adj);
        assert_eq!(dag.components.len(), 3);
        let order = topological_order(&dag).expect("condensação deve ser um DAG");
        assert_eq!(order.len(), 3);
    }

    #[test]
    fn stress_cadeia_profunda_sem_stack_overflow() {
        let n = 100_000;
        let mut adj = vec![Vec::new(); n];
        for (i, neighbors) in adj.iter_mut().enumerate().take(n - 1) {
            neighbors.push(i + 1);
        }
        let dag = condense_scc(&adj);
        assert_eq!(dag.components.len(), n);
        let order = topological_order(&dag).unwrap();
        assert_eq!(order.len(), n);
    }

    #[test]
    #[ignore = "teste de stress pesado; executar com -- --ignored"]
    fn stress_multiplos_ciclos_acoplados() {
        let blocks = 2_000;
        let block_size = 20;
        let n = blocks * block_size;
        let mut adj = vec![Vec::new(); n];

        for b in 0..blocks {
            let base = b * block_size;
            for i in 0..block_size {
                let u = base + i;
                let v = base + ((i + 1) % block_size);
                adj[u].push(v);
            }
            if b + 1 < blocks {
                adj[base].push((b + 1) * block_size);
            }
        }

        let dag = condense_scc(&adj);
        assert_eq!(dag.components.len(), blocks);
        let order = topological_order(&dag).unwrap();
        assert_eq!(order.len(), blocks);
    }
}
