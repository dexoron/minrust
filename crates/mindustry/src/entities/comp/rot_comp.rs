//! Mirrors `mindustry.entities.comp.RotComp`; generated interface `Rotc`.

use super::entity_comp::Entityc;

/// Rotation interface (generated `Rotc`).
pub trait Rotc: Entityc {
    fn rotation(&self) -> f32;
    fn set_rotation(&mut self, rotation: f32);

    /// Adds to the current rotation.
    fn rotate(&mut self, amount: f32) {
        self.set_rotation(self.rotation() + amount);
    }
}

/// The fields owned by `RotComp`.
#[derive(Debug, Default, Clone, Copy)]
pub struct RotComp {
    pub rotation: f32,
}

impl RotComp {
    pub fn new() -> Self {
        RotComp::default()
    }
}
