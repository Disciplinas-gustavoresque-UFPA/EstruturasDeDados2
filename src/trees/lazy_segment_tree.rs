#[test]
    fn test_overlapping_range_updates_and_queries() {
        let initial = [4, -2, 7, 1, 9, -5, 3, 6];
        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        // Atualizações sobrepostas em subintervalos
        st.range_update(1, 6, 4);
        naive.range_update(1, 6, 4);
        assert_eq!(st.query(0, 8), naive.query(0, 8));
        assert_eq!(st.query(1, 6), naive.query(1, 6));

        st.range_update(3, 8, -3);
        naive.range_update(3, 8, -3);
        assert_eq!(st.query(2, 7), naive.query(2, 7));
        assert_eq!(st.query(0, 8), naive.query(0, 8));

        // Incremento neutro (delta = 0) não deve alterar o estado
        st.range_update(0, 8, 0);
        naive.range_update(0, 8, 0);
        assert_eq!(st.query(0, 8), naive.query(0, 8));
    }

    #[test]
    fn test_boundary_and_empty_intervals() {
        let mut empty_st = LazySegmentTree::new(0);
        assert!(empty_st.is_empty());
        assert_eq!(empty_st.len(), 0);
        assert_eq!(empty_st.query(0, 0), 0);
        empty_st.range_update(0, 0, 25);

        let initial = [15, 25, 35, 45];
        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        // Intervalos vazios (l == r)
        assert_eq!(st.query(2, 2), 0);
        st.range_update(2, 2, 100);
        assert_eq!(st.query(0, 4), naive.query(0, 4));

        // Elemento único e intervalo completo
        assert_eq!(st.query(1, 2), naive.query(1, 2));
        st.range_update(0, 4, 10);
        naive.range_update(0, 4, 10);
        assert_eq!(st.query(0, 4), naive.query(0, 4));
    }

    #[test]
    fn test_stress_against_naive_reference() {
        let mut rng = Rng(20261216);
        let n = 256;
        let initial: Vec<i64> = (0..n).map(|_| rng.gen_delta() * 3).collect();

        let mut st = LazySegmentTree::from_slice(&initial);
        let mut naive = NaiveArray::new(&initial);

        for step in 0..1_500 {
            let a = rng.gen_range(n + 1);
            let b = rng.gen_range(n + 1);
            let (l, r) = if a <= b { (a, b) } else { (b, a) };

            if step % 2 == 0 {
                let delta = rng.gen_delta() * 2;
                st.range_update(l, r, delta);
                naive.range_update(l, r, delta);
            } else {
                assert_eq!(
                    st.query(l, r),
                    naive.query(l, r),
                    "falha no passo {step} no intervalo [{l}, {r})"
                );
            }
        }
    }

    #[test]
    #[should_panic]
    fn test_panic_when_left_greater_than_right() {
        let mut st = LazySegmentTree::from_slice(&[1, 2, 3, 4, 5]);
        st.query(4, 2);
    }

    #[test]
    #[should_panic]
    fn test_panic_when_right_exceeds_length() {
        let mut st = LazySegmentTree::from_slice(&[1, 2, 3]);
        st.range_update(0, 4, 1);
    }
