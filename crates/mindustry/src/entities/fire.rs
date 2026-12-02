//! Headless counterpart of `mindustry.entities.Fire`/`FireComp`.

use crate::entities::comp::{EntityComp, Entityc, PosComp, Posc, TimedComp, Timedc};

/// A timed fire entity. Block ignition/extinguishing and visual effects are
/// world/rendering concerns and are intentionally not coupled here.
pub struct Fire {
    pub entity: EntityComp,
    pub pos: PosComp,
    pub timed: TimedComp,
    pub intensity: f32,
}

impl Fire {
    pub fn new(x: f32, y: f32, lifetime: f32) -> Self {
        let mut pos = PosComp::new();
        pos.set(x, y);
        Self {
            entity: EntityComp::new(),
            pos,
            timed: TimedComp {
                time: 0.0,
                lifetime,
            },
            intensity: 1.0,
        }
    }
}

impl Entityc for Fire {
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
        self.update_timed();
    }
}

impl Posc for Fire {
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

impl Timedc for Fire {
    fn time(&self) -> f32 {
        self.timed.time
    }
    fn set_time(&mut self, time: f32) {
        self.timed.time = time;
    }
    fn lifetime(&self) -> f32 {
        self.timed.lifetime
    }
    fn set_lifetime(&mut self, lifetime: f32) {
        self.timed.lifetime = lifetime;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::Entityc;

    #[test]
    fn fire_expires_after_lifetime() {
        let mut fire = Fire::new(4.0, 12.0, 2.0);
        fire.add();
        fire.update();
        assert!(fire.is_added());
        fire.update();
        assert!(!fire.is_added());
    }
}
