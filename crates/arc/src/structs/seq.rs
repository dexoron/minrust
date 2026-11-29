//! Mirrors `arc.struct.Seq` (a resizable ordered/unordered array of objects).
//!
//! Java's `Seq` is filled with `null` in the unused tail and can hold `null`
//! elements; this port uses a plain `Vec<T>` and returns `Option` where the
//! original could return `null`.
//!
//! The `ordered` flag is preserved: when `false`, `remove` swaps the last
//! element into the hole instead of shifting, exactly like the original.

use std::fmt;

/// A resizable, ordered or unordered array of objects.
#[derive(Clone, Debug, Default)]
pub struct Seq<T> {
    pub items: Vec<T>,
    pub ordered: bool,
}

impl<T> Seq<T> {
    /// Creates an ordered array with a capacity of 16.
    pub fn new() -> Self {
        Seq { items: Vec::with_capacity(16), ordered: true }
    }

    /// Creates an ordered array with the specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Seq { items: Vec::with_capacity(capacity), ordered: true }
    }

    /// Creates an ordered/unordered array with the specified capacity.
    pub fn ordered(ordered: bool, capacity: usize) -> Self {
        Seq { items: Vec::with_capacity(capacity), ordered }
    }

    pub fn from_vec(items: Vec<T>) -> Self {
        Seq { ordered: true, items }
    }

    pub fn size(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn any(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn clear(&mut self) -> &mut Self {
        self.items.clear();
        self
    }

    pub fn add(&mut self, value: T) -> &mut Self {
        self.items.push(value);
        self
    }

    pub fn add_all(&mut self, other: &Seq<T>) -> &mut Self
    where
        T: Clone,
    {
        self.items.extend_from_slice(&other.items);
        self
    }

    pub fn add_all_vec(&mut self, other: Vec<T>) -> &mut Self {
        self.items.extend(other);
        self
    }

    pub fn get(&self, index: usize) -> &T {
        &self.items[index]
    }

    pub fn get_mut(&mut self, index: usize) -> &mut T {
        &mut self.items[index]
    }

    pub fn get_opt(&self, index: usize) -> Option<&T> {
        self.items.get(index)
    }

    pub fn set(&mut self, index: usize, value: T) {
        self.items[index] = value;
    }

    pub fn insert(&mut self, index: usize, value: T) {
        self.items.insert(index, value);
    }

    pub fn swap(&mut self, first: usize, second: usize) {
        self.items.swap(first, second);
    }

    /// Removes and returns the item at the specified index.
    pub fn remove(&mut self, index: usize) -> T {
        if self.ordered {
            self.items.remove(index)
        } else {
            let last = self.items.len() - 1;
            self.items.swap(index, last);
            self.items.pop().unwrap()
        }
    }

    /// Removes the first occurrence of a value.
    pub fn remove_value(&mut self, value: &T) -> bool
    where
        T: PartialEq,
    {
        if let Some(i) = self.items.iter().position(|x| x == value) {
            self.remove(i);
            true
        } else {
            false
        }
    }

    /// Removes a single value by predicate.
    pub fn remove_if(&mut self, mut pred: impl FnMut(&T) -> bool) -> bool {
        if let Some(i) = self.items.iter().position(|x| pred(x)) {
            self.remove(i);
            true
        } else {
            false
        }
    }

    pub fn remove_all(&mut self, mut pred: impl FnMut(&T) -> bool) -> &mut Self {
        self.items.retain(|x| !pred(x));
        self
    }

    pub fn retain_all(&mut self, mut pred: impl FnMut(&T) -> bool) -> &mut Self {
        self.items.retain(|x| pred(x));
        self
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn first(&self) -> Option<&T> {
        self.items.first()
    }

    pub fn find(&self, mut pred: impl FnMut(&T) -> bool) -> Option<&T> {
        self.items.iter().find(|x| pred(x))
    }

    pub fn index_of(&self, value: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.items.iter().position(|x| x == value)
    }

    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.items.contains(value)
    }

    pub fn all_match(&self, mut pred: impl FnMut(&T) -> bool) -> bool {
        self.items.iter().all(|x| pred(x))
    }

    pub fn count(&self, mut pred: impl FnMut(&T) -> bool) -> usize {
        self.items.iter().filter(|x| pred(x)).count()
    }

    pub fn each(&self, mut consumer: impl FnMut(&T)) {
        for x in &self.items {
            consumer(x);
        }
    }

    pub fn reverse(&mut self) -> &mut Self {
        self.items.reverse();
        self
    }

    pub fn truncate(&mut self, new_size: usize) {
        self.items.truncate(new_size);
    }

    pub fn set_size(&mut self, new_size: usize)
    where
        T: Default,
    {
        self.items.resize_with(new_size, T::default);
    }

    pub fn ensure_capacity(&mut self, additional: usize) {
        self.items.reserve(additional);
    }

    pub fn shrink(&mut self) {
        self.items.shrink_to_fit();
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }

    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.items
    }

    pub fn into_vec(self) -> Vec<T> {
        self.items
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.items.clone()
    }

    /// Returns a random item by index, or `None` if the array is empty.
    pub fn random_item(&self, rand: &mut crate::math::rand::Rand) -> Option<&T> {
        if self.items.is_empty() {
            return None;
        }
        Some(&self.items[rand.random_int(self.items.len() as i32 - 1) as usize])
    }

    pub fn sort(&mut self)
    where
        T: Ord,
    {
        self.items.sort();
    }

    pub fn sort_by<F: FnMut(&T, &T) -> std::cmp::Ordering>(&mut self, f: F) {
        self.items.sort_by(f);
    }

    pub fn sort_by_key<K: Ord, F: FnMut(&T) -> K>(&mut self, f: F) {
        self.items.sort_by_key(f);
    }
}

impl<T> FromIterator<T> for Seq<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Seq { items: iter.into_iter().collect(), ordered: true }
    }
}

impl<T> IntoIterator for Seq<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Seq<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T: fmt::Display> fmt::Display for Seq<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, x) in self.items.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{x}")?;
        }
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_remove_ordered() {
        let mut s = Seq::new();
        s.add(1).add(2).add(3);
        assert_eq!(s.size(), 3);
        assert_eq!(s.remove(1), 2);
        assert_eq!(s.as_slice(), &[1, 3]);
    }

    #[test]
    fn remove_unordered_swaps() {
        let mut s: Seq<i32> = Seq::ordered(false, 4);
        s.add_all_vec(vec![1, 2, 3, 4]);
        assert_eq!(s.remove(0), 1);
        assert_eq!(s.as_slice(), &[4, 2, 3]);
    }

    #[test]
    fn find_and_index() {
        let mut s = Seq::new();
        s.add_all_vec(vec![10, 20, 30]);
        assert_eq!(s.index_of(&20), Some(1));
        assert_eq!(s.find(|x| *x > 15).copied(), Some(20));
        assert_eq!(s.first().copied(), Some(10));
    }
}
