//! Mirrors `mindustry.entities.comp.EntityComp` (the `@BaseComponent`), whose
//! generated interface is `Entityc`.

use crate::entities::next_id;

/// Base entity interface (generated `Entityc`).
pub trait Entityc {
    fn id(&self) -> i32;
    fn is_added(&self) -> bool;
    fn set_added(&mut self, added: bool);

    /// Internal id used for serialization. `@InternalImpl`.
    fn class_id(&self) -> i32 {
        0
    }
    /// `@InternalImpl`.
    fn serialize(&self) -> bool {
        true
    }
    fn is_local(&self) -> bool {
        false
    }
    fn is_remote(&self) -> bool {
        false
    }

    /// Java generated `add()`: `if(added == true) return;` then group
    /// registration, which [`EntityGroup::add`](crate::entities::EntityGroup::add)
    /// performs.
    fn add(&mut self) {
        if self.is_added() {
            return;
        }
        self.set_added(true);
    }

    /// Java generated `remove()`: guarded against double removal.
    fn remove(&mut self) {
        if !self.is_added() {
            return;
        }
        self.set_added(false);
    }

    /// Java generated `afterRead()` hook (rebuilds cached state after loading).
    fn after_read(&mut self) {}

    /// Java generated `afterSync()` hook.
    fn after_sync(&mut self) {}

    fn update(&mut self) {}
}

/// The fields owned by `EntityComp`.
#[derive(Debug)]
pub struct EntityComp {
    pub added: bool,
    pub id: i32,
}

impl EntityComp {
    pub fn new() -> Self {
        EntityComp { added: false, id: next_id() }
    }

    pub fn is_added(&self) -> bool {
        self.added
    }

    pub fn set_added(&mut self, added: bool) {
        self.added = added;
    }
}

impl Default for EntityComp {
    fn default() -> Self {
        EntityComp::new()
    }
}

impl Entityc for EntityComp {
    fn id(&self) -> i32 {
        self.id
    }
    fn is_added(&self) -> bool {
        self.added
    }
    fn set_added(&mut self, added: bool) {
        self.added = added;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_are_guarded() {
        let mut e = EntityComp::new();
        assert!(!e.is_added());

        Entityc::add(&mut e);
        assert!(e.is_added());

        // Java generated `add()` starts with `if(added == true) return;`.
        let id = Entityc::id(&e);
        Entityc::add(&mut e);
        assert!(e.is_added());
        assert_eq!(Entityc::id(&e), id);

        Entityc::remove(&mut e);
        assert!(!e.is_added());
        Entityc::remove(&mut e);
        assert!(!e.is_added());
    }

    #[test]
    fn ids_are_unique_and_increasing() {
        let a = EntityComp::new();
        let b = EntityComp::new();
        assert!(b.id > a.id);
    }

    #[test]
    fn default_entity_capabilities() {
        let e = EntityComp::new();
        assert_eq!(Entityc::class_id(&e), 0);
        assert!(Entityc::serialize(&e));
        assert!(!Entityc::is_local(&e));
        assert!(!Entityc::is_remote(&e));
    }
}
