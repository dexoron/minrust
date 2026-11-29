//! Mirrors `mindustry.entities.comp.DamageComp`; generated interface `Damagec`.

/// Damage interface (generated `Damagec`).
pub trait Damagec {
    fn damage(&self) -> f32;
    fn set_damage(&mut self, damage: f32);
}

/// The fields owned by `DamageComp`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DamageComp {
    pub damage: f32,
}

impl DamageComp {
    pub fn new() -> Self {
        DamageComp::default()
    }
}
