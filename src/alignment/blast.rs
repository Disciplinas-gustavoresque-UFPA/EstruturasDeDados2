use super::{Alignment, LocalAlignment, Scoring};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::ops::Range;

/// Erro de validação nos parâmetros do algoritmo BLAST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlastError {
    InvalidWordSize { word_size: usize },
    NegativeXDrop { x_drop: i64 },
    NonPositiveMinScore { min_score: i64 },
}

impl fmt::Display for BlastError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWordSize { word_size } => {
                write!(
                    formatter,
                    "word_size deve ser ao menos 1, mas foi {word_size}"
                )
            }
            Self::NegativeXDrop { x_drop } => {
                write!(formatter, "x_drop não pode ser negativo, mas foi {x_drop}")
            }
            Self::NonPositiveMinScore { min_score } => {
                write!(
                    formatter,
                    "min_score deve ser positivo, mas foi {min_score}"
                )
            }
        }
    }
}

impl std::error::Error for BlastError {}

/// Configuração validada para execução do algoritmo BLAST.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlastConfig {
    word_size: usize,
    x_drop: i64,
    min_score: i64,
    scoring: Scoring,
}

impl BlastConfig {
    /// Cria uma configuração validada para o BLAST.
    pub fn new(
        word_size: usize,
        x_drop: i64,
        min_score: i64,
        scoring: Scoring,
    ) -> Result<Self, BlastError> {
        if word_size == 0 {
            return Err(BlastError::InvalidWordSize { word_size });
        }
        if x_drop < 0 {
            return Err(BlastError::NegativeXDrop { x_drop });
        }
        if min_score <= 0 {
            return Err(BlastError::NonPositiveMinScore { min_score });
        }

        Ok(Self {
            word_size,
            x_drop,
            min_score,
            scoring,
        })
    }

    /// Devolve o tamanho das palavras (*k-mers*) usadas como *seeds*.
    pub fn word_size(&self) -> usize {
        self.word_size
    }

    /// Devolve a queda máxima de pontuação permitida na extensão (*X-drop*).
    pub fn x_drop(&self) -> i64 {
        self.x_drop
    }

    /// Devolve a pontuação mínima para um HSP ser retornado.
    pub fn min_score(&self) -> i64 {
        self.min_score
    }

    /// Devolve o esquema de pontuação configurado.
    pub fn scoring(&self) -> Scoring {
        self.scoring
    }
}

/// Executa o alinhamento local heurístico BLAST (*seed-and-extend* sem lacunas).
///
/// Retorna os HSPs (*High-scoring Segment Pairs*) com pontuação maior ou igual a
/// `config.min_score()`, sem duplicatas exatas e ordenados da maior para a menor
/// pontuação (com desempate pelas posições iniciais nas sequências).
pub fn blast(first: &[u8], second: &[u8], config: &BlastConfig) -> Vec<LocalAlignment> {
    let hits = find_hits(first, second, config.word_size());
    let mut seen = HashSet::new();
    let mut hsps = Vec::new();

    for hit in hits {
        let hsp = extend_hit(first, second, hit, config);
        if hsp.score >= config.min_score()
            && seen.insert((
                hsp.first_range.start,
                hsp.first_range.end,
                hsp.second_range.start,
                hsp.second_range.end,
            ))
        {
            hsps.push(hsp);
        }
    }

    hsps.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.first_range.start.cmp(&right.first_range.start))
            .then_with(|| left.second_range.start.cmp(&right.second_range.start))
            .then_with(|| left.first_range.end.cmp(&right.first_range.end))
    });

    hsps.into_iter()
        .map(|hsp| hsp_to_local_alignment(first, second, hsp))
        .collect()
}

/// Retorna o melhor alinhamento local encontrado pelo BLAST, se houver.
pub fn blast_best(first: &[u8], second: &[u8], config: &BlastConfig) -> Option<LocalAlignment> {
    blast(first, second, config).into_iter().next()
}

fn index_seeds(sequence: &[u8], word_size: usize) -> HashMap<&[u8], Vec<usize>> {
    let mut index: HashMap<&[u8], Vec<usize>> = HashMap::new();
    if word_size == 0 || sequence.len() < word_size {
        return index;
    }

    for (position, word) in sequence.windows(word_size).enumerate() {
        index.entry(word).or_default().push(position);
    }

    index
}

fn find_hits(first: &[u8], second: &[u8], word_size: usize) -> Vec<(usize, usize)> {
    if word_size == 0 || first.len() < word_size || second.len() < word_size {
        return Vec::new();
    }

    let seed_index = index_seeds(first, word_size);
    let mut hits = Vec::new();

    for (second_pos, word) in second.windows(word_size).enumerate() {
        if let Some(first_positions) = seed_index.get(word) {
            for &first_pos in first_positions {
                hits.push((first_pos, second_pos));
            }
        }
    }

    hits
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Hsp {
    score: i64,
    first_range: Range<usize>,
    second_range: Range<usize>,
}

fn substitution_score(first: u8, second: u8, scoring: &Scoring) -> i64 {
    i64::from(if first == second {
        scoring.match_score
    } else {
        scoring.mismatch_score
    })
}

fn extend_hit(first: &[u8], second: &[u8], hit: (usize, usize), config: &BlastConfig) -> Hsp {
    let (first_start, second_start) = hit;
    let word_size = config.word_size();
    let scoring = config.scoring();
    let x_drop = config.x_drop();
    let first_end = first_start + word_size;
    let second_end = second_start + word_size;

    let seed_score: i64 = first[first_start..first_end]
        .iter()
        .zip(&second[second_start..second_end])
        .map(|(&a, &b)| substitution_score(a, b, &scoring))
        .sum();

    let mut best_left_score = 0;
    let mut current_left_score = 0;
    let mut best_left_offset = 0;
    let max_left = first_start.min(second_start);
    for offset in 1..=max_left {
        current_left_score += substitution_score(
            first[first_start - offset],
            second[second_start - offset],
            &scoring,
        );
        if current_left_score > best_left_score {
            best_left_score = current_left_score;
            best_left_offset = offset;
        } else if best_left_score - current_left_score > x_drop {
            break;
        }
    }

    let mut best_right_score = 0;
    let mut current_right_score = 0;
    let mut best_right_offset = 0;
    let max_right = (first.len() - first_end).min(second.len() - second_end);
    for offset in 0..max_right {
        current_right_score += substitution_score(
            first[first_end + offset],
            second[second_end + offset],
            &scoring,
        );
        if current_right_score > best_right_score {
            best_right_score = current_right_score;
            best_right_offset = offset + 1;
        } else if best_right_score - current_right_score > x_drop {
            break;
        }
    }

    Hsp {
        score: seed_score + best_left_score + best_right_score,
        first_range: (first_start - best_left_offset)..(first_end + best_right_offset),
        second_range: (second_start - best_left_offset)..(second_end + best_right_offset),
    }
}

fn hsp_to_local_alignment(first: &[u8], second: &[u8], hsp: Hsp) -> LocalAlignment {
    let aligned_first = first[hsp.first_range.clone()]
        .iter()
        .copied()
        .map(Some)
        .collect();
    let aligned_second = second[hsp.second_range.clone()]
        .iter()
        .copied()
        .map(Some)
        .collect();

    LocalAlignment {
        alignment: Alignment {
            score: hsp.score,
            first: aligned_first,
            second: aligned_second,
        },
        first_range: hsp.first_range,
        second_range: hsp.second_range,
    }
}

#[cfg(test)]
mod tests {
    use super::super::smith_waterman;
    use super::{
        BlastConfig, BlastError, Hsp, Scoring, blast, blast_best, extend_hit, find_hits,
        index_seeds,
    };

    const SCORING: Scoring = Scoring {
        match_score: 2,
        mismatch_score: -1,
        gap_score: -2,
    };

    // Confere a criação de uma configuração válida e o acesso aos seus campos.
    #[test]
    fn creates_valid_config() {
        let config = BlastConfig::new(3, 0, 4, SCORING).unwrap();

        assert_eq!(config.word_size(), 3);
        assert_eq!(config.x_drop(), 0);
        assert_eq!(config.min_score(), 4);
        assert_eq!(config.scoring(), SCORING);
    }

    // Confere a rejeição de word_size igual a zero.
    #[test]
    fn rejects_zero_word_size() {
        let error = BlastConfig::new(0, 2, 4, SCORING).unwrap_err();
        assert_eq!(error, BlastError::InvalidWordSize { word_size: 0 });
    }

    // Confere a rejeição de x_drop negativo.
    #[test]
    fn rejects_negative_x_drop() {
        let error = BlastConfig::new(3, -1, 4, SCORING).unwrap_err();
        assert_eq!(error, BlastError::NegativeXDrop { x_drop: -1 });
    }

    // Confere a rejeição de min_score nulo ou negativo.
    #[test]
    fn rejects_non_positive_min_score() {
        for min_score in [0, -3] {
            let error = BlastConfig::new(3, 2, min_score, SCORING).unwrap_err();
            assert_eq!(error, BlastError::NonPositiveMinScore { min_score });
        }
    }

    // Confere a indexação de k-mers repetidos preservando a ordem das posições.
    #[test]
    fn indexes_repeated_seeds_in_order() {
        let index = index_seeds(b"ABAB", 2);

        assert_eq!(index.get(&b"AB"[..]), Some(&vec![0, 2]));
        assert_eq!(index.get(&b"BA"[..]), Some(&vec![1]));
        assert_eq!(index.len(), 2);
    }

    // Confere que sequências vazias ou menores que word_size não geram hits.
    #[test]
    fn returns_no_hits_for_empty_or_short_sequences() {
        assert!(find_hits(b"", b"ACGT", 3).is_empty());
        assert!(find_hits(b"ACGT", b"", 3).is_empty());
        assert!(find_hits(b"AC", b"ACGT", 3).is_empty());
        assert!(find_hits(b"ACGT", b"AC", 3).is_empty());
    }

    // Confere que sequências sem k-mers em comum não geram hits.
    #[test]
    fn returns_no_hits_when_sequences_do_not_share_seeds() {
        assert!(find_hits(b"AAAA", b"CCCC", 2).is_empty());
    }

    // Confere a localização de hits exatos entre duas sequências.
    #[test]
    fn finds_exact_seed_hits() {
        assert_eq!(find_hits(b"TACG", b"GACGT", 3), vec![(1, 1)]);
        assert_eq!(find_hits(b"TACG", b"GACGT", 2), vec![(1, 1), (2, 2)]);
    }

    // Confere todos os pares gerados quando um k-mer ocorre várias vezes.
    #[test]
    fn finds_all_hits_for_repeated_seeds() {
        assert_eq!(
            find_hits(b"AAA", b"AAA", 2),
            vec![(0, 0), (1, 0), (0, 1), (1, 1)]
        );
    }

    // Confere a extensão bidirecional completa até as bordas das sequências.
    #[test]
    fn extends_hit_bidirectionally_to_sequence_bounds() {
        let config = BlastConfig::new(3, 0, 1, SCORING).unwrap();
        let hsp = extend_hit(b"TTACGCC", b"TTACGCC", (2, 2), &config);

        assert_eq!(
            hsp,
            Hsp {
                score: 14,
                first_range: 0..7,
                second_range: 0..7,
            }
        );
    }

    // Confere que caudas negativas exploradas dentro do x_drop são recortadas.
    #[test]
    fn trims_negative_tails_after_peak() {
        let config = BlastConfig::new(3, 2, 1, SCORING).unwrap();
        let hsp = extend_hit(b"XACGY", b"ZACGW", (1, 1), &config);

        assert_eq!(
            hsp,
            Hsp {
                score: 6,
                first_range: 1..4,
                second_range: 1..4,
            }
        );
    }

    // Confere a travessia de mismatch quando a queda não ultrapassa x_drop.
    #[test]
    fn bridges_mismatch_within_x_drop() {
        let config = BlastConfig::new(3, 1, 1, SCORING).unwrap();
        let hsp = extend_hit(b"ACGTCG", b"ACGCCG", (0, 0), &config);

        assert_eq!(
            hsp,
            Hsp {
                score: 9,
                first_range: 0..6,
                second_range: 0..6,
            }
        );
    }

    // Confere a interrupção da extensão quando a queda ultrapassa x_drop.
    #[test]
    fn stops_extension_when_drop_exceeds_x_drop() {
        let strict = BlastConfig::new(3, 1, 1, SCORING).unwrap();
        assert_eq!(
            extend_hit(b"ACGTTACG", b"ACGCCACG", (0, 0), &strict),
            Hsp {
                score: 6,
                first_range: 0..3,
                second_range: 0..3,
            }
        );

        let permissive = BlastConfig::new(3, 2, 1, SCORING).unwrap();
        assert_eq!(
            extend_hit(b"ACGTTACG", b"ACGCCACG", (0, 0), &permissive),
            Hsp {
                score: 10,
                first_range: 0..8,
                second_range: 0..8,
            }
        );
    }

    // Confere que múltiplos hits no mesmo segmento geram apenas um HSP.
    #[test]
    fn deduplicates_hsps_from_overlapping_seeds() {
        let config = BlastConfig::new(3, 0, 1, SCORING).unwrap();
        let results = blast(b"ACGTAC", b"ACGTAC", &config);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].alignment.score, 12);
        assert_eq!(results[0].first_range, 0..6);
        assert_eq!(results[0].second_range, 0..6);
        assert_eq!(
            results[0].alignment.first,
            [
                Some(b'A'),
                Some(b'C'),
                Some(b'G'),
                Some(b'T'),
                Some(b'A'),
                Some(b'C'),
            ]
        );
        assert_eq!(results[0].alignment.second, results[0].alignment.first);
    }

    // Confere a filtragem de HSPs abaixo de min_score.
    #[test]
    fn filters_hsps_below_min_score() {
        let config = BlastConfig::new(3, 0, 7, SCORING).unwrap();

        assert!(blast(b"ACG", b"ACG", &config).is_empty());
        assert_eq!(blast_best(b"ACG", b"ACG", &config), None);
    }

    // Confere a ordenação por pontuação decrescente e o retorno de blast_best.
    #[test]
    fn orders_hsps_by_score_and_returns_best() {
        let config = BlastConfig::new(3, 0, 6, SCORING).unwrap();
        let results = blast(b"ACGXXXXTGCAT", b"ACGYYYYTGCAT", &config);

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].alignment.score, 10);
        assert_eq!(results[0].first_range, 7..12);
        assert_eq!(results[1].alignment.score, 6);
        assert_eq!(results[1].first_range, 0..3);
        assert_eq!(
            blast_best(b"ACGXXXXTGCAT", b"ACGYYYYTGCAT", &config),
            Some(results[0].clone())
        );
    }

    // Confere o melhor caso: sequências sem seeds em comum ou curtas demais.
    #[test]
    fn handles_best_case_without_shared_seeds() {
        let config = BlastConfig::new(3, 2, 1, SCORING).unwrap();

        for (first, second) in [
            (&b"AAAAAAAA"[..], &b"CCCCCCCC"[..]),
            (&b""[..], &b"ACGTACGT"[..]),
            (&b"AC"[..], &b"ACGTACGT"[..]),
        ] {
            assert!(blast(first, second, &config).is_empty());
            assert_eq!(blast_best(first, second, &config), None);
        }
    }

    // Confere o pior caso com sequências repetitivas: deduplicação e ordenação estável.
    #[test]
    fn handles_worst_case_repetitive_sequences() {
        let config = BlastConfig::new(2, 0, 4, SCORING).unwrap();
        let results = blast(b"AAAAA", b"AAAAA", &config);
        let summary: Vec<(i64, usize, usize, usize, usize)> = results
            .iter()
            .map(|local| {
                (
                    local.alignment.score,
                    local.first_range.start,
                    local.first_range.end,
                    local.second_range.start,
                    local.second_range.end,
                )
            })
            .collect();

        assert_eq!(
            summary,
            vec![
                (10, 0, 5, 0, 5),
                (8, 0, 4, 1, 5),
                (8, 1, 5, 0, 4),
                (6, 0, 3, 2, 5),
                (6, 2, 5, 0, 3),
                (4, 0, 2, 3, 5),
                (4, 3, 5, 0, 2),
            ]
        );
    }

    // Confere o desempate determinístico pelas posições iniciais nas duas sequências.
    #[test]
    fn breaks_score_ties_by_start_positions() {
        let config = BlastConfig::new(3, 0, 6, SCORING).unwrap();

        let by_first = blast(b"ACGXXTGC", b"TGCYYACG", &config);
        assert_eq!(by_first.len(), 2);
        assert_eq!(by_first[0].first_range, 0..3);
        assert_eq!(by_first[0].second_range, 5..8);
        assert_eq!(by_first[1].first_range, 5..8);
        assert_eq!(by_first[1].second_range, 0..3);

        let by_second = blast(b"ACG", b"ACGXXACG", &config);
        assert_eq!(by_second.len(), 2);
        assert_eq!(by_second[0].second_range, 0..3);
        assert_eq!(by_second[1].second_range, 5..8);
    }

    // Confere consistência com Smith-Waterman em alinhamentos locais sem lacunas.
    #[test]
    fn matches_smith_waterman_on_ungapped_local_alignments() {
        let config = BlastConfig::new(3, 1, 1, SCORING).unwrap();
        let cases: [(&[u8], &[u8]); 3] = [
            (b"TTACGCC", b"GACGT"),
            (b"XXACGTCGYY", b"ZZACGCCGWW"),
            (b"AAACCC", b"GGGCCC"),
        ];

        for (first, second) in cases {
            let expected = smith_waterman(first, second, &SCORING);
            let actual = blast_best(first, second, &config).unwrap();
            assert_eq!(actual, expected);
        }
    }
}
