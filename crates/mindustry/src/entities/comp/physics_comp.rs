//! Mirrors `mindustry.entities.comp.PhysicsComp`; generated interface `Physicsc`.
//!
//! Network correction (`isRemote()`) is always false in the headless core, so
//! `impulseNet` is just `impulse`.

use arc::math::Mathf;
use arc::math::geom::Vec2;

use super::entity_comp::Entityc;
use super::hitbox_comp::Hitboxc;
use super::vel_comp::Velc;

/// Physics interface (generated `Physicsc`).
pub trait Physicsc: Velc + Hitboxc + Entityc {
    /// Mass is simply the area of this object.
    fn mass(&self) -> f32 {
        let size = self.hit_size();
        size * size * Mathf::PI
    }

    fn impulse(&mut self, x: f32, y: f32) {
        let mass = self.mass();
        self.vel_mut().add_xy(x / mass, y / mass);
    }

    fn impulse_vec(&mut self, v: Vec2) {
        self.impulse(v.x, v.y);
    }

    fn impulse_net(&mut self, v: Vec2) {
        self.impulse(v.x, v.y);

        // Manually move units to simulate velocity for remote players.
        if self.is_remote() {
            let mass = self.mass();
            self.move_xy(v.x / mass, v.y / mass);
        }
    }
}

/// `PhysicsComp` declares no persistent fields (only a transient flag).
#[derive(Debug, Clone, Copy, Default)]
pub struct PhysicsComp {
    pub has_physics_ref: bool,
}

impl PhysicsComp {
    pub fn new() -> Self {
        PhysicsComp::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, HitboxComp, PosComp, VelComp};
    use crate::entities::comp::Posc;

    struct Body {
        entity: EntityComp,
        pos: PosComp,
        vel: VelComp,
        hitbox: HitboxComp,
    }

    impl Entityc for Body {
        fn id(&self) -> i32 {
            self.entity.id
        }
        fn is_added(&self) -> bool {
            self.entity.added
        }
        fn set_added(&mut self, added: bool) {
            self.entity.added = added;
        }
    }

    impl Posc for Body {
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

    impl Velc for Body {
        fn vel(&self) -> Vec2 {
            self.vel.vel
        }
        fn vel_mut(&mut self) -> &mut Vec2 {
            &mut self.vel.vel
        }
        fn drag(&self) -> f32 {
            self.vel.drag
        }
        fn set_drag(&mut self, drag: f32) {
            self.vel.drag = drag;
        }
    }

    impl Hitboxc for Body {
        fn hitbox_comp(&self) -> &HitboxComp {
            &self.hitbox
        }
        fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
            &mut self.hitbox
        }
    }

    impl Physicsc for Body {}

    fn body(hit_size: f32) -> Body {
        Body {
            entity: EntityComp::new(),
            pos: PosComp::new(),
            vel: VelComp::new(),
            hitbox: HitboxComp::new(hit_size),
        }
    }

    #[test]
    fn impulse_divides_by_mass() {
        let mut b = body(2.0);
        let mass = 4.0 * Mathf::PI;
        b.impulse(mass, mass * 2.0);
        assert!((b.vel().x - 1.0).abs() < 1e-6);
        assert!((b.vel().y - 2.0).abs() < 1e-6);

        b.impulse_vec(Vec2::new(mass, 0.0));
        assert!((b.vel().x - 2.0).abs() < 1e-6);
    }

    #[test]
    fn impulse_net_does_not_move_when_not_remote() {
        let mut b = body(1.0);
        b.impulse_net(Vec2::new(10.0, 0.0));
        assert!(b.pos.x == 0.0);
        assert!(b.vel().x > 0.0);
    }
}
