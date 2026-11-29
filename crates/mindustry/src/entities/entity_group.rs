//! Mirrors `mindustry.entities.EntityGroup` (simplified).
//!
//! Spatial indexing (`QuadTree`), `intersect`, `fixedUpdate` and the time-runs
//! machinery are omitted until the physics/collision layers are ported.

use std::sync::atomic::{AtomicI32, Ordering};

use arc::structs::IntMap;

use super::comp::Entityc;

static NEXT_ID: AtomicI32 = AtomicI32::new(0);

/// Reserves and returns the next entity id.
pub fn next_id() -> i32 {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    if id >= i32::MAX - 2 {
        NEXT_ID.store(0, Ordering::Relaxed);
    }
    id
}

/// Makes sure the next id counter is higher than `id`.
pub fn check_next_id(id: i32) {
    NEXT_ID.fetch_max(id + 1, Ordering::Relaxed);
}

/// A group of a certain type of entity.
pub struct EntityGroup<T: Entityc> {
    array: Vec<T>,
    map: IntMap<usize>,
    index: usize,
    clearing: bool,
}

impl<T: Entityc> Default for EntityGroup<T> {
    fn default() -> Self {
        EntityGroup::new()
    }
}

impl<T: Entityc> EntityGroup<T> {
    pub fn new() -> Self {
        EntityGroup { array: Vec::new(), map: IntMap::new(), index: 0, clearing: false }
    }

    /// Mirrors the static `EntityGroup.nextId()`.
    pub fn next_id() -> i32 {
        super::next_id()
    }

    /// Mirrors the static `EntityGroup.checkNextId(int)`.
    pub fn check_next_id(id: i32) {
        super::check_next_id(id)
    }

    pub fn size(&self) -> usize {
        self.array.len()
    }

    pub fn is_empty(&self) -> bool {
        self.array.is_empty()
    }

    /// Adds an entity, marking it added and registering its id (merges the
    /// generated entity `add()` group registration).
    pub fn add(&mut self, mut entity: T) {
        entity.add();
        let id = entity.id();
        let idx = self.array.len();
        self.array.push(entity);
        self.map.put(id, idx);
    }

    pub fn index(&self, i: usize) -> &T {
        &self.array[i]
    }

    pub fn raw_seq(&self) -> &[T] {
        &self.array
    }

    pub fn get_by_id(&self, id: i32) -> Option<&T> {
        self.map.get(id).and_then(|i| self.array.get(*i))
    }

    pub fn get_by_id_mut(&mut self, id: i32) -> Option<&mut T> {
        match self.map.get(id).copied() {
            Some(i) => self.array.get_mut(i),
            None => None,
        }
    }

    /// Removes an entity by id (swap-removal, like the unordered `Seq` backing array).
    pub fn remove_by_id(&mut self, id: i32) -> Option<T> {
        let idx = self.map.get(id).copied()?;
        self.remove_index(idx)
    }

    fn remove_index(&mut self, idx: usize) -> Option<T> {
        if self.clearing || idx >= self.array.len() {
            return None;
        }
        let removed = self.array.swap_remove(idx);
        self.map.remove(removed.id());
        if idx < self.array.len() {
            let swapped_id = self.array[idx].id();
            self.map.put(swapped_id, idx);
        }
        if self.index >= idx && self.index > 0 {
            self.index -= 1;
        }
        Some(removed)
    }

    /// Updates every entity in the group.
    pub fn update(&mut self) {
        for i in 0..self.array.len() {
            self.index = i;
            self.array[i].update();
        }
    }

    pub fn each(&self, mut cons: impl FnMut(&T)) {
        for e in &self.array {
            cons(e);
        }
    }

    pub fn find(&self, mut pred: impl FnMut(&T) -> bool) -> Option<&T> {
        self.array.iter().find(|e| pred(e))
    }

    pub fn first(&self) -> Option<&T> {
        self.array.first()
    }

    pub fn clear(&mut self) {
        self.clearing = true;
        for e in &mut self.array {
            e.remove();
        }
        self.array.clear();
        self.map.clear();
        self.clearing = false;
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.array.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, HealthComp, Healthc, PosComp, Posc};

    #[derive(Debug)]
    struct DemoUnit {
        entity: EntityComp,
        pos: PosComp,
        health: HealthComp,
    }

    impl DemoUnit {
        fn new() -> Self {
            DemoUnit {
                entity: EntityComp::new(),
                pos: PosComp::new(),
                health: HealthComp::new(),
            }
        }
    }

    impl Entityc for DemoUnit {
        fn id(&self) -> i32 {
            self.entity.id
        }
        fn is_added(&self) -> bool {
            self.entity.added
        }
        fn set_added(&mut self, added: bool) {
            self.entity.added = added;
        }
        fn update(&mut self) {
            self.update_hit_time();
        }
    }

    impl Posc for DemoUnit {
        fn get_x(&self) -> f32 {
            self.pos.x
        }
        fn get_y(&self) -> f32 {
            self.pos.y
        }
        fn set_xy(&mut self, x: f32, y: f32) {
            self.pos.x = x;
            self.pos.y = y;
        }
    }

    impl Healthc for DemoUnit {
        fn health(&self) -> f32 {
            self.health.health
        }
        fn set_health(&mut self, health: f32) {
            self.health.health = health;
        }
        fn max_health(&self) -> f32 {
            self.health.max_health
        }
        fn set_max_health(&mut self, max_health: f32) {
            self.health.max_health = max_health;
        }
        fn hit_time(&self) -> f32 {
            self.health.hit_time
        }
        fn set_hit_time(&mut self, hit_time: f32) {
            self.health.hit_time = hit_time;
        }
        fn dead(&self) -> bool {
            self.health.dead
        }
        fn set_dead(&mut self, dead: bool) {
            self.health.dead = dead;
        }
    }

    #[test]
    fn add_get_remove() {
        let mut group: EntityGroup<DemoUnit> = EntityGroup::new();
        let mut a = DemoUnit::new();
        a.set_max_health(100.0);
        a.set_health(100.0);
        let a_id = a.id();
        let b = DemoUnit::new();
        let b_id = b.id();

        group.add(a);
        group.add(b);
        assert_eq!(group.size(), 2);
        assert!(group.get_by_id(a_id).unwrap().is_added());

        let removed = group.remove_by_id(a_id).unwrap();
        assert_eq!(removed.id(), a_id);
        assert_eq!(group.size(), 1);
        assert!(group.get_by_id(b_id).is_some());
        assert!(group.get_by_id(a_id).is_none());
    }

    #[test]
    fn damage_and_kill() {
        let mut u = DemoUnit::new();
        u.add();
        u.set_max_health(50.0);
        u.set_health(50.0);
        assert!(u.is_valid());
        assert_eq!(u.healthf(), 1.0);
        assert!(!u.damaged());

        u.damage(20.0);
        assert_eq!(u.health(), 30.0);
        assert!(u.damaged());
        assert_eq!(u.hit_time(), 1.0);

        u.damage(100.0);
        assert!(u.dead());
        assert!(!u.is_valid());
        assert_eq!(u.health(), -70.0); // kill(): health = min(health, 0)
        assert!(!u.is_added()); // kill() -> remove()

        u.heal_full();
        assert!(!u.dead());
        assert_eq!(u.health(), 50.0);
    }

    #[test]
    fn update_ticks_hit_time() {
        let mut group: EntityGroup<DemoUnit> = EntityGroup::new();
        let mut u = DemoUnit::new();
        u.set_hit_time(1.0);
        let id = u.id();
        group.add(u);
        group.update();
        assert!(group.get_by_id(id).unwrap().hit_time() < 1.0);
    }
}
