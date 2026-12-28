#[allow(clippy::module_inception)]
pub mod bloom_filter;
pub mod bloom_filter_custom;
// For shorter namescope.
pub use bloom_filter::BloomFilter;
pub use bloom_filter_custom::BloomFilterCustom;
