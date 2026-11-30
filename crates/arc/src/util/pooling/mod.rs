//! Mirrors `arc.util.pooling` — object pooling used by generated entity
//! `create()` methods.

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Objects implementing this interface get [`Poolable::reset`] called on free.
pub trait Poolable {
    /// Resets the object for reuse.
    fn reset(&mut self);
}

/// A pool of objects that can be reused to avoid allocation.
pub struct Pool<T> {
    free_objects: Vec<T>,
    /// The maximum number of objects that will be pooled.
    pub max: usize,
    /// The highest number of free objects.
    pub peak: usize,
    create: Box<dyn Fn() -> T + Send + Sync>,
}

impl<T> Pool<T> {
    /// Creates a pool with the given initial capacity and maximum.
    pub fn new(initial_capacity: usize, max: usize, create: impl Fn() -> T + Send + Sync + 'static) -> Self {
        Pool {
            free_objects: Vec::with_capacity(initial_capacity),
            max,
            peak: 0,
            create: Box::new(create),
        }
    }

    /// Returns a new or reused object.
    pub fn obtain(&mut self) -> T {
        match self.free_objects.pop() {
            Some(object) => object,
            None => (self.create)(),
        }
    }

    /// Returns an object to the pool, resetting it.
    pub fn free(&mut self, object: T)
    where
        T: Poolable,
    {
        if self.free_objects.len() < self.max {
            self.free_objects.push(object);
            self.peak = self.peak.max(self.free_objects.len());
        }
    }

    /// Removes all free objects from this pool.
    pub fn clear(&mut self) {
        self.free_objects.clear();
    }

    /// The number of objects available to be obtained.
    pub fn free_count(&self) -> usize {
        self.free_objects.len()
    }
}

/// Per-type pool registry (Java `Pools.typePools`).
///
/// Java keys by `Class`; `TypeId` is the Rust equivalent. Pools are stored as
/// `Box<dyn Any>` because the registry is heterogeneous.
type ErasedPool = Box<dyn std::any::Any + Send>;

// Pool<T> is Send when T is Send and the factory is Send + Sync.

fn registry() -> &'static Mutex<HashMap<TypeId, ErasedPool>> {
    static REGISTRY: OnceLock<Mutex<HashMap<TypeId, ErasedPool>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Convenience static access to per-type pools.
pub struct Pools;

impl Pools {
    /// Obtains an object from the pool for `T`, creating it on first use.
    pub fn obtain<T: Send + 'static>(create: impl Fn() -> T + Send + Sync + 'static) -> T {
        let mut map = registry().lock().unwrap();
        let entry = map.entry(TypeId::of::<T>()).or_insert_with(|| {
            Box::new(Pool::<T>::new(4, 5000, create)) as ErasedPool
        });
        entry.downcast_mut::<Pool<T>>().expect("pool type mismatch").obtain()
    }

    /// Frees an object back into its type's pool. Unknown types are ignored,
    /// like Java when the pool was never created.
    pub fn free<T: Poolable + Send + 'static>(object: T) {
        let mut map = registry().lock().unwrap();
        if let Some(entry) = map.get_mut(&TypeId::of::<T>()) {
            entry
                .downcast_mut::<Pool<T>>()
                .expect("pool type mismatch")
                .free(object);
        }
    }

    /// Clears every registered pool (test helper; Java has no equivalent).
    pub fn clear_all() {
        registry().lock().unwrap().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Demo {
        value: i32,
        resets: u32,
    }

    impl Poolable for Demo {
        fn reset(&mut self) {
            self.value = 0;
            self.resets += 1;
        }
    }

    #[test]
    fn pool_reuses_objects() {
        let mut pool = Pool::new(4, 10, || Demo { value: 1, resets: 0 });
        let a = pool.obtain();
        assert_eq!(a.value, 1);
        pool.free(a);
        assert_eq!(pool.free_count(), 1);
        assert_eq!(pool.peak, 1);

        let b = pool.obtain();
        assert_eq!(b.value, 1); // pool does not reset, `Pools` does
        assert_eq!(pool.free_count(), 0);
        let c = pool.obtain(); // new
        assert_eq!(c.value, 1);
    }

    #[test]
    fn pools_registry_roundtrip() {
        Pools::clear_all();
        let mut a = Pools::obtain(|| Demo { value: 5, resets: 0 });
        assert_eq!(a.value, 5);
        a.reset();
        Pools::free(a);
        let b = Pools::obtain(|| Demo { value: 7, resets: 0 });
        assert_eq!(b.value, 0);
        assert_eq!(b.resets, 1);
        Pools::clear_all();
    }
}
