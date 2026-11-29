//! Mirrors `arc.struct.IntSet` (unordered set of primitive `int` values).

use std::collections::HashSet;

/// An unordered set of integers. Wraps [`HashSet<i32>`].
#[derive(Clone, Debug, Default)]
pub struct IntSet {
    set: HashSet<i32>,
}

impl IntSet {
    pub fn new() -> Self {
        IntSet { set: HashSet::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        IntSet { set: HashSet::with_capacity(capacity) }
    }

    pub fn add(&mut self, value: i32) -> bool {
        self.set.insert(value)
    }

    pub fn add_all(&mut self, items: impl IntoIterator<Item = i32>) -> &mut Self {
        for item in items {
            self.set.insert(item);
        }
        self
    }

    pub fn remove(&mut self, value: i32) -> bool {
        self.set.remove(&value)
    }

    pub fn contains(&self, value: i32) -> bool {
        self.set.contains(&value)
    }

    pub fn clear(&mut self) {
        self.set.clear();
    }

    pub fn size(&self) -> usize {
        self.set.len()
    }

    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    pub fn each(&self, mut cons: impl FnMut(i32)) {
        for x in &self.set {
            cons(*x);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.set.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut s = IntSet::new();
        assert!(s.add(1));
        assert!(!s.add(1));
        assert!(s.contains(1));
        assert_eq!(s.size(), 1);
        assert!(s.remove(1));
        assert!(s.is_empty());
    }
}
