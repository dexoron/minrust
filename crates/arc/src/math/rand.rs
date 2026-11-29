//! Mirrors `arc.math.Rand`.
//!
//! Implements the xorshift128+ algorithm used by Arc/libGDX's `RandomXS128`.
//! Java is xorshift128+ with `long` (64-bit signed) state; we keep the same
//! bit patterns using `i64` and explicit logical shifts.

const NORM_DOUBLE: f64 = 1.0 / (1u64 << 53) as f64;
const NORM_FLOAT: f64 = 1.0 / (1u64 << 24) as f64;

fn logical_shr(x: i64, n: u32) -> i64 {
    ((x as u64) >> n) as i64
}

fn murmur_hash3(x: i64) -> i64 {
    let mut x = x as u64;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^= x >> 33;
    x as i64
}

/// Mirrors `arc.math.Rand`.
#[derive(Debug, Clone)]
pub struct Rand {
    /// The first half of the internal state.
    pub seed0: i64,
    /// The second half of the internal state.
    pub seed1: i64,
}

impl Default for Rand {
    fn default() -> Self {
        Rand::new()
    }
}

impl Rand {
    /// Creates a new RNG seeded with a value very likely to be distinct from
    /// any other invocation (mirrors `new Rand()`, which seeds from `new Random()`).
    pub fn new() -> Self {
        // Best effort entropy source available without extra dependencies.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0);
        let addr = &nanos as *const i64 as i64;
        let mut r = Rand { seed0: 0, seed1: 0 };
        r.set_seed(nanos ^ addr.rotate_left(17) ^ 0x2545_f491_4f6c_dd1d_i64);
        r
    }

    /// Creates a new RNG using a single `long` seed.
    pub fn from_seed(seed: i64) -> Self {
        let mut r = Rand { seed0: 0, seed1: 0 };
        r.set_seed(seed);
        r
    }

    /// Creates a new RNG using two `long` seeds.
    pub fn from_state(seed0: i64, seed1: i64) -> Self {
        Rand { seed0, seed1 }
    }

    /// Returns the next pseudo-random, uniformly distributed `long` value.
    pub fn next_long(&mut self) -> i64 {
        let mut s1 = self.seed0;
        let s0 = self.seed1;
        self.seed0 = s0;
        s1 ^= s1 << 23;
        self.seed1 = s1 ^ s0 ^ logical_shr(s1, 17) ^ logical_shr(s0, 26);
        self.seed1.wrapping_add(s0)
    }

    /// Returns the next pseudo-random `int` value.
    pub fn next_int(&mut self) -> i32 {
        self.next_long() as i32
    }

    /// Returns a pseudo-random `int` in `[0, n)`.
    pub fn next_int_bound(&mut self, n: i32) -> i32 {
        self.next_long_bound(n as i64) as i32
    }

    /// Returns a pseudo-random `long` in `[0, n)`.
    pub fn next_long_bound(&mut self, n: i64) -> i64 {
        assert!(n > 0, "n must be positive");
        loop {
            let bits = logical_shr(self.next_long(), 1); // non-negative
            let value = bits % n;
            if bits - value + (n - 1) >= 0 {
                return value;
            }
        }
    }

    /// Returns a pseudo-random `double` in `[0.0, 1.0)`.
    pub fn next_double(&mut self) -> f64 {
        (logical_shr(self.next_long(), 11) as f64) * NORM_DOUBLE
    }

    /// Returns a pseudo-random `float` in `[0.0, 1.0)`.
    pub fn next_float(&mut self) -> f32 {
        ((logical_shr(self.next_long(), 40) as f64) * NORM_FLOAT) as f32
    }

    /// Returns a pseudo-random boolean.
    pub fn next_bool(&mut self) -> bool {
        (self.next_long() & 1) != 0
    }

    /// Fills a byte slice with random bytes.
    pub fn next_bytes(&mut self, bytes: &mut [u8]) {
        let mut i = bytes.len();
        while i != 0 {
            let n = if i < 8 { i } else { 8 };
            let mut bits = self.next_long();
            let mut n = n;
            while n != 0 {
                n -= 1;
                i -= 1;
                bytes[i] = bits as u8;
                bits >>= 8;
            }
        }
    }

    /// Returns whether `next_double() < chance`.
    pub fn chance(&mut self, chance: f64) -> bool {
        self.next_double() < chance
    }

    /// `next_float() * amount * 2 - amount`.
    pub fn range_float(&mut self, amount: f32) -> f32 {
        self.next_float() * amount * 2.0 - amount
    }

    /// `next_float() * max`.
    pub fn random(&mut self, max: f32) -> f32 {
        self.next_float() * max
    }

    /// Inclusive random int in `[0, max]`.
    pub fn random_int(&mut self, max: i32) -> i32 {
        self.next_int_bound(max + 1)
    }

    /// Random float in `[min, max)`.
    pub fn random_range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_float()
    }

    /// Random int in `[-amount, amount]`.
    pub fn range_int(&mut self, amount: i32) -> i32 {
        self.next_int_bound(amount * 2 + 1) - amount
    }

    /// Inclusive random int in `[min, max]`.
    pub fn random_int_range(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        min + self.next_int_bound(max - min + 1)
    }

    /// Sets the internal state.
    pub fn set_state(&mut self, seed0: i64, seed1: i64) {
        self.seed0 = seed0;
        self.seed1 = seed1;
    }

    /// Returns one of the internal seeds.
    pub fn get_state(&self, seed: i32) -> i64 {
        if seed == 0 {
            self.seed0
        } else {
            self.seed1
        }
    }

    /// Sets the internal seed from a single `long`.
    pub fn set_seed(&mut self, seed: i64) {
        let seed = if seed == 0 { i64::MIN } else { seed };
        let seed0 = murmur_hash3(seed);
        self.set_state(seed0, murmur_hash3(seed0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_same_seed() {
        let mut a = Rand::from_seed(123456789);
        let mut b = Rand::from_seed(123456789);
        for _ in 0..1000 {
            assert_eq!(a.next_long(), b.next_long());
        }
    }

    #[test]
    fn float_range_bounds() {
        let mut r = Rand::from_seed(42);
        for _ in 0..10_000 {
            let f = r.next_float();
            assert!((0.0..1.0).contains(&f));
            let d = r.next_double();
            assert!((0.0..1.0).contains(&d));
        }
    }

    #[test]
    fn bound_within_range() {
        let mut r = Rand::from_seed(7);
        for _ in 0..10_000 {
            let v = r.next_int_bound(10);
            assert!((0..10).contains(&v));
        }
    }
}
