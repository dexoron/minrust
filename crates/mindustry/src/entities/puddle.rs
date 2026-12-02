//! Headless counterpart of `mindustry.entities.Puddle`/`PuddleComp`.

use std::sync::Arc;

use crate::entities::comp::{EntityComp, Entityc, PosComp, Posc};
use crate::r#type::Liquid;

/// A liquid puddle simulation entity. Rendering and nearby-unit effects are
/// intentionally omitted; those belong to the renderer/world integration.
pub struct Puddle {
    pub entity: EntityComp,
    pub pos: PosComp,
    pub liquid: Option<Arc<Liquid>>,
    pub amount: f32,
    pub accepting: f32,
    pub max_amount: f32,
}

impl Puddle {
    pub fn new(x: f32, y: f32, liquid: Arc<Liquid>, amount: f32) -> Self {
        let mut pos = PosComp::new();
        pos.set(x, y);
        Self {
            entity: EntityComp::new(),
            pos,
            liquid: Some(liquid),
            amount,
            accepting: 0.0,
            max_amount: 100.0,
        }
    }

    pub fn update_puddle(&mut self, delta: f32) {
        let Some(liquid) = &self.liquid else {
            self.remove();
            return;
        };
        let add_speed = if self.accepting > 0.0 { 3.0 } else { 0.0 };
        self.amount -= delta * (1.0 - liquid.viscosity) / (5.0 + add_speed);
        self.amount += self.accepting;
        self.accepting = 0.0;
        self.amount = self.amount.clamp(0.0, self.max_amount);
        if self.amount <= 0.0 {
            self.remove();
        }
    }
}

impl Entityc for Puddle {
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
        self.update_puddle(arc::util::Time::delta());
    }
}

impl Posc for Puddle {
    fn get_x(&self) -> f32 {
        self.pos.x
    }
    fn get_y(&self) -> f32 {
        self.pos.y
    }
    fn set_xy(&mut self, x: f32, y: f32) {
        self.pos.set(x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;

    #[test]
    fn puddle_evaporates_and_removes_at_zero() {
        let mut loader = ContentLoader::new();
        let statuses = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &statuses);
        let mut puddle = Puddle::new(8.0, 16.0, liquids.water.clone(), 1.0);
        puddle.add();
        puddle.update_puddle(10.0);
        assert!(!puddle.is_added());
    }
}
