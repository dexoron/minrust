//! Mirrors `mindustry.entities.EntityGroup` (simplified).
//!
//! `fixedUpdate`, the time-run machinery, id-collision checking and the
//! indexer are omitted. The spatial tree stores [`RectObject`] proxies (rect +
//! entity id) because the Rust group owns its entities; candidates are resolved
//! back to entities by id, and narrow-phase hitboxes are recomputed live as in
//! Java.

use std::sync::atomic::{AtomicI32, Ordering};

use arc::math::geom::{QuadTree, Rect, RectObject};
use arc::structs::IntMap;

use super::comp::{Entityc, Hitboxc};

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
    tree: Option<QuadTree<RectObject>>,
    index: usize,
    clearing: bool,
}

impl<T: Entityc> Default for EntityGroup<T> {
    fn default() -> Self {
        EntityGroup::new()
    }
}

impl<T: Entityc> EntityGroup<T> {
    /// Creates a group without spatial indexing.
    pub fn new() -> Self {
        EntityGroup { array: Vec::new(), map: IntMap::new(), tree: None, index: 0, clearing: false }
    }

    /// Creates a group with a quad tree bounded by `bounds` (Java
    /// `new EntityGroup(type, spatial=true, mapping)`).
    pub fn new_spatial(bounds: Rect) -> Self {
        EntityGroup {
            array: Vec::new(),
            map: IntMap::new(),
            tree: Some(QuadTree::new(bounds)),
            index: 0,
            clearing: false,
        }
    }

    /// Whether this group has spatial indexing enabled.
    pub fn has_tree(&self) -> bool {
        self.tree.is_some()
    }

    /// Java `tree()`; panics when the group was created without spatial support.
    pub fn tree(&self) -> &QuadTree<RectObject> {
        self.tree.as_ref().expect("This group does not support quadtrees!")
    }

    pub fn tree_mut(&mut self) -> &mut QuadTree<RectObject> {
        self.tree.as_mut().expect("This group does not support quadtrees!")
    }

    /// Resizes the internal quad tree, if enabled.
    pub fn resize(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if let Some(tree) = &mut self.tree {
            tree.resize(x, y, w, h);
        }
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

    /// Adds an entity and inserts its current hitbox into the tree
    /// (Java `addIndex` + team tree insertion).
    pub fn add_spatial(&mut self, mut entity: T)
    where
        T: Hitboxc,
    {
        entity.add();
        let id = entity.id();
        let idx = self.array.len();
        if let Some(tree) = &mut self.tree {
            let mut rect = Rect::default();
            entity.hitbox(&mut rect);
            tree.insert(RectObject { rect, id });
        }
        self.array.push(entity);
        self.map.put(id, idx);
    }

    pub fn index(&self, i: usize) -> &T {
        &self.array[i]
    }

    pub fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.array[i]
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

    /// Index of an entity id in the backing array.
    pub fn index_of_id(&self, id: i32) -> Option<usize> {
        self.map.get(id).copied()
    }

    /// Mutable access to two distinct entities at once.
    ///
    /// Collision resolution needs both sides at the same time; this mirrors
    /// Java handing out two references without any borrow rules.
    pub fn pair_mut(&mut self, i: usize, j: usize) -> Option<(&mut T, &mut T)> {
        if i == j || i >= self.array.len() || j >= self.array.len() {
            return None;
        }
        if i < j {
            let (left, right) = self.array.split_at_mut(j);
            Some((&mut left[i], &mut right[0]))
        } else {
            let (left, right) = self.array.split_at_mut(i);
            Some((&mut right[0], &mut left[j]))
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
        self.remove_from_tree(removed.id());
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

    /// Mirrors `updatePhysics()` / `collide()` prerequisites: rebuild the tree
    /// from the current entity positions, then refresh last positions.
    pub fn update_physics(&mut self)
    where
        T: Hitboxc,
    {
        if self.tree.is_some() {
            let mut entries = Vec::with_capacity(self.array.len());
            for e in &self.array {
                let mut rect = Rect::default();
                e.hitbox(&mut rect);
                entries.push(RectObject { rect, id: e.id() });
            }
            let tree = self.tree.as_mut().unwrap();
            tree.fill(&entries);
        }

        for e in &mut self.array {
            e.update_last_position();
        }
    }

    /// Refills the tree without touching last positions (Java
    /// `EntityCollisions.updatePhysics` does both; see [`Self::update_physics`]).
    pub fn fill_tree(&mut self)
    where
        T: Hitboxc,
    {
        if let Some(tree) = &mut self.tree {
            let mut entries = Vec::with_capacity(self.array.len());
            for e in &self.array {
                let mut rect = Rect::default();
                e.hitbox(&mut rect);
                entries.push(RectObject { rect, id: e.id() });
            }
            tree.fill(&entries);
        }
    }

    /// Collects ids of entities whose cached hitbox may intersect `rect`.
    ///
    /// Java `tree().intersect(rect, arrOut)` stores live references; here the
    /// ids are resolved with [`Self::get_by_id`].
    pub fn query_tree(&self, rect: &Rect, out: &mut Vec<i32>) {
        if let Some(tree) = &self.tree {
            let mut found = Vec::new();
            tree.intersect(rect, &mut found);
            out.extend(found.into_iter().map(|o| o.id));
        }
    }

    /// Removes an entity, and its entry from the tree when spatial.
    fn remove_from_tree(&mut self, id: i32) {
        if let Some(tree) = &mut self.tree {
            tree.remove_where(&mut |o| o.id == id);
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
