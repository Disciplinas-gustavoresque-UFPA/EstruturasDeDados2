/// Represents a point in the K-dimensional space.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub coordinates: Vec<f64>,
}

impl Point {
    /// Calculates the squared Euclidean distance between two points.
    /// Omitting the square root (sqrt) avoids unnecessary overhead during search.
    pub fn squared_distance(&self, other: &Point) -> f64 {
        debug_assert_eq!(
            self.coordinates.len(),
            other.coordinates.len(),
            "Points must have the same dimensionality"
        );
        self.coordinates
            .iter()
            .zip(other.coordinates.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum()
    }
}

/// A node within the tree managed by Arena Allocation (indices instead of heap pointers).
#[derive(Debug)]
pub struct KdNode {
    pub point: Point,
    pub left: Option<usize>,
    pub right: Option<usize>,
}

/// The main KD-Tree structure.
///
/// Note: coordinates are assumed to be finite `f64` values (`NaN` is not supported).
#[derive(Debug)]
pub struct KdTree {
    pub arena: Vec<KdNode>,
    pub root: Option<usize>,
    pub dimensions: usize,
}

impl KdTree {
    /// Creates an empty KD-Tree for points of `dimensions` coordinates.
    ///
    /// # Panics
    /// Panics if `dimensions == 0`.
    pub fn new(dimensions: usize) -> Self {
        assert!(dimensions > 0, "KD-Tree dimensions must be greater than 0");
        KdTree {
            arena: Vec::new(),
            root: None,
            dimensions,
        }
    }

    pub fn size(&self) -> usize {
        self.arena.len()
    }

    /// Inserts a new point into the KD-Tree.
    ///
    /// # Panics
    /// Panics if `point.coordinates.len() != self.dimensions`.
    pub fn insert(&mut self, point: Point) {
        assert_eq!(
            point.coordinates.len(),
            self.dimensions,
            "Point dimensionality ({}) does not match KD-Tree dimensions ({})",
            point.coordinates.len(),
            self.dimensions
        );

        let new_node = KdNode {
            point,
            left: None,
            right: None,
        };

        let new_index = self.arena.len();
        self.arena.push(new_node);

        if self.root.is_none() {
            self.root = Some(new_index);
            return;
        }

        let mut current_idx = self.root.unwrap();
        let mut depth = 0;

        loop {
            let axis = depth % self.dimensions;
            let go_left = self.arena[new_index].point.coordinates[axis]
                < self.arena[current_idx].point.coordinates[axis];

            if go_left {
                match self.arena[current_idx].left {
                    Some(left_idx) => current_idx = left_idx,
                    None => {
                        self.arena[current_idx].left = Some(new_index);
                        break;
                    }
                }
            } else {
                match self.arena[current_idx].right {
                    Some(right_idx) => current_idx = right_idx,
                    None => {
                        self.arena[current_idx].right = Some(new_index);
                        break;
                    }
                }
            }
            depth += 1;
        }
    }

    /// Finds the nearest neighbor and returns a cloned `Point` (kept for API compatibility).
    ///
    /// # Panics
    /// Panics if `target.coordinates.len() != self.dimensions`.
    pub fn nearest(&self, target: &Point) -> Option<Point> {
        self.nearest_ref(target).cloned()
    }

    /// Finds a reference to the nearest neighbor without cloning the result.
    ///
    /// # Panics
    /// Panics if `target.coordinates.len() != self.dimensions`.
    pub fn nearest_ref(&self, target: &Point) -> Option<&Point> {
        self.nearest_with_stats(target).map(|(point, _)| point)
    }

    /// Finds a reference to the nearest neighbor and returns `(point, nodes_visited)`.
    /// Uses iterative DFS with geometric pruning to prevent stack overflow on degenerate trees.
    ///
    /// # Panics
    /// Panics if `target.coordinates.len() != self.dimensions`.
    pub fn nearest_with_stats(&self, target: &Point) -> Option<(&Point, usize)> {
        assert_eq!(
            target.coordinates.len(),
            self.dimensions,
            "Target dimensionality ({}) does not match KD-Tree dimensions ({})",
            target.coordinates.len(),
            self.dimensions
        );

        let root_idx = self.root?;

        let mut best_idx = root_idx;
        let mut best_dist = f64::INFINITY;
        let mut visited = 0usize;

        // Stack entries: (node_index, depth, inherited_squared_lower_bound)
        let mut stack = Vec::with_capacity(64);
        stack.push((root_idx, 0usize, 0.0f64));

        while let Some((current_idx, depth, lower_bound)) = stack.pop() {
            if lower_bound >= best_dist {
                continue;
            }

            visited += 1;
            let current_node = &self.arena[current_idx];
            let current_point = &current_node.point;

            let dist = target.squared_distance(current_point);
            if dist < best_dist {
                best_dist = dist;
                best_idx = current_idx;
            }

            let axis = depth % self.dimensions;
            let diff = target.coordinates[axis] - current_point.coordinates[axis];
            let go_left = diff < 0.0;

            let (first_branch, second_branch) = if go_left {
                (current_node.left, current_node.right)
            } else {
                (current_node.right, current_node.left)
            };

            let axis_dist = diff * diff;
            let second_bound = lower_bound.max(axis_dist);
            if second_bound < best_dist
                && let Some(next_idx) = second_branch
            {
                stack.push((next_idx, depth + 1, second_bound));
            }

            if let Some(next_idx) = first_branch {
                stack.push((next_idx, depth + 1, lower_bound));
            }
        }

        Some((&self.arena[best_idx].point, visited))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn linear_nearest<'a>(points: &'a [Point], target: &Point) -> Option<&'a Point> {
        points.iter().min_by(|a, b| {
            let da = target.squared_distance(a);
            let db = target.squared_distance(b);
            da.total_cmp(&db)
        })
    }

    #[test]
    fn test_kdtree_insertion() {
        let mut tree = KdTree::new(2);

        tree.insert(Point {
            coordinates: vec![3.0, 6.0],
        });
        tree.insert(Point {
            coordinates: vec![17.0, 15.0],
        });
        tree.insert(Point {
            coordinates: vec![13.0, 15.0],
        });
        tree.insert(Point {
            coordinates: vec![6.0, 12.0],
        });
        tree.insert(Point {
            coordinates: vec![9.0, 1.0],
        });

        assert_eq!(tree.size(), 5);

        let root_idx = tree.root.unwrap();
        let root_node = &tree.arena[root_idx];
        assert_eq!(root_node.point.coordinates, vec![3.0, 6.0]);

        assert!(root_node.right.is_some());
        let right_child = &tree.arena[root_node.right.unwrap()];
        assert_eq!(right_child.point.coordinates, vec![17.0, 15.0]);
    }

    #[test]
    fn test_nearest_neighbor_search() {
        let mut tree = KdTree::new(2);

        let points = vec![
            vec![2.0, 3.0],
            vec![5.0, 4.0],
            vec![9.0, 6.0],
            vec![4.0, 7.0],
            vec![8.0, 1.0],
            vec![7.0, 2.0],
        ];

        for coords in points {
            tree.insert(Point {
                coordinates: coords,
            });
        }

        let target_exact = Point {
            coordinates: vec![9.0, 6.0],
        };
        assert_eq!(
            tree.nearest(&target_exact).unwrap().coordinates,
            vec![9.0, 6.0]
        );

        let target_close = Point {
            coordinates: vec![9.0, 2.0],
        };
        assert_eq!(
            tree.nearest(&target_close).unwrap().coordinates,
            vec![8.0, 1.0]
        );

        let target_boundary = Point {
            coordinates: vec![3.0, 4.5],
        };
        assert_eq!(
            tree.nearest(&target_boundary).unwrap().coordinates,
            vec![2.0, 3.0]
        );
    }

    #[test]
    fn test_empty_tree_returns_none() {
        let tree = KdTree::new(3);
        assert_eq!(tree.size(), 0);
        let target = Point {
            coordinates: vec![1.0, 2.0, 3.0],
        };
        assert_eq!(tree.nearest_ref(&target), None);
        assert_eq!(tree.nearest(&target), None);
    }

    #[test]
    fn test_single_point() {
        let mut tree = KdTree::new(3);
        let only = Point {
            coordinates: vec![-4.5, 2.0, 9.0],
        };
        tree.insert(only.clone());

        assert_eq!(tree.size(), 1);
        assert_eq!(tree.nearest_ref(&only), Some(&only));
        assert_eq!(
            tree.nearest_ref(&Point {
                coordinates: vec![100.0, -50.0, 0.0],
            }),
            Some(&only)
        );
    }

    #[test]
    fn test_duplicate_points() {
        let mut tree = KdTree::new(2);
        let dup = Point {
            coordinates: vec![5.0, 5.0],
        };
        for _ in 0..5 {
            tree.insert(dup.clone());
        }
        tree.insert(Point {
            coordinates: vec![10.0, 10.0],
        });

        assert_eq!(tree.size(), 6);
        assert_eq!(tree.nearest_ref(&dup), Some(&dup));
    }

    #[test]
    #[should_panic(expected = "dimensions must be greater than 0")]
    fn test_zero_dimensions_panics() {
        let _ = KdTree::new(0);
    }

    #[test]
    #[should_panic(expected = "does not match KD-Tree dimensions")]
    fn test_insert_mismatched_dimensions_panics() {
        let mut tree = KdTree::new(3);
        tree.insert(Point {
            coordinates: vec![1.0, 2.0],
        });
    }

    #[test]
    #[should_panic(expected = "does not match KD-Tree dimensions")]
    fn test_nearest_mismatched_dimensions_panics() {
        let mut tree = KdTree::new(3);
        tree.insert(Point {
            coordinates: vec![1.0, 2.0, 3.0],
        });
        let _ = tree.nearest_ref(&Point {
            coordinates: vec![1.0, 2.0],
        });
    }

    #[test]
    fn test_degenerate_sorted_insertion_no_stack_overflow() {
        let n = 2_000;
        let mut rng = StdRng::seed_from_u64(12345);
        let mut tree = KdTree::new(3);
        let mut points = Vec::with_capacity(n);

        for i in 0..n {
            let base = i as f64;
            let p = Point {
                coordinates: vec![
                    base + rng.gen_range(0.0..0.4),
                    base + rng.gen_range(0.0..0.4),
                    base + rng.gen_range(0.0..0.4),
                ],
            };
            tree.insert(p.clone());
            points.push(p);
        }

        for _ in 0..50 {
            let target = Point {
                coordinates: vec![
                    rng.gen_range(0.0..(n as f64)),
                    rng.gen_range(0.0..(n as f64)),
                    rng.gen_range(0.0..(n as f64)),
                ],
            };
            let (kd_res, _) = tree.nearest_with_stats(&target).unwrap();
            let lin_res = linear_nearest(&points, &target).unwrap();
            let kd_dist = target.squared_distance(kd_res);
            let lin_dist = target.squared_distance(lin_res);
            assert!((kd_dist - lin_dist).abs() < 1e-12);
        }
    }

    #[test]
    fn test_differential_multiple_seeds_and_dimensions() {
        for &dims in &[2usize, 3, 8] {
            for &seed in &[42u64, 2026] {
                let mut rng = StdRng::seed_from_u64(seed + dims as u64);
                let mut tree = KdTree::new(dims);
                let mut points = Vec::with_capacity(300);

                for _ in 0..300 {
                    let coords = (0..dims).map(|_| rng.gen_range(-1000.0..1000.0)).collect();
                    let p = Point {
                        coordinates: coords,
                    };
                    tree.insert(p.clone());
                    points.push(p);
                }

                for _ in 0..60 {
                    let coords = (0..dims).map(|_| rng.gen_range(-1000.0..1000.0)).collect();
                    let target = Point {
                        coordinates: coords,
                    };
                    let kd_res = tree.nearest_ref(&target).unwrap();
                    let lin_res = linear_nearest(&points, &target).unwrap();
                    let kd_dist = target.squared_distance(kd_res);
                    let lin_dist = target.squared_distance(lin_res);
                    assert!(
                        (kd_dist - lin_dist).abs() < 1e-11,
                        "Divergência em d={dims}, seed={seed}: KD={kd_dist} vs Linear={lin_dist}"
                    );
                }
            }
        }
    }

    #[test]
    fn test_pruning_reduces_visited_nodes_in_3d() {
        let mut rng = StdRng::seed_from_u64(20260919);
        let n = 10_000;
        let mut tree = KdTree::new(3);

        for _ in 0..n {
            tree.insert(Point {
                coordinates: vec![
                    rng.gen_range(0.0..1000.0),
                    rng.gen_range(0.0..1000.0),
                    rng.gen_range(0.0..1000.0),
                ],
            });
        }

        let mut total_visited = 0usize;
        let queries = 100;
        for _ in 0..queries {
            let target = Point {
                coordinates: vec![
                    rng.gen_range(0.0..1000.0),
                    rng.gen_range(0.0..1000.0),
                    rng.gen_range(0.0..1000.0),
                ],
            };
            let (_, visited) = tree.nearest_with_stats(&target).unwrap();
            total_visited += visited;
        }

        let avg_visited = total_visited as f64 / queries as f64;
        // Em 3D com 10.000 pontos aleatórios, a poda visita uma fração pequena da árvore
        assert!(
            avg_visited < (n as f64) * 0.05,
            "Poda ineficiente: média de {avg_visited:.1} nós visitados para n={n}"
        );
    }
}
