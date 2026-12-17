//! Seeded random numbers. Same seed, same sequence.
//! Not cryptographically secure.

/// A seeded random number generator.
pub struct Rng {
	seed: u64,
	i: u64,
}

impl Rng {
	/// Creates a generator for `seed`.
	pub fn new(seed: u64) -> Self {
		Rng { seed, i: 0 }
	}

	/// Returns the next random float in `[0, 1)`.
	pub fn random(&mut self) -> f64 {
		let x = splitmix64(self.seed, self.i);
		self.i += 1;
		(x >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
	}
}

/// SplitMix64: hashes `(seed, i)` into 64 random bits.
fn splitmix64(seed: u64, i: u64) -> u64 {
	let mut x = seed.wrapping_add((i.wrapping_add(1)).wrapping_mul(0x9E3779B97F4A7C15));
	x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
	x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
	x ^ (x >> 31)
}