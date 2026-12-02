//! Headless unit ability hook.

use crate::entities::Unit;
pub trait Ability: Send + Sync {
    fn update(&self, unit: &mut Unit, delta: f32);
}
pub struct NoopAbility;
impl Ability for NoopAbility {
    fn update(&self, _unit: &mut Unit, _delta: f32) {}
}
