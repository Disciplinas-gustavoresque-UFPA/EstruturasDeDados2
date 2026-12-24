use std::f64::consts::LN_2;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BloomFilterCustomMergeError {
    IncompatibleSizes,
    IncompatibleHashNumber,
    IncompatibleHashProxy,
}

#[derive(Debug)]
pub struct BloomFilterCustom {
    bits: Vec<u64>,
    num_bits: usize,
    num_hashes: u32,
    /// Passes on the string to a custom hasher, like a multiplexer.
    /// Passes 0 to (num_hashes-1) as argument in each call.
    hash_proxy: fn(u32, &str) -> u64,
}

impl BloomFilterCustom {
    pub fn new(num_bits: usize, num_hashes: u32, hash_proxy: fn(u32, &str) -> u64) -> Self {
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

    /// Merges another bloom filter into this.
    /// Returns an error if the two filters have incompatible configurations.
    pub fn merge(&mut self, other: &Self) -> Result<(), BloomFilterCustomMergeError> {
        if self.num_bits != other.num_bits {
            return Err(BloomFilterCustomMergeError::IncompatibleSizes);
        }
        if self.num_hashes != other.num_hashes {
            return Err(BloomFilterCustomMergeError::IncompatibleHashNumber);
        }
        if !std::ptr::fn_addr_eq(self.hash_proxy, other.hash_proxy) {
            return Err(BloomFilterCustomMergeError::IncompatibleHashProxy);
        }

        for (dst, src) in self.bits.iter_mut().zip(&other.bits) {
            *dst |= *src;
        }
        Ok(())
    }

    /// Returns a new Bloom Filter being the union of this one and another one.
    pub fn union(&self, other: &Self) -> Result<Self, BloomFilterCustomMergeError> {
        let mut merged = Self {
            bits: self.bits.clone(),
            num_bits: self.num_bits,
            num_hashes: self.num_hashes,
            hash_proxy: self.hash_proxy,
        };
        merged.merge(other)?;
        Ok(merged)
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

    const SAMPLE_ITEMS: &[&str] = &["", "foo", "bar", "ronaldo"];

    /// Deterministic hash multiplexer for tests.
    fn test_hash_proxy(hash_id: u32, item: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        hash_id.hash(&mut hasher);
        item.hash(&mut hasher);
        hasher.finish()
    }

    /// Ditto, but different.
    fn other_hash_proxy(hash_id: u32, item: &str) -> u64 {
        test_hash_proxy(hash_id.wrapping_add(1), item)
    }

    #[test]
    fn empty_filter_contains_nothing() {
        let bf = BloomFilterCustom::new(128, 3, test_hash_proxy);
        assert!(!bf.contains(""));
        assert!(!bf.contains("foo"));
        assert!(!bf.contains("bar"));
    }

    #[test]
    fn insert() {
        let mut bf = BloomFilterCustom::new(1024, 4, test_hash_proxy);
        for &item in SAMPLE_ITEMS {
            bf.insert(item);
        }
        for &item in SAMPLE_ITEMS {
            assert!(bf.contains(item), "expected filter to contain {item:?}");
        }
        // Further inserts of the same thing shouldn't change the bitmap state.
        let snapshot = bf.bits.clone();
        bf.insert(SAMPLE_ITEMS[0]);
        assert_eq!(bf.bits, snapshot);
    }

    #[test]
    fn clear() {
        let mut bf = BloomFilterCustom::new(512, 3, test_hash_proxy);
        for &item in SAMPLE_ITEMS {
            bf.insert(item);
        }
        for &item in SAMPLE_ITEMS {
            assert!(bf.contains(item));
        }
        bf.clear();
        assert!(bf.bits.iter().all(|&word| word == 0));
        for &item in SAMPLE_ITEMS {
            assert!(!bf.contains(item));
        }
    }

    #[test]
    fn single_bit_filter_saturates_after_one_insert() {
        let mut bf = BloomFilterCustom::new(1, 3, test_hash_proxy);
        assert!(!bf.contains(SAMPLE_ITEMS[0]));
        bf.insert(SAMPLE_ITEMS[0]);
        // With only 1 bit set, every item maps to the same bit.
        assert!(bf.contains(SAMPLE_ITEMS[1]));
        assert!(bf.contains("whatever lol"));
        assert_eq!(bf.bits[0], 1);
    }

    #[test]
    fn with_capacity_calculates_optimal_parameters() {
        let bf = BloomFilterCustom::with_capacity(10_000, 0.01, test_hash_proxy);
        // m = ceil(-(10000 * ln(0.01)) / (ln(2)^2)) = 95851
        // k = round((95851 / 10000) * ln(2)) = 7
        assert_eq!(bf.num_bits(), 95_851);
        assert_eq!(bf.num_hashes(), 7);
        assert_eq!(bf.bits.len(), 95_851usize.div_ceil(64));
    }

    #[test]
    #[should_panic(expected = "num_bits must be greater than 0")]
    fn new_panics_on_zero_bits() {
        BloomFilterCustom::new(0, 3, test_hash_proxy);
    }

    #[test]
    #[should_panic(expected = "num_hashes must be greater than 0")]
    fn new_panics_on_zero_hashes() {
        BloomFilterCustom::new(64, 0, test_hash_proxy);
    }

    #[test]
    #[should_panic(expected = "expected_items must be greater than 0")]
    fn with_capacity_panics_on_zero_items() {
        BloomFilterCustom::with_capacity(0, 0.01, test_hash_proxy);
    }

    #[test]
    #[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
    fn with_capacity_panics_on_zero_false_positive_rate() {
        BloomFilterCustom::with_capacity(100, 0.0, test_hash_proxy);
    }

    #[test]
    #[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
    fn with_capacity_panics_on_one_false_positive_rate() {
        BloomFilterCustom::with_capacity(100, 1.0, test_hash_proxy);
    }

    #[test]
    #[should_panic(expected = "false_positive_rate must be between 0.0 and 1.0")]
    fn with_capacity_panics_on_nan_false_positive_rate() {
        BloomFilterCustom::with_capacity(100, f64::NAN, test_hash_proxy);
    }

    #[test]
    fn merge_combines_elements_in_place() {
        let mut a = BloomFilterCustom::new(256, 3, test_hash_proxy);
        let mut b = BloomFilterCustom::new(256, 3, test_hash_proxy);
        let mid = SAMPLE_ITEMS.len() / 2;
        let (items_a, items_b) = SAMPLE_ITEMS.split_at(mid);
        for &item in items_a {
            a.insert(item);
        }
        for &item in items_b {
            b.insert(item);
        }
        assert_eq!(a.merge(&b), Ok(()));
        for &item in SAMPLE_ITEMS {
            assert!(
                a.contains(item),
                "expected merged filter to contain {item:?}"
            );
        }
        // `b` should remain unchanged.
        for &item in items_b {
            assert!(b.contains(item));
        }
        for &item in items_a {
            assert!(!b.contains(item));
        }
    }

    #[test]
    fn merge_with_empty_filter_is_a_noop() {
        let mut a = BloomFilterCustom::new(128, 3, test_hash_proxy);
        let empty = BloomFilterCustom::new(128, 3, test_hash_proxy);
        a.insert("rust");
        let before = a.bits.clone();
        assert_eq!(a.merge(&empty), Ok(()));
        assert_eq!(a.bits, before);
    }

    #[test]
    fn union_returns_new_filter_without_mutating_inputs() {
        let mut a = BloomFilterCustom::new(256, 3, test_hash_proxy);
        let mut b = BloomFilterCustom::new(256, 3, test_hash_proxy);
        a.insert("alpha");
        b.insert("beta");
        let combined = a.union(&b).expect("compatible filters should union");
        assert!(combined.contains("alpha"));
        assert!(combined.contains("beta"));
        // Neither input filter should be modified
        assert!(a.contains("alpha"));
        assert!(!a.contains("beta"));
        assert!(b.contains("beta"));
        assert!(!b.contains("alpha"));
    }

    #[test]
    fn merge_and_union_reject_incompatible_sizes() {
        let mut a = BloomFilterCustom::new(128, 3, test_hash_proxy);
        let b = BloomFilterCustom::new(256, 3, test_hash_proxy);
        a.insert("rust");
        let before = a.bits.clone();
        assert_eq!(
            a.merge(&b),
            Err(BloomFilterCustomMergeError::IncompatibleSizes)
        );
        assert_eq!(
            a.union(&b).unwrap_err(),
            BloomFilterCustomMergeError::IncompatibleSizes
        );
        assert_eq!(a.bits, before);
    }

    #[test]
    fn merge_and_union_reject_incompatible_hash_number() {
        let mut a = BloomFilterCustom::new(128, 3, test_hash_proxy);
        let b = BloomFilterCustom::new(128, 5, test_hash_proxy);
        a.insert(SAMPLE_ITEMS[0]);
        let before = a.bits.clone();
        assert_eq!(
            a.merge(&b),
            Err(BloomFilterCustomMergeError::IncompatibleHashNumber)
        );
        assert_eq!(
            a.union(&b).unwrap_err(),
            BloomFilterCustomMergeError::IncompatibleHashNumber
        );
        assert_eq!(a.bits, before);
    }

    #[test]
    fn merge_and_union_reject_incompatible_hash_proxy() {
        let mut a = BloomFilterCustom::new(128, 3, test_hash_proxy);
        let b = BloomFilterCustom::new(128, 3, other_hash_proxy);
        a.insert(SAMPLE_ITEMS[0]);
        let before = a.bits.clone();
        assert_eq!(
            a.merge(&b),
            Err(BloomFilterCustomMergeError::IncompatibleHashProxy)
        );
        assert_eq!(
            a.union(&b).unwrap_err(),
            BloomFilterCustomMergeError::IncompatibleHashProxy
        );
        assert_eq!(a.bits, before);
    }
}
