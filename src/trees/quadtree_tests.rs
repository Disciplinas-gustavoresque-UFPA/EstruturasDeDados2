use super::{BoundingBox, Point, QuadTree};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

fn verifica_invariante<T>(tree: &QuadTree<T>) {
    assert!(!tree.nodes.is_empty());

    let mut total = 0usize;
    let mut stack = vec![(0usize, 0usize)];
    while let Some((idx, depth)) = stack.pop() {
        let node = &tree.nodes[idx];
        total += node.entries.len();

        for (point, _) in &node.entries {
            assert!(
                node.bounds.contains(*point),
                "ponto fora dos limites do nó {idx}"
            );
        }

        if let Some(children) = node.children {
            // Nós internos sempre redistribuem suas entradas para as folhas.
            assert!(node.entries.is_empty());
            assert!(depth < tree.max_depth);
            for &child in &children {
                assert!(child < tree.nodes.len());
                stack.push((child, depth + 1));
            }
        } else if depth < tree.max_depth && node.bounds.can_subdivide() {
            assert!(node.entries.len() <= tree.node_capacity);
        }
    }

    assert_eq!(total, tree.len());
    assert_eq!(tree.is_empty(), total == 0);
}

#[test]
fn arvore_vazia_e_limites() {
    let bounds = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
    let tree: QuadTree<i32> = QuadTree::new(bounds);

    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert_eq!(tree.bounds(), bounds);
    assert!(tree.query_range(&bounds).is_empty());
    assert_eq!(tree.nearest_neighbor(Point::new(50.0, 50.0)), None);
    assert_eq!(tree.iter().len(), 0);
    verifica_invariante(&tree);
}

#[test]
#[should_panic(expected = "node_capacity")]
fn capacidade_zero_causa_panic() {
    let bounds = BoundingBox::new(0.0, 0.0, 10.0, 10.0);
    let _tree: QuadTree<()> = QuadTree::with_capacity(bounds, 0);
}

#[test]
#[should_panic(expected = "finitas")]
fn ponto_nan_causa_panic() {
    let _ = Point::new(f64::NAN, 1.0);
}

#[test]
#[should_panic(expected = "limites inválidos")]
fn bounding_box_invertida_causa_panic() {
    let _ = BoundingBox::new(10.0, 0.0, 5.0, 10.0);
}

#[test]
fn rejeita_pontos_fora_dos_limites_e_nan() {
    let bounds = BoundingBox::new(0.0, 0.0, 10.0, 10.0);
    let mut tree = QuadTree::with_capacity(bounds, 2);

    assert!(!tree.insert(Point::new(-0.1, 5.0), "fora_oeste"));
    assert!(!tree.insert(Point::new(10.1, 5.0), "fora_leste"));
    assert!(!tree.insert(Point::new(5.0, -0.1), "fora_sul"));
    assert!(!tree.insert(Point::new(5.0, 10.1), "fora_norte"));
    assert!(!tree.insert(
        Point {
            x: f64::NAN,
            y: 1.0
        },
        "nan"
    ));
    assert!(tree.is_empty());

    assert!(tree.insert(Point::new(0.0, 0.0), "canto_sw"));
    assert!(tree.insert(Point::new(10.0, 10.0), "canto_ne"));
    assert_eq!(tree.len(), 2);
    assert_eq!(
        tree.nearest_neighbor(Point {
            x: f64::INFINITY,
            y: 0.0
        }),
        None
    );
    verifica_invariante(&tree);
}

#[test]
fn subdivisao_fronteiras_e_clear() {
    let bounds = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
    let mut tree = QuadTree::with_capacity(bounds, 2);

    // Pontos sobre as linhas médias x=50 e y=50 e nos quatro quadrantes.
    let pontos = [
        (Point::new(50.0, 50.0), 1),
        (Point::new(25.0, 75.0), 2),
        (Point::new(75.0, 75.0), 3),
        (Point::new(25.0, 25.0), 4),
        (Point::new(75.0, 25.0), 5),
        (Point::new(50.0, 10.0), 6),
        (Point::new(10.0, 50.0), 7),
    ];

    for (p, v) in pontos {
        assert!(tree.insert(p, v));
        verifica_invariante(&tree);
    }

    assert_eq!(tree.len(), pontos.len());
    assert!(tree.nodes.len() > 1);

    let todos = tree.query_range(&bounds);
    assert_eq!(todos.len(), pontos.len());

    let mut iter = tree.iter();
    assert_eq!(iter.len(), pontos.len());
    assert_eq!(iter.by_ref().count(), pontos.len());
    assert_eq!(iter.next(), None);

    tree.clear();
    assert!(tree.is_empty());
    assert_eq!(tree.nodes.len(), 1);
    verifica_invariante(&tree);
}

#[test]
fn pontos_coincidentes_respeitam_profundidade_maxima() {
    let bounds = BoundingBox::new(0.0, 0.0, 64.0, 64.0);
    let mut tree = QuadTree::with_limits(bounds, 2, 8);
    let p = Point::new(16.0, 16.0);

    for i in 0..20 {
        assert!(tree.insert(p, i));
    }

    assert_eq!(tree.len(), 20);
    verifica_invariante(&tree);

    let area = BoundingBox::new(15.0, 15.0, 17.0, 17.0);
    assert_eq!(tree.query_range(&area).len(), 20);

    let (mais_proximo, _) = tree.nearest_neighbor(Point::new(16.0, 16.0)).unwrap();
    assert_eq!(mais_proximo, p);
}

#[test]
fn insert_point_sem_payload() {
    let bounds = BoundingBox::new(-10.0, -10.0, 10.0, 10.0);
    let mut tree = QuadTree::new(bounds);

    assert!(tree.insert_point(Point::new(-5.0, -5.0)));
    assert!(tree.insert_point(Point::new(2.0, 3.0)));
    assert!(tree.insert_point(Point::new(8.0, 8.0)));

    let (p, &()) = tree.nearest_neighbor(Point::new(1.5, 2.5)).unwrap();
    assert_eq!(p, Point::new(2.0, 3.0));
    verifica_invariante(&tree);
}

#[test]
fn diferencial_aleatorio_contra_busca_linear() {
    let bounds = BoundingBox::new(-1000.0, -1000.0, 1000.0, 1000.0);
    let mut tree = QuadTree::with_capacity(bounds, 4);
    let mut pontos: Vec<(Point, usize)> = Vec::new();
    let mut rng = StdRng::seed_from_u64(0x2026_0AD7);

    for id in 0..1_500usize {
        let p = Point::new(
            rng.gen_range(-1000.0..=1000.0),
            rng.gen_range(-1000.0..=1000.0),
        );
        assert!(tree.insert(p, id));
        pontos.push((p, id));
    }

    verifica_invariante(&tree);

    // Valida 100 consultas de região contra varredura linear.
    for _ in 0..100 {
        let x1: f64 = rng.gen_range(-1100.0..=1100.0);
        let x2: f64 = rng.gen_range(-1100.0..=1100.0);
        let y1: f64 = rng.gen_range(-1100.0..=1100.0);
        let y2: f64 = rng.gen_range(-1100.0..=1100.0);
        let range = BoundingBox::new(x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2));

        let mut obtido: Vec<usize> = tree
            .query_range(&range)
            .into_iter()
            .map(|(_, &id)| id)
            .collect();
        let mut esperado: Vec<usize> = pontos
            .iter()
            .filter(|(p, _)| range.contains(*p))
            .map(|(_, id)| *id)
            .collect();
        obtido.sort_unstable();
        esperado.sort_unstable();
        assert_eq!(obtido, esperado);
    }

    // Valida 200 consultas de vizinho mais próximo contra busca linear.
    for _ in 0..200 {
        let alvo = Point::new(
            rng.gen_range(-1200.0..=1200.0),
            rng.gen_range(-1200.0..=1200.0),
        );
        let (p_obtido, _) = tree.nearest_neighbor(alvo).unwrap();
        let dist_obtida = p_obtido.distance_squared(alvo);

        let dist_esperada = pontos
            .iter()
            .map(|(p, _)| p.distance_squared(alvo))
            .fold(f64::INFINITY, f64::min);

        assert!(
            (dist_obtida - dist_esperada).abs() <= 1e-9,
            "distância divergente: obtida={dist_obtida}, esperada={dist_esperada}"
        );
    }
}

#[test]
fn estresse_grande_volume_de_pontos() {
    let bounds = BoundingBox::new(0.0, 0.0, 10_000.0, 10_000.0);
    let mut tree = QuadTree::with_capacity(bounds, 8);
    let mut rng = StdRng::seed_from_u64(0x57E5_5202);

    for i in 0..20_000usize {
        let p = Point::new(rng.gen_range(0.0..=10_000.0), rng.gen_range(0.0..=10_000.0));
        assert!(tree.insert(p, i));
    }

    assert_eq!(tree.len(), 20_000);
    verifica_invariante(&tree);

    let sub = BoundingBox::new(2_000.0, 2_000.0, 2_500.0, 2_500.0);
    let encontrados = tree.query_range(&sub);
    assert!(!encontrados.is_empty());
    assert!(encontrados.iter().all(|(p, _)| sub.contains(*p)));

    let alvo = Point::new(5_000.0, 5_000.0);
    let (vizinho, _) = tree.nearest_neighbor(alvo).unwrap();
    assert!(vizinho.distance(alvo) < 500.0);
}
