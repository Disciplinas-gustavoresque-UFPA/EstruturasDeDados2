//! O algoritmo de Floyd–Warshall.

use super::error::FloydWarshallError;
use super::shortest_paths::{Predecessor, ShortestPaths};
use crate::graph_core::{Graph, NodeId};

/// Maior soma permitida dos pesos em valor absoluto: `f64::MAX / 4`.
///
/// Sem ciclo negativo, cada número da tabela, em qualquer rodada, é o peso de
/// um caminho simples, que usa cada aresta no máximo uma vez. Então nenhum
/// deles passa, em valor absoluto, da soma S dos pesos em valor absoluto, e
/// cada conta do algoritmo (a soma de dois desses números) fica abaixo de
/// 2 × S, a metade do maior `f64`: não há estouro. Acima do limite,
/// [`floyd_warshall`] devolve [`FloydWarshallError::WeightsTooLarge`].
///
/// Com ciclo negativo, a conta também não estoura: o algoritmo para ao fim da
/// rodada em que o ciclo aparece. Até essa rodada, nenhum vértice volta a si
/// mesmo com custo negativo, e o raciocínio acima continua valendo.
pub const MAX_TOTAL_ABS_WEIGHT: f64 = f64::MAX / 4.0;

/// Calcula as menores distâncias entre todos os pares de vértices de `graph`
/// e guarda o necessário para montar cada caminho.
///
/// Vale para grafos direcionados e não direcionados (numa aresta sem direção,
/// o peso vale nos dois sentidos), inclusive com pesos negativos. O resultado
/// é uma fotografia: mudar o grafo depois não muda o [`ShortestPaths`] já
/// calculado.
///
/// # Erros
///
/// Estes casos viram erro, sem derrubar o programa:
///
/// | Situação | Erro |
/// |---|---|
/// | peso `NaN`, `+∞` ou `−∞` | [`FloydWarshallError::InvalidWeight`], com a primeira aresta inválida |
/// | soma dos pesos em valor absoluto acima de [`MAX_TOTAL_ABS_WEIGHT`] | [`FloydWarshallError::WeightsTooLarge`] |
/// | tabelas n × n que o sistema não consegue reservar | [`FloydWarshallError::TooManyNodes`] |
/// | ciclo de peso negativo | [`FloydWarshallError::NegativeCycle`], com um vértice do ciclo |
///
/// Os pesos são conferidos antes de reservar a memória das tabelas. Num grafo
/// não direcionado, uma aresta negativa já forma um ciclo negativo: ir e
/// voltar por ela custa duas vezes o peso.
///
/// Uma ressalva sobre a memória: num computador de 64 bits, o sistema pode
/// aceitar a reserva mesmo sem ter toda essa memória livre. Aí a falta só
/// aparece ao preencher as tabelas, e o programa pode ser encerrado pelo
/// próprio sistema. Em grafos grandes, vale estimar antes: 12 bytes por par
/// de vértices (cerca de 1,2 GB com 10.000 vértices).
///
/// # Complexidade
///
/// - Tempo: Θ(n³) no pior caso (por exemplo, um grafo completo) e Θ(n²) no
///   melhor (grafo sem arestas). Na rodada k, a linha de i é pulada quando i
///   ainda não chega a k, porque passar por k não ajuda ninguém. Ao fim de
///   cada rodada, conferir a diagonal custa Θ(n), Θ(n²) no total, e não muda
///   essas contas. Com ciclo negativo, o algoritmo para nessa rodada.
/// - Memória: Θ(n²): uma tabela n × n de distâncias e outra de predecessores
///   (12 bytes por par: 8 da distância e 4 do vértice anterior).
pub fn floyd_warshall<N>(graph: &Graph<N, f64>) -> Result<ShortestPaths, FloydWarshallError> {
    // 1. Pesos: todos finitos e com soma segura (antes de reservar memória).
    let mut total_abs_weight = 0.0;
    for edge in graph.edges() {
        let weight = *edge.weight();
        if !weight.is_finite() {
            return Err(FloydWarshallError::InvalidWeight {
                edge: edge.id(),
                weight,
            });
        }
        total_abs_weight += weight.abs();
    }
    if total_abs_weight > MAX_TOTAL_ABS_WEIGHT {
        return Err(FloydWarshallError::WeightsTooLarge);
    }

    // 2. Tabela inicial: diagonal 0, aresta = peso, resto ∞.
    let n = graph.node_count();
    let cells = table_len(n)?;
    let mut distances = filled_vec(cells, f64::INFINITY, n)?;
    let mut predecessors = filled_vec(cells, None, n)?;
    for v in 0..n {
        distances[v * n + v] = 0.0;
    }
    for edge in graph.edges() {
        let (u, v) = (edge.source().index(), edge.target().index());
        let weight = *edge.weight();
        distances[u * n + v] = weight;
        predecessors[u * n + v] = Some(Predecessor::new(edge.source()));
        if !graph.is_directed() {
            distances[v * n + u] = weight;
            predecessors[v * n + u] = Some(Predecessor::new(edge.target()));
        }
    }

    // 3. Rodada k: para cada par (i, j), vale a pena passar por k?
    for k in 0..n {
        for i in 0..n {
            let through_k = distances[i * n + k];
            if through_k == f64::INFINITY {
                continue; // i não chega a k: passar por k não ajuda ninguém
            }
            for j in 0..n {
                let candidate = through_k + distances[k * n + j];
                // `<` estrito: no empate fica o caminho já encontrado.
                if candidate < distances[i * n + j] {
                    distances[i * n + j] = candidate;
                    predecessors[i * n + j] = predecessors[k * n + j];
                }
            }
        }

        // 4. Ciclo negativo: ao fim da rodada, algum vértice chega a si mesmo
        // com custo negativo? Então para aqui, sem fazer as outras rodadas.
        if let Some(v) = (0..n).find(|&v| distances[v * n + v] < 0.0) {
            return Err(FloydWarshallError::NegativeCycle {
                node: NodeId::new(v),
            });
        }
    }

    Ok(ShortestPaths {
        node_count: n,
        distances,
        predecessors,
    })
}

/// Número de casas de uma tabela n × n, ou `TooManyNodes` se a conta não
/// cabe num `usize` (no WebAssembly, de 32 bits, a partir de 65.536 vértices).
pub(super) fn table_len(nodes: usize) -> Result<usize, FloydWarshallError> {
    nodes
        .checked_mul(nodes)
        .ok_or(FloydWarshallError::TooManyNodes { nodes })
}

/// Vetor com `len` cópias de `value`, ou `TooManyNodes` se o sistema recusar
/// a memória (em vez de encerrar o programa).
pub(super) fn filled_vec<T: Clone>(
    len: usize,
    value: T,
    nodes: usize,
) -> Result<Vec<T>, FloydWarshallError> {
    let mut cells = Vec::new();
    cells
        .try_reserve_exact(len)
        .map_err(|_| FloydWarshallError::TooManyNodes { nodes })?;
    cells.resize(len, value);
    Ok(cells)
}
