//! Implementação de uma Árvore de Segmentos Persistente em Rust.

#[derive(Debug, Clone)]
struct Node {
    sum: i64,
    left: Option<usize>,
    right: Option<usize>,
}

/// Árvore de Segmentos Persistente para consultas de soma em `[l, r)`.
#[derive(Debug, Clone)]
pub struct PersistentSegmentTree {
    len: usize,
    nodes: Vec<Node>,
    roots: Vec<usize>,
}

impl PersistentSegmentTree {
    /// Constrói a versão `0` a partir de uma fatia de valores.
    pub fn from_slice(values: &[i64]) -> Self {
        let len = values.len();
        let mut nodes = Vec::new();
        let root = if len == 0 {
            nodes.push(Node {
                sum: 0,
                left: None,
                right: None,
            });
            0
        } else {
            Self::build(values, 0, len, &mut nodes)
        };

        Self {
            len,
            nodes,
            roots: vec![root],
        }
    }

    fn build(values: &[i64], l: usize, r: usize, nodes: &mut Vec<Node>) -> usize {
        let idx = nodes.len();
        nodes.push(Node {
            sum: 0,
            left: None,
            right: None,
        });

        if r - l == 1 {
            nodes[idx].sum = values[l];
            return idx;
        }

        let mid = l + (r - l) / 2;
        let left = Self::build(values, l, mid, nodes);
        let right = Self::build(values, mid, r, nodes);
        let sum = nodes[left].sum + nodes[right].sum;

        nodes[idx] = Node {
            sum,
            left: Some(left),
            right: Some(right),
        };
        idx
    }

    /// Quantidade de elementos lógicos em cada versão.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Retorna `true` se o vetor base estiver vazio.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Quantidade de versões disponíveis (`0..versions()`).
    pub fn versions(&self) -> usize {
        self.roots.len()
    }

    /// Cria uma nova versão definindo `values[pos] = value` a partir de `version`.
    ///
    /// # Panics
    /// Entra em pânico se `version >= self.versions()` ou `pos >= self.len`.
    pub fn update(&mut self, version: usize, pos: usize, value: i64) -> usize {
        assert!(version < self.roots.len(), "versão inválida: {version}");
        assert!(pos < self.len, "índice fora do intervalo: {pos}");

        let base_root = self.roots[version];
        let new_root = Self::update_node(Some(base_root), 0, self.len, pos, value, &mut self.nodes);
        let new_version = self.roots.len();
        self.roots.push(new_root);
        new_version
    }

    fn update_node(
        current: Option<usize>,
        l: usize,
        r: usize,
        pos: usize,
        value: i64,
        nodes: &mut Vec<Node>,
    ) -> usize {
        let idx = nodes.len();
        nodes.push(Node {
            sum: 0,
            left: None,
            right: None,
        });

        if r - l == 1 {
            nodes[idx].sum = value;
            return idx;
        }

        let mid = l + (r - l) / 2;
        let prev_left = current.and_then(|c| nodes[c].left);
        let prev_right = current.and_then(|c| nodes[c].right);

        let (left, right) = if pos < mid {
            (
                Some(Self::update_node(prev_left, l, mid, pos, value, nodes)),
                prev_right,
            )
        } else {
            (
                prev_left,
                Some(Self::update_node(prev_right, mid, r, pos, value, nodes)),
            )
        };

        let left_sum = left.map_or(0, |n| nodes[n].sum);
        let right_sum = right.map_or(0, |n| nodes[n].sum);

        nodes[idx] = Node {
            sum: left_sum + right_sum,
            left,
            right,
        };
        idx
    }

    /// Consulta a soma no intervalo `[ql, qr)` para uma versão específica.
    ///
    /// # Panics
    /// Entra em pânico se `version >= self.versions()` ou se o intervalo for inválido.
    pub fn query(&self, version: usize, ql: usize, qr: usize) -> i64 {
        assert!(version < self.roots.len(), "versão inválida: {version}");
        assert!(
            ql <= qr && qr <= self.len,
            "intervalo [{ql}, {qr}) inválido para tamanho {}",
            self.len
        );
        if self.len == 0 || ql == qr {
            return 0;
        }
        Self::query_node(Some(self.roots[version]), 0, self.len, ql, qr, &self.nodes)
    }

    fn query_node(
        current: Option<usize>,
        l: usize,
        r: usize,
        ql: usize,
        qr: usize,
        nodes: &Vec<Node>,
    ) -> i64 {
        let Some(idx) = current else {
            return 0;
        };
        if ql <= l && r <= qr {
            return nodes[idx].sum;
        }
        if qr <= l || r <= ql {
            return 0;
        }

        let mid = l + (r - l) / 2;
        Self::query_node(nodes[idx].left, l, mid, ql, qr, nodes)
            + Self::query_node(nodes[idx].right, mid, r, ql, qr, nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_persistent_versions() {
        let mut pst = PersistentSegmentTree::from_slice(&[1, 2, 3, 4, 5]);
        assert_eq!(pst.versions(), 1);
        assert_eq!(pst.query(0, 0, 5), 15);

        let v1 = pst.update(0, 2, 10);
        assert_eq!(v1, 1);
        assert_eq!(pst.query(0, 0, 5), 15);
        assert_eq!(pst.query(1, 0, 5), 22);
        assert_eq!(pst.query(1, 1, 4), 16);

        let v2 = pst.update(1, 0, 0);
        assert_eq!(v2, 2);
        assert_eq!(pst.query(0, 0, 1), 1);
        assert_eq!(pst.query(1, 0, 1), 1);
        assert_eq!(pst.query(2, 0, 1), 0);
    }

    #[test]
    fn test_empty_tree() {
        let pst = PersistentSegmentTree::from_slice(&[]);
        assert!(pst.is_empty());
        assert_eq!(pst.len(), 0);
        assert_eq!(pst.query(0, 0, 0), 0);
    }
}
