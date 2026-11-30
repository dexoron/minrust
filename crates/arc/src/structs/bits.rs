//! Mirrors `arc.struct.Bits` — an unbounded bitset.
//!
//! Java shifts `long` by the raw index (`1L << index`), which the JVM masks to
//! the low 6 bits; every shift here is therefore written as `(index & 63)`.

/// An unbounded bitset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bits {
    bits: Vec<u64>,
}

impl Bits {
    pub fn new() -> Self {
        Bits { bits: vec![0] }
    }

    /// Creates a set large enough for indices `0..nbits`.
    ///
    /// Mirrors `checkCapacity(nbits >>> 6)`: the backing array grows to
    /// `word + 1` words (so `nbits == 0` still yields one word).
    pub fn with_capacity(nbits: usize) -> Self {
        let mut b = Bits { bits: vec![0] };
        b.check_capacity(nbits >> 6);
        b
    }

    fn check_capacity(&mut self, word: usize) {
        if word >= self.bits.len() {
            self.bits.resize(word + 1, 0);
        }
    }

    /// Copies the common length from `other` (Java `set(Bits)`).
    pub fn copy_from(&mut self, other: &Bits) {
        let length = self.bits.len().min(other.bits.len());
        self.bits[..length].copy_from_slice(&other.bits[..length]);
    }

    /// Whether the bit at `index` is set.
    pub fn get(&self, index: usize) -> bool {
        let word = index >> 6;
        word < self.bits.len() && (self.bits[word] & (1u64 << (index & 63))) != 0
    }

    /// Returns the bit at `index` and clears it.
    pub fn get_and_clear(&mut self, index: usize) -> bool {
        let word = index >> 6;
        if word >= self.bits.len() {
            return false;
        }
        let old = self.bits[word];
        self.bits[word] &= !(1u64 << (index & 63));
        self.bits[word] != old
    }

    /// Returns the bit at `index` and sets it.
    ///
    /// Note: the original returns `bits[word] == oldBits` (which is inverted);
    /// kept verbatim for behavioral fidelity.
    pub fn get_and_set(&mut self, index: usize) -> bool {
        let word = index >> 6;
        self.check_capacity(word);
        let old = self.bits[word];
        self.bits[word] |= 1u64 << (index & 63);
        self.bits[word] == old
    }

    pub fn set_value(&mut self, index: usize, value: bool) {
        if value {
            self.set(index);
        } else {
            self.clear(index);
        }
    }

    pub fn set(&mut self, index: usize) {
        let word = index >> 6;
        self.check_capacity(word);
        self.bits[word] |= 1u64 << (index & 63);
    }

    /// Sets every bit in `from..to`.
    pub fn set_range(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let start_word = from >> 6;
        let end_word = (to - 1) >> 6;
        self.check_capacity(end_word);

        let first_word_mask = u64::MAX << (from & 63);
        let last_word_mask = u64::MAX >> ((to.wrapping_neg()) & 63);

        if start_word == end_word {
            self.bits[start_word] |= first_word_mask & last_word_mask;
        } else {
            self.bits[start_word] |= first_word_mask;
            for word in self.bits.iter_mut().take(end_word).skip(start_word + 1) {
                *word = u64::MAX;
            }
            self.bits[end_word] |= last_word_mask;
        }
    }

    pub fn flip(&mut self, index: usize) {
        let word = index >> 6;
        self.check_capacity(word);
        self.bits[word] ^= 1u64 << (index & 63);
    }

    pub fn clear(&mut self, index: usize) {
        let word = index >> 6;
        if word >= self.bits.len() {
            return;
        }
        self.bits[word] &= !(1u64 << (index & 63));
    }

    /// Clears every bit (`clear()` with no args).
    pub fn clear_all(&mut self) {
        for word in &mut self.bits {
            *word = 0;
        }
    }

    /// The number of bits currently stored, not the highest set bit.
    pub fn num_bits(&self) -> usize {
        self.bits.len() << 6
    }

    /// Index of the highest set bit plus one, or 0 if empty.
    pub fn length(&self) -> usize {
        for (word, &w) in self.bits.iter().enumerate().rev() {
            if w != 0 {
                let bit = 63 - w.leading_zeros() as usize;
                return (word << 6) + bit + 1;
            }
        }
        0
    }

    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|&w| w == 0)
    }

    /// Index of the first set bit at or after `from_index`, or `-1`.
    pub fn next_set_bit(&self, from_index: usize) -> i32 {
        let mut word = from_index >> 6;
        if word >= self.bits.len() {
            return -1;
        }
        let mut at = self.bits[word] & (u64::MAX << (from_index & 63));
        if at != 0 {
            return ((word << 6) + at.trailing_zeros() as usize) as i32;
        }
        word += 1;
        while word < self.bits.len() {
            at = self.bits[word];
            if at != 0 {
                return ((word << 6) + at.trailing_zeros() as usize) as i32;
            }
            word += 1;
        }
        -1
    }

    /// Index of the first clear bit at or after `from_index`.
    pub fn next_clear_bit(&self, from_index: usize) -> i32 {
        let mut word = from_index >> 6;
        if word >= self.bits.len() {
            return (self.bits.len() << 6) as i32;
        }
        let mut at = !self.bits[word] & (u64::MAX << (from_index & 63));
        if at != 0 {
            return ((word << 6) + at.trailing_zeros() as usize) as i32;
        }
        word += 1;
        while word < self.bits.len() {
            at = !self.bits[word];
            if at != 0 {
                return ((word << 6) + at.trailing_zeros() as usize) as i32;
            }
            word += 1;
        }
        (self.bits.len() << 6) as i32
    }

    pub fn and(&mut self, other: &Bits) {
        let common = self.bits.len().min(other.bits.len());
        for i in 0..common {
            self.bits[i] &= other.bits[i];
        }
        for word in self.bits.iter_mut().skip(common) {
            *word = 0;
        }
    }

    pub fn and_not(&mut self, other: &Bits) {
        let n = self.bits.len().min(other.bits.len());
        for i in 0..n {
            self.bits[i] &= !other.bits[i];
        }
    }

    pub fn or(&mut self, other: &Bits) {
        let common = self.bits.len().min(other.bits.len());
        for i in 0..common {
            self.bits[i] |= other.bits[i];
        }
        if common < other.bits.len() {
            self.check_capacity(other.bits.len() - 1);
            self.bits[common..other.bits.len()].copy_from_slice(&other.bits[common..]);
        }
    }

    pub fn xor(&mut self, other: &Bits) {
        let common = self.bits.len().min(other.bits.len());
        for i in 0..common {
            self.bits[i] ^= other.bits[i];
        }
        if common < other.bits.len() {
            self.check_capacity(other.bits.len() - 1);
            self.bits[common..other.bits.len()].copy_from_slice(&other.bits[common..]);
        }
    }

    pub fn intersects(&self, other: &Bits) -> bool {
        let n = self.bits.len().min(other.bits.len());
        (0..n).any(|i| (self.bits[i] & other.bits[i]) != 0)
    }

    pub fn contains_all(&self, other: &Bits) -> bool {
        for i in self.bits.len()..other.bits.len() {
            if other.bits[i] != 0 {
                return false;
            }
        }
        let n = self.bits.len().min(other.bits.len());
        (0..n).all(|i| (self.bits[i] & other.bits[i]) == other.bits[i])
    }
}

impl Default for Bits {
    fn default() -> Self {
        Bits::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_clear_grows() {
        let mut b = Bits::new();
        assert!(!b.get(0));
        assert!(b.is_empty());
        b.set(3);
        assert!(b.get(3));
        assert_eq!(b.length(), 4);
        b.set(70);
        assert!(b.get(70));
        assert_eq!(b.num_bits(), 128);
        assert_eq!(b.next_set_bit(0), 3);
        assert_eq!(b.next_set_bit(4), 70);
        assert_eq!(b.next_set_bit(71), -1);
        assert_eq!(b.next_clear_bit(3), 4);
        b.clear(3);
        assert!(!b.get(3));
    }

    #[test]
    fn set_range_and_logic() {
        let mut b = Bits::new();
        b.set_range(2, 6);
        for i in 2..6 {
            assert!(b.get(i));
        }
        assert!(!b.get(1));
        assert!(!b.get(6));

        let mut c = Bits::new();
        c.set(3);
        c.set(100);
        assert!(b.intersects(&c));
        b.or(&c);
        assert!(b.get(100));
        assert!(b.contains_all(&c));

        b.and_not(&c);
        assert!(!b.get(100));
        assert!(!b.get(3)); // c also contained bit 3
        assert!(b.get(2) && b.get(4) && b.get(5));

        b.and(&c);
        assert_eq!(b.length(), 0);
        assert!(b.is_empty());
    }

    #[test]
    fn get_and_set_matches_java_quirk() {
        let mut b = Bits::new();
        // Java returns whether the word was unchanged (i.e. bit already set).
        assert!(!b.get_and_set(5));
        assert!(b.get_and_set(5));
        assert!(b.get_and_clear(5));
        assert!(!b.get_and_clear(5));
    }
}
