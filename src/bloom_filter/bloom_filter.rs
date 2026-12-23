use std::f64::consts::LN_2;

pub struct BloomFilter {
	bits: Vec<u64>,
	num_bits: usize,
	num_hashes: u32,
	/// Passes on the string to a custom hasher, like a multiplexer.
	/// Passes 0 to (num_hashes-1) as argument in each call.
	hash_proxy: fn(u32, &str) -> u64,
}

impl BloomFilter {
	pub fn new(
		num_bits: usize,
		num_hashes: u32,
		hash_proxy: fn(u32, &str) -> u64,
	) -> Self {
		assert!(num_bits > 0, "num_bits must be greater than 0");
		assert!(num_hashes > 0, "num_hashes must be greater than 0");
		let num_words = num_bits.div_ceil(64);
		Self {
			bits: vec![0; num_words],
			num_bits,
			num_hashes,
			hash_proxy,
		}
	}

	/// Creates a Bloom Filter with optimal size and hashes for the given `expected_items` and target `false_positive_rate`.
	pub fn with_capacity(
		expected_items: usize,
		false_positive_rate: f64,
		hash_proxy: fn(u32, &str) -> u64,
	) -> Self {
		assert!(expected_items > 0, "expected_items must be greater than 0");
		assert!(
			false_positive_rate > 0.0 && false_positive_rate < 1.0,
			"false_positive_rate must be between 0.0 and 1.0 (exclusive)"
		);
		let n = expected_items as f64;
		let ln_p = false_positive_rate.ln();
		// Optimal number of bits: m = -(n * ln(p)) / (ln(2)^2)
		let num_bits = (-(n * ln_p) / (LN_2 * LN_2)).ceil().max(1.0) as usize;
		// Optimal number of hash functions: k = (m / n) * ln(2)
		let num_hashes = ((num_bits as f64 / n) * LN_2).round().max(1.0) as u32;
		Self::new(num_bits, num_hashes, hash_proxy)
	}

	pub fn num_bits(&self) -> usize {
		self.num_bits
	}

	pub fn num_hashes(&self) -> u32 {
		self.num_hashes
	}

	/// Inserts an item by setting the bit for each hash index in `0..num_hashes`.
	pub fn insert(&mut self, item: &str) {
		for i in 0..self.num_hashes {
			let (word_idx, mask) = self.bit_location(i, item);
			self.bits[word_idx] |= mask;
		}
	}

	/// Returns `false` if the item is definitely not present.
	/// Returns `true` if the item is probably present (subject to false positives).
	pub fn contains(&self, item: &str) -> bool {
		for i in 0..self.num_hashes {
			let (word_idx, mask) = self.bit_location(i, item);
			if self.bits[word_idx] & mask == 0 {
				return false;
			}
		}
		true
	}

	/// Resets all bits in the filter back to 0.
	pub fn clear(&mut self) {
		self.bits.fill(0);
	}

	#[inline]
	fn bit_location(&self, hash_id: u32, item: &str) -> (usize, u64) {
		let hash = (self.hash_proxy)(hash_id, item);
		let bit_idx = (hash % self.num_bits as u64) as usize;
		let word_idx = bit_idx / 64;
		let mask = 1u64 << (bit_idx % 64);
		(word_idx, mask)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::hash_map::DefaultHasher;
	use std::hash::{Hash, Hasher};

	/// Deterministic hash multiplexer for tests.
	fn test_hash_proxy(hash_id: u32, item: &str) -> u64 {
		let mut hasher = DefaultHasher::new();
		hash_id.hash(&mut hasher);
		item.hash(&mut hasher);
		hasher.finish()
	}

	#[test]
	fn empty_filter_contains_nothing() {
		let bf = BloomFilter::new(128, 3, test_hash_proxy);
		assert!(!bf.contains(""));
		assert!(!bf.contains("foo"));
		assert!(!bf.contains("bar"));
	}

	#[test]
	fn insert() {
		let mut bf = BloomFilter::new(1024, 4, test_hash_proxy);
		let items = [
			"",
			"foo",
			"bar",
			"ronaldo",
			"rs".repeat(200).leak()
		];
		for &item in &items { bf.insert(item); }
		for &item in &items {
			assert!(bf.contains(item), "expected filter to contain {item:?}");
		}
		// Further inserts of the same thing shouldn't change the bitmap state.
		let snapshot = bf.bits.clone();
		bf.insert("foo");
		assert_eq!(bf.bits, snapshot);
	}

	#[test]
	fn clear() {
		let mut bf = BloomFilter::new(512, 3, test_hash_proxy);
		let items = ["foo", "bar"];
		for &item in &items { bf.insert(item); }
		for &item in &items { assert!(bf.contains(item)); }
		bf.clear();
		assert!(bf.bits.iter().all(|&word| word == 0));
		for &item in &items { assert!(!bf.contains(item)); }
	}

	#[test]
	fn single_bit_filter_saturates_after_one_insert() {
		let mut bf = BloomFilter::new(1, 3, test_hash_proxy);
		assert!(!bf.contains("foo"));
		bf.insert("foo");
		// With only 1 bit set, every item maps to the same bit.
		assert!(bf.contains("bar"));
		assert!(bf.contains("whatever lol"));
		assert_eq!(bf.bits[0], 1);
	}

	#[test]
	fn with_capacity_calculates_optimal_parameters() {
		let bf = BloomFilter::with_capacity(10_000, 0.01, test_hash_proxy);
		// m = ceil(-(10000 * ln(0.01)) / (ln(2)^2)) = 95851
		// k = round((95851 / 10000) * ln(2)) = 7
		assert_eq!(bf.num_bits(), 95_851);
		assert_eq!(bf.num_hashes(), 7);
		assert_eq!(bf.bits.len(), 95_851usize.div_ceil(64));
	}

	#[test]
	#[should_panic(expected = "num_bits must be greater than 0")]
	fn new_panics_on_zero_bits() {
		BloomFilter::new(0, 3, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "num_hashes must be greater than 0")]
	fn new_panics_on_zero_hashes() {
		BloomFilter::new(64, 0, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "expected_items must be greater than 0")]
	fn with_capacity_panics_on_zero_items() {
		BloomFilter::with_capacity(0, 0.01, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
	fn with_capacity_panics_on_zero_false_positive_rate() {
		BloomFilter::with_capacity(100, 0.0, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
	fn with_capacity_panics_on_one_false_positive_rate() {
		BloomFilter::with_capacity(100, 1.0, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
	fn with_capacity_panics_on_nan_false_positive_rate() {
		BloomFilter::with_capacity(100, f64::NAN, test_hash_proxy);
	}
}

