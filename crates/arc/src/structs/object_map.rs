//! Mirrors `arc.struct.ObjectMap` (unordered map with object keys).

use std::collections::HashMap;
use std::hash::Hash;

/// An unordered map with object keys. Wraps [`HashMap`].
#[derive(Clone, Debug, Default)]
pub struct ObjectMap<K, V> {
    map: HashMap<K, V>,
}

impl<K: Eq + Hash, V> ObjectMap<K, V> {
    pub fn new() -> Self {
        ObjectMap { map: HashMap::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        ObjectMap { map: HashMap::with_capacity(capacity) }
    }

    pub fn put(&mut self, key: K, value: V) -> &mut Self {
        self.map.insert(key, value);
        self
    }

    pub fn put_all(&mut self, other: ObjectMap<K, V>) -> &mut Self
    where
        V: Clone,
    {
        for (k, v) in other.map {
            self.map.insert(k, v);
        }
        self
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.map.get_mut(key)
    }

    /// Returns the value, inserting `default` if absent (mirrors `get(key, defaultValue)`).
    pub fn get_or(&mut self, key: K, default: V) -> &mut V {
        self.map.entry(key).or_insert(default)
    }

    /// Returns the value, inserting the result of `supplier` if absent (mirrors `get(key, Prov)`).
    pub fn get_or_else(&mut self, key: K, supplier: impl FnOnce() -> V) -> &mut V {
        self.map.entry(key).or_insert_with(supplier)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.map.remove(key)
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

    pub fn each(&self, mut cons: impl FnMut(&K, &V)) {
        for (k, v) in &self.map {
            cons(k, v);
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.map.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.map.values()
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.map.values_mut()
    }

    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.map.iter()
    }

    pub fn into_inner(self) -> HashMap<K, V> {
        self.map
    }
}

impl<K: Eq + Hash, V> FromIterator<(K, V)> for ObjectMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        ObjectMap { map: iter.into_iter().collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_remove() {
        let mut m = ObjectMap::new();
        m.put("a", 1).put("b", 2);
        assert_eq!(m.get(&"a"), Some(&1));
        assert_eq!(m.size(), 2);
        assert_eq!(m.remove(&"a"), Some(1));
        assert!(!m.contains_key(&"a"));
    }

    #[test]
    fn get_or_else() {
        let mut m: ObjectMap<&str, Vec<i32>> = ObjectMap::new();
        m.get_or_else("x", Vec::new).push(5);
        assert_eq!(m.get(&"x"), Some(&vec![5]));
    }
}
