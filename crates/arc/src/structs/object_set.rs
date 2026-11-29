//! Mirrors `arc.struct.ObjectSet` (unordered set with object elements).

use std::collections::HashSet;
use std::hash::Hash;

/// An unordered set of objects. Wraps [`HashSet`].
#[derive(Clone, Debug, Default)]
pub struct ObjectSet<T> {
    set: HashSet<T>,
}

impl<T: Eq + Hash> ObjectSet<T> {
    pub fn new() -> Self {
        ObjectSet { set: HashSet::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        ObjectSet { set: HashSet::with_capacity(capacity) }
    }

    pub fn with(items: impl IntoIterator<Item = T>) -> Self {
        ObjectSet { set: items.into_iter().collect() }
    }

    /// Adds a value; returns true if it was not already present.
    pub fn add(&mut self, value: T) -> bool {
        self.set.insert(value)
    }

    pub fn add_all(&mut self, items: impl IntoIterator<Item = T>) -> &mut Self {
        for item in items {
            self.set.insert(item);
        }
        self
    }

    /// Adds a value if not already present; returns whether it was added.
    pub fn add_unique(&mut self, value: T) -> bool {
        self.set.insert(value)
    }

    pub fn remove(&mut self, value: &T) -> bool {
        self.set.remove(value)
    }

    pub fn contains(&self, value: &T) -> bool {
        self.set.contains(value)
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

    pub fn each(&self, mut cons: impl FnMut(&T)) {
        for x in &self.set {
            cons(x);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.set.iter()
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.set.iter().cloned().collect()
    }

    pub fn into_inner(self) -> HashSet<T> {
        self.set
    }
}

impl<T: Eq + Hash> FromIterator<T> for ObjectSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        ObjectSet { set: iter.into_iter().collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_contains_remove() {
        let mut s = ObjectSet::new();
        assert!(s.add(1));
        assert!(!s.add(1));
        assert!(s.contains(&1));
        assert_eq!(s.size(), 1);
        assert!(s.remove(&1));
        assert!(s.is_empty());
    }
}
