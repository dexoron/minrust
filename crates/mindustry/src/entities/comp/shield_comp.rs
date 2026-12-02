//! Mirrors `mindustry.entities.comp.ShieldComp`.

use arc::util::Time;

use super::entity_comp::Entityc;

/// Shield behavior shared by shield-bearing entities.
pub trait Shieldc: Entityc {
    fn shield(&self) -> f32;
    fn set_shield(&mut self, shield: f32);
    fn shield_alpha(&self) -> f32;
    fn set_shield_alpha(&mut self, alpha: f32);

    /// Absorb damage before it reaches health, matching `rawDamage`.
    fn absorb_damage(&mut self, amount: f32) -> f32 {
        let absorbed = self.shield().max(0.0).min(amount.max(0.0));
        self.set_shield(self.shield() - absorbed);
        if absorbed > 0.0 {
            self.set_shield_alpha(1.0);
        }
        amount - absorbed
    }

    fn update_shield(&mut self) {
        self.set_shield_alpha((self.shield_alpha() - Time::delta() / 15.0).max(0.0));
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ShieldComp {
    pub shield: f32,
    pub shield_alpha: f32,
}

impl ShieldComp {
    pub fn new() -> Self {
        Self::default()
    }
}
