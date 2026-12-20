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

/// Example hash proxy that seeds `DefaultHasher` with `hash_id`.
fn seeded_hash(hash_id: u32, item: &str) -> u64 {
	let mut hasher = DefaultHasher::new();
	hash_id.hash(&mut hasher);
	item.hash(&mut hasher);
	hasher.finish()
}

/// Just a quick test :)
fn main() {
	let mut bf = BloomFilter::new(1024, 3, seeded_hash);
	let strings = [
		"seruna",
		"falling blossom emotion"
	];
	for string in &strings {
		println!("[{}]: {}", string, bf.contains(string));
		println!("Inserting [{}]", string);
		bf.insert(string);
		println!("[{}]: {}", string, bf.contains(string));
	}
}

