//! Mirrors `arc.struct.IntMap` (unordered map with primitive `int` keys).

use std::collections::HashMap;

/// An unordered map with integer keys. Wraps [`HashMap`] keyed by `i32`.
#[derive(Clone, Debug, Default)]
pub struct IntMap<V> {
    map: HashMap<i32, V>,
}

impl<V> IntMap<V> {
    pub fn new() -> Self {
        IntMap { map: HashMap::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        IntMap { map: HashMap::with_capacity(capacity) }
    }

    pub fn put(&mut self, key: i32, value: V) -> &mut Self {
        self.map.insert(key, value);
        self
    }

    pub fn get(&self, key: i32) -> Option<&V> {
        self.map.get(&key)
    }

    pub fn get_mut(&mut self, key: i32) -> Option<&mut V> {
        self.map.get_mut(&key)
    }

    /// Returns the value, inserting `default` if absent.
    pub fn get_or(&mut self, key: i32, default: V) -> &mut V {
        self.map.entry(key).or_insert(default)
    }

    /// Returns the value, inserting the result of `supplier` if absent.
    pub fn get_or_else(&mut self, key: i32, supplier: impl FnOnce() -> V) -> &mut V {
        self.map.entry(key).or_insert_with(supplier)
    }

    pub fn contains_key(&self, key: i32) -> bool {
        self.map.contains_key(&key)
    }

    pub fn remove(&mut self, key: i32) -> Option<V> {
        self.map.remove(&key)
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn size(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn each(&self, mut cons: impl FnMut(i32, &V)) {
        for (k, v) in &self.map {
            cons(*k, v);
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = i32> + '_ {
        self.map.keys().copied()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.map.values()
    }

    pub fn entries(&self) -> impl Iterator<Item = (i32, &V)> {
        self.map.iter().map(|(k, v)| (*k, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let mut m = IntMap::new();
        m.put(3, "x");
        m.get_or(4, "y");
        assert_eq!(m.get(3), Some(&"x"));
        assert_eq!(m.size(), 2);
        assert_eq!(m.remove(3), Some("x"));
        assert!(!m.contains_key(3));
    }
}
