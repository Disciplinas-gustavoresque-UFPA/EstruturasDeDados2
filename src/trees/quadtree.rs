use std::iter::FusedIterator;

/// Capacidade padrão de pontos armazenados em cada folha antes de subdividir.
pub const DEFAULT_NODE_CAPACITY: usize = 4;
/// Profundidade máxima padrão para limitar subdivisões em pontos coincidentes ou muito próximos.
pub const DEFAULT_MAX_DEPTH: usize = 32;

/// Ponto bidimensional em coordenadas cartesianas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Cria um ponto validando que ambas as coordenadas são finitas.
    #[must_use]
    pub fn new(x: f64, y: f64) -> Self {
        assert!(
            x.is_finite() && y.is_finite(),
            "coordenadas do ponto devem ser finitas"
        );
        Self { x, y }
    }

    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    #[inline]
    #[must_use]
    pub fn distance_squared(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    #[inline]
    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

/// Caixa delimitadora fechada `[min_x, max_x] x [min_y, max_y]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BoundingBox {
    /// Cria uma caixa delimitadora validando limites finitos e ordenados.
    #[must_use]
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self {
        assert!(
            min_x.is_finite() && min_y.is_finite() && max_x.is_finite() && max_y.is_finite(),
            "limites da BoundingBox devem ser finitos"
        );
        assert!(
            min_x <= max_x && min_y <= max_y,
            "limites inválidos: min deve ser menor ou igual a max"
        );
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    #[inline]
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.min_x
            && point.x <= self.max_x
            && point.y >= self.min_y
            && point.y <= self.max_y
    }

    #[inline]
    #[must_use]
    pub fn intersects(&self, other: &Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    /// Distância euclidiana ao quadrado mínima entre `point` e qualquer ponto da caixa.
    #[inline]
    #[must_use]
    pub fn min_distance_squared(&self, point: Point) -> f64 {
        let dx = if point.x < self.min_x {
            self.min_x - point.x
        } else if point.x > self.max_x {
            point.x - self.max_x
        } else {
            0.0
        };
        let dy = if point.y < self.min_y {
            self.min_y - point.y
        } else if point.y > self.max_y {
            point.y - self.max_y
        } else {
            0.0
        };
        dx * dx + dy * dy
    }

    #[inline]
    fn midpoints(&self) -> (f64, f64) {
        (
            self.min_x + (self.max_x - self.min_x) * 0.5,
            self.min_y + (self.max_y - self.min_y) * 0.5,
        )
    }

    #[inline]
    fn can_subdivide(&self) -> bool {
        let (mid_x, mid_y) = self.midpoints();
        mid_x > self.min_x && mid_x < self.max_x && mid_y > self.min_y && mid_y < self.max_y
    }

    /// Divide a região nos quadrantes `[NW, NE, SW, SE]`.
    fn subdivide(&self) -> [Self; 4] {
        let (mid_x, mid_y) = self.midpoints();
        [
            Self {
                min_x: self.min_x,
                min_y: mid_y,
                max_x: mid_x,
                max_y: self.max_y,
            },
            Self {
                min_x: mid_x,
                min_y: mid_y,
                max_x: self.max_x,
                max_y: self.max_y,
            },
            Self {
                min_x: self.min_x,
                min_y: self.min_y,
                max_x: mid_x,
                max_y: mid_y,
            },
            Self {
                min_x: mid_x,
                min_y: self.min_y,
                max_x: self.max_x,
                max_y: mid_y,
            },
        ]
    }

    /// Mapeia um ponto interno para um único quadrante `[0: NW, 1: NE, 2: SW, 3: SE]`.
    #[inline]
    fn quadrant_index(&self, point: Point) -> usize {
        let (mid_x, mid_y) = self.midpoints();
        let east = point.x >= mid_x;
        let north = point.y >= mid_y;
        match (north, east) {
            (true, false) => 0,
            (true, true) => 1,
            (false, false) => 2,
            (false, true) => 3,
        }
    }
}

#[derive(Clone, Debug)]
struct Node<T> {
    bounds: BoundingBox,
    entries: Vec<(Point, T)>,
    children: Option<[usize; 4]>,
}

impl<T> Node<T> {
    fn new(bounds: BoundingBox) -> Self {
        Self {
            bounds,
            entries: Vec::new(),
            children: None,
        }
    }
}

/// Árvore espacial 2D alocada em arena para consultas por região e vizinho mais próximo.
#[derive(Clone, Debug)]
pub struct QuadTree<T = ()> {
    nodes: Vec<Node<T>>,
    node_capacity: usize,
    max_depth: usize,
    len: usize,
}

impl<T> QuadTree<T> {
    /// Cria uma QuadTree vazia com capacidade e profundidade máximas padrão.
    #[must_use]
    pub fn new(bounds: BoundingBox) -> Self {
        Self::with_limits(bounds, DEFAULT_NODE_CAPACITY, DEFAULT_MAX_DEPTH)
    }

    /// Cria uma QuadTree vazia com capacidade explícita por folha.
    #[must_use]
    pub fn with_capacity(bounds: BoundingBox, node_capacity: usize) -> Self {
        Self::with_limits(bounds, node_capacity, DEFAULT_MAX_DEPTH)
    }

    /// Cria uma QuadTree com capacidade por folha e profundidade máxima explícitas.
    #[must_use]
    pub fn with_limits(bounds: BoundingBox, node_capacity: usize, max_depth: usize) -> Self {
        assert!(node_capacity > 0, "node_capacity deve ser maior que zero");
        Self {
            nodes: vec![Node::new(bounds)],
            node_capacity,
            max_depth,
            len: 0,
        }
    }

    #[must_use]
    pub fn bounds(&self) -> BoundingBox {
        self.nodes[0].bounds
    }

    #[must_use]
    pub fn node_capacity(&self) -> usize {
        self.node_capacity
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Remove todos os pontos mantendo os limites e a configuração da árvore.
    pub fn clear(&mut self) {
        let root_bounds = self.nodes[0].bounds;
        self.nodes.clear();
        self.nodes.push(Node::new(root_bounds));
        self.len = 0;
    }

    /// Insere `(point, value)` em tempo `O(log n)` médio. Retorna `false` se o ponto estiver fora dos limites.
    pub fn insert(&mut self, point: Point, value: T) -> bool {
        if !point.is_finite() || !self.nodes[0].bounds.contains(point) {
            return false;
        }

        let mut node_idx = 0usize;
        let mut depth = 0usize;

        loop {
            if let Some(children) = self.nodes[node_idx].children {
                let quadrant = self.nodes[node_idx].bounds.quadrant_index(point);
                node_idx = children[quadrant];
                depth += 1;
                continue;
            }

            let should_split = self.nodes[node_idx].entries.len() >= self.node_capacity
                && depth < self.max_depth
                && self.nodes[node_idx].bounds.can_subdivide();

            if !should_split {
                self.nodes[node_idx].entries.push((point, value));
                self.len += 1;
                return true;
            }

            self.subdivide_node(node_idx);
        }
    }

    /// Retorna todos os pontos contidos em `range` com poda de quadrantes fora da área (`O(k + log n)` médio).
    #[must_use]
    pub fn query_range(&self, range: &BoundingBox) -> Vec<(Point, &T)> {
        let mut results = Vec::new();
        if self.is_empty() || !self.nodes[0].bounds.intersects(range) {
            return results;
        }

        let mut stack = vec![0usize];
        while let Some(node_idx) = stack.pop() {
            let node = &self.nodes[node_idx];
            if !node.bounds.intersects(range) {
                continue;
            }

            for (point, value) in &node.entries {
                if range.contains(*point) {
                    results.push((*point, value));
                }
            }

            if let Some(children) = node.children {
                for &child in &children {
                    if self.nodes[child].bounds.intersects(range) {
                        stack.push(child);
                    }
                }
            }
        }

        results
    }

    /// Retorna o ponto mais próximo de `target` com poda geométrica (`O(log n)` médio).
    #[must_use]
    pub fn nearest_neighbor(&self, target: Point) -> Option<(Point, &T)> {
        if self.is_empty() || !target.is_finite() {
            return None;
        }

        let mut best_dist_sq = f64::INFINITY;
        let mut best_entry: Option<(usize, usize)> = None;
        let mut stack = vec![(0usize, self.nodes[0].bounds.min_distance_squared(target))];

        while let Some((node_idx, box_dist_sq)) = stack.pop() {
            if box_dist_sq >= best_dist_sq {
                continue;
            }

            let node = &self.nodes[node_idx];
            for (entry_idx, (point, _)) in node.entries.iter().enumerate() {
                let dist_sq = point.distance_squared(target);
                if dist_sq < best_dist_sq {
                    best_dist_sq = dist_sq;
                    best_entry = Some((node_idx, entry_idx));
                }
            }

            if let Some(children) = node.children {
                // Ordena do mais distante para o mais próximo para desempilhar primeiro o quadrante mais promissor.
                let mut candidates = [
                    (
                        children[0],
                        self.nodes[children[0]].bounds.min_distance_squared(target),
                    ),
                    (
                        children[1],
                        self.nodes[children[1]].bounds.min_distance_squared(target),
                    ),
                    (
                        children[2],
                        self.nodes[children[2]].bounds.min_distance_squared(target),
                    ),
                    (
                        children[3],
                        self.nodes[children[3]].bounds.min_distance_squared(target),
                    ),
                ];
                candidates.sort_by(|a, b| b.1.total_cmp(&a.1));

                for (child_idx, child_dist_sq) in candidates {
                    if child_dist_sq < best_dist_sq {
                        stack.push((child_idx, child_dist_sq));
                    }
                }
            }
        }

        best_entry.map(|(node_idx, entry_idx)| {
            let (point, value) = &self.nodes[node_idx].entries[entry_idx];
            (*point, value)
        })
    }

    /// Retorna um iterador sobre todos os pares `(Point, &T)` armazenados.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            nodes: &self.nodes,
            node_idx: 0,
            entry_idx: 0,
            remaining: self.len,
        }
    }

    fn subdivide_node(&mut self, node_idx: usize) {
        let bounds = self.nodes[node_idx].bounds;
        let child_bounds = bounds.subdivide();
        let base_idx = self.nodes.len();
        for b in child_bounds {
            self.nodes.push(Node::new(b));
        }
        let children = [base_idx, base_idx + 1, base_idx + 2, base_idx + 3];
        self.nodes[node_idx].children = Some(children);

        let existing = std::mem::take(&mut self.nodes[node_idx].entries);
        for (point, value) in existing {
            let quadrant = bounds.quadrant_index(point);
            self.nodes[children[quadrant]].entries.push((point, value));
        }
    }
}

impl QuadTree<()> {
    /// Insere um ponto sem valor associado em tempo `O(log n)` médio.
    pub fn insert_point(&mut self, point: Point) -> bool {
        self.insert(point, ())
    }
}

/// Iterador sobre os pares `(Point, &T)` de uma [`QuadTree`].
pub struct Iter<'a, T> {
    nodes: &'a [Node<T>],
    node_idx: usize,
    entry_idx: usize,
    remaining: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = (Point, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        while self.node_idx < self.nodes.len() {
            let entries = &self.nodes[self.node_idx].entries;
            if self.entry_idx < entries.len() {
                let (point, value) = &entries[self.entry_idx];
                self.entry_idx += 1;
                self.remaining -= 1;
                return Some((*point, value));
            }
            self.node_idx += 1;
            self.entry_idx = 0;
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}
impl<T> FusedIterator for Iter<'_, T> {}

impl<'a, T> IntoIterator for &'a QuadTree<T> {
    type Item = (Point, &'a T);
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
#[path = "quadtree_tests.rs"]
mod tests;
