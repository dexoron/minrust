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

    fn add(&mut self) {
        self.set_added(true);
    }
    fn remove(&mut self) {
        self.set_added(false);
    }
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
