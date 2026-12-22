mod fenwick_tree;
mod segment_tree;

pub use fenwick_tree::FenwickTree;
mod generic_fenwick_tree;
mod red_black_tree;

pub use generic_fenwick_tree::GenericFenwickTree;
pub use red_black_tree::RedBlackTree;
pub use segment_tree::SegmentTree;

pub mod b_tree;
pub mod lazy_segment_tree;
pub use lazy_segment_tree::LazySegmentTree;
