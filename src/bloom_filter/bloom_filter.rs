use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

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
	#[should_panic(expected = "must have room for 1 bit or more")]
	fn new_panics_on_zero_bits() {
		BloomFilter::new(0, 3, test_hash_proxy);
	}

	#[test]
	#[should_panic(expected = "must expect at least 1 hash")]
	fn new_panics_on_zero_hashes() {
		BloomFilter::new(64, 0, test_hash_proxy);
	}
}

