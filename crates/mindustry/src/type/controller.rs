//! Headless unit controller interface.

use crate::entities::Unit;
pub trait UnitController: Send {
    fn update(&mut self, unit: &mut Unit, delta: f32);
}
pub struct IdleController;
impl UnitController for IdleController {
    fn update(&mut self, _unit: &mut Unit, _delta: f32) {}
}
