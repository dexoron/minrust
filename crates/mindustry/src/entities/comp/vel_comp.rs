//! Mirrors `mindustry.entities.comp.VelComp`; generated interface `Velc`.
//!
//! `net.client()` is treated as `false` (headless/singleplayer): the velocity
//! update body always runs.
//!
//! Java `move()` consults `solidity()` and delegates to `collisions.move(...)`
//! when it is non-null. [`Velc::move_xy`] is the null case; [`Velc::move_xy_check`]
//! is the solid case and needs the entity to also be a [`Hitboxc`].

use arc::math::Mathf;
use arc::math::geom::Vec2;
use arc::util::Time;

use crate::entities::{EntityCollisions, SolidPred};

use super::entity_comp::Entityc;
use super::hitbox_comp::Hitboxc;
use super::pos_comp::Posc;

/// Velocity interface (generated `Velc`).
pub trait Velc: Posc + Entityc {
    fn vel(&self) -> Vec2;
    fn vel_mut(&mut self) -> &mut Vec2;
    fn drag(&self) -> f32;
    fn set_drag(&mut self, drag: f32);

    /// Velocity update (Java `VelComp.update()`, priority -1).
    fn update_velocity(&mut self) {
        let px = self.get_x();
        let py = self.get_y();
        let (vx, vy) = {
            let v = self.vel();
            (v.x, v.y)
        };
        self.move_xy(vx * Time::delta(), vy * Time::delta());

        if Mathf::equal(px, self.get_x()) {
            self.vel_mut().x = 0.0;
        }
        if Mathf::equal(py, self.get_y()) {
            self.vel_mut().y = 0.0;
        }

        let drag = self.drag();
        let scl = (1.0 - drag * Time::delta()).max(0.0);
        self.vel_mut().scl(scl);
    }

    fn moving(&self) -> bool {
        !self.vel().is_zero_margin(0.01)
    }

    fn move_vec(&mut self, v: Vec2) {
        self.move_xy(v.x, v.y);
    }

    /// Java `move(float, float)`: plain translation when `solidity()` is null
    /// (the default for most entity types).
    fn move_xy(&mut self, cx: f32, cy: f32) {
        let x = self.get_x() + cx;
        let y = self.get_y() + cy;
        self.set_xy(x, y);
    }

    /// Java `move(float, float)` when `solidity()` is non-null.
    fn move_xy_check(
        &mut self,
        collisions: &mut EntityCollisions,
        cx: f32,
        cy: f32,
        solid: &dyn SolidPred,
    ) where
        Self: Sized + Hitboxc,
    {
        collisions.move_entity(self, cx, cy, solid);
    }

    /// Solid-check predicate; `None` means no checking is done.
    fn solidity(&self) -> Option<&dyn SolidPred> {
        None
    }

    fn ignore_solids(&self) -> bool {
        false
    }

    /// Whether this entity can move through a location.
    fn can_pass(&self, tile_x: i32, tile_y: i32) -> bool {
        match self.solidity() {
            Some(s) => !s.solid(tile_x, tile_y),
            None => true,
        }
    }

    /// Whether this entity can exist at its current location.
    fn can_pass_on(&self) -> bool {
        self.can_pass(self.tile_x(), self.tile_y())
    }

    /// Adds network velocity; remote correction is a no-op here (see module docs).
    fn vel_add_net(&mut self, vx: f32, vy: f32) {
        self.vel_mut().add_xy(vx, vy);
    }
}

/// The fields owned by `VelComp`.
#[derive(Debug, Clone, Copy, Default)]
pub struct VelComp {
    pub vel: Vec2,
    pub drag: f32,
}

impl VelComp {
    pub fn new() -> Self {
        VelComp { vel: Vec2::zero(), drag: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, PosComp};

    #[derive(Debug)]
    struct Mover {
        entity: EntityComp,
        pos: PosComp,
        vel: VelComp,
    }

    impl Mover {
        fn new() -> Self {
            Mover { entity: EntityComp::new(), pos: PosComp::new(), vel: VelComp::new() }
        }
    }

    impl Entityc for Mover {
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
            self.update_velocity();
        }
    }

    impl Posc for Mover {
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

    impl Velc for Mover {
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

    #[test]
    fn velocity_moves_position() {
        let mut m = Mover::new();
        // Time.delta is 1.0 by default
        m.vel_mut().set_xy(10.0, -4.0);
        assert!(m.moving());
        m.update_velocity();
        assert_eq!((m.pos.x, m.pos.y), (10.0, -4.0));
        // zeroing is skipped because the entity did move
        assert_eq!(m.vel().x, 10.0);

        // drag decays velocity
        m.set_drag(0.5);
        m.update_velocity();
        // x moved by 10 again, then vel scaled by (1 - 0.5*1) = 0.5
        assert_eq!(m.pos.x, 20.0);
        assert_eq!(m.vel().x, 5.0);
    }

    #[test]
    fn blocked_axis_is_zeroed() {
        let mut m = Mover::new();
        m.vel_mut().set_xy(0.0, 5.0);
        m.update_velocity();
        // x did not change -> vel.x zeroed (it was already 0)
        assert_eq!(m.vel().x, 0.0);
        assert_eq!(m.pos.y, 5.0);
    }

    #[test]
    fn move_check_resolves_solid_tiles() {
        use crate::entities::comp::HitboxComp;
        use crate::entities::Hitboxc;

        struct SolidMover {
            entity: EntityComp,
            pos: PosComp,
            hitbox: HitboxComp,
        }

        impl Entityc for SolidMover {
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

        impl Posc for SolidMover {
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

        impl Hitboxc for SolidMover {
            fn hitbox_comp(&self) -> &HitboxComp {
                &self.hitbox
            }
            fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
                &mut self.hitbox
            }
        }

        impl Velc for SolidMover {
            fn vel(&self) -> Vec2 {
                Vec2::zero()
            }
            fn vel_mut(&mut self) -> &mut Vec2 {
                unimplemented!()
            }
            fn drag(&self) -> f32 {
                0.0
            }
            fn set_drag(&mut self, _drag: f32) {}
        }

        let mut m = SolidMover {
            entity: EntityComp::new(),
            pos: PosComp::new(),
            hitbox: HitboxComp::new(4.0),
        };
        let mut collisions = EntityCollisions::new();
        let solid = |x: i32, y: i32| x == 1 && y == 0;

        m.move_xy_check(&mut collisions, 20.0, 0.0, &solid);
        assert!(m.pos.x < 4.0 && m.pos.x > 0.0);

        // The null-solidity path is a plain translation.
        let before = m.pos.x;
        m.move_xy(1.0, 0.0);
        assert_eq!(m.pos.x, before + 1.0);
    }
}
