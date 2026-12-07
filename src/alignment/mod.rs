mod needleman_wunsch;

pub use needleman_wunsch::needleman_wunsch_score;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]

pub struct Scoring {
    pub match_score: i32,
    pub mismatch_score: i32,
    pub gap_score: i32,
}
