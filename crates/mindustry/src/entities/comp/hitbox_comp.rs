//! Mirrors `mindustry.entities.comp.HitboxComp`; generated interface `Hitboxc`.
//!
//! Java implements `QuadTreeObject`; the quad tree itself is not ported, so
//! [`Hitboxc::get_collisions`] returns the collision candidates directly (the
//! same job `tree.intersect(r2, arrOut)` does upstream) and takes the broad-phase
//! rect as a parameter.

use arc::math::Mathf;
use arc::math::geom::Rect;

use super::pos_comp::Posc;

/// Hitbox interface (generated `Hitboxc`).
pub trait Hitboxc: Posc {
    fn hitbox_comp(&self) -> &HitboxComp;
    fn hitbox_comp_mut(&mut self) -> &mut HitboxComp;

    fn hit_size(&self) -> f32 {
        self.hitbox_comp().hit_size
    }

    /// `lastX` (Java field).
    fn last_x(&self) -> f32 {
        self.hitbox_comp().last_x
    }

    /// `lastY` (Java field).
    fn last_y(&self) -> f32 {
        self.hitbox_comp().last_y
    }

    /// `add()`/`afterRead()` hook: resets the last known position.
    fn hitbox_added(&mut self) {
        self.update_last_position();
    }

    fn update_last_position(&mut self) {
        let (x, y) = (self.get_x(), self.get_y());
        let c = self.hitbox_comp_mut();
        c.delta_x = x - c.last_x;
        c.delta_y = y - c.last_y;
        c.last_x = x;
        c.last_y = y;
    }

    /// Fills `out` with collision candidates whose hitboxes intersect `query`
    /// (Java `getCollisions(tree -> tree.intersect(...))`).
    ///
    /// The default is empty, like `HitboxComp`; [`EntityGroup`] collision uses
    /// the group's own tree, and bullets will override this to query team trees.
    fn get_collisions(&self, _query: &Rect, _out: &mut Vec<i32>) {}

    /// Called when this hitbox collides with `other`; the impact point is in `x`/`y`.
    fn collision(&mut self, _other_id: i32, _x: f32, _y: f32) {}

    fn delta_len(&self) -> f32 {
        let c = self.hitbox_comp();
        Mathf::len(c.delta_x, c.delta_y)
    }

    fn delta_angle(&self) -> f32 {
        let c = self.hitbox_comp();
        Mathf::angle(c.delta_x, c.delta_y)
    }

    fn collides(&self, _other_id: i32) -> bool {
        true
    }

    fn hitbox(&self, rect: &mut Rect) {
        rect.set_centered(self.get_x(), self.get_y(), self.hit_size());
    }

    /// Tile hitboxes are never bigger than a tile, otherwise units get stuck.
    fn hitbox_tile(&self, rect: &mut Rect) {
        let size = (self.hit_size() * 0.66).min(7.8);
        rect.set_centered(self.get_x(), self.get_y(), size);
    }
}

/// The fields owned by `HitboxComp`.
#[derive(Debug, Clone, Copy)]
pub struct HitboxComp {
    pub last_x: f32,
    pub last_y: f32,
    pub delta_x: f32,
    pub delta_y: f32,
    pub hit_size: f32,
}

impl HitboxComp {
    pub fn new(hit_size: f32) -> Self {
        HitboxComp { last_x: 0.0, last_y: 0.0, delta_x: 0.0, delta_y: 0.0, hit_size }
    }
}

impl Default for HitboxComp {
    fn default() -> Self {
        HitboxComp::new(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::PosComp;

    struct Demo {
        pos: PosComp,
        hitbox: HitboxComp,
    }

    impl Posc for Demo {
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

    impl Hitboxc for Demo {
        fn hitbox_comp(&self) -> &HitboxComp {
            &self.hitbox
        }
        fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
            &mut self.hitbox
        }
    }

    #[test]
    fn last_position_and_deltas() {
        let mut d = Demo { pos: PosComp::new(), hitbox: HitboxComp::new(10.0) };
        d.set_xy(3.0, 4.0);
        d.hitbox_added(); // lastX = 3, lastY = 4, delta = 3, 4
        assert_eq!((d.hitbox.last_x, d.hitbox.last_y), (3.0, 4.0));
        assert_eq!((d.hitbox.delta_x, d.hitbox.delta_y), (3.0, 4.0));
        assert_eq!(d.delta_len(), 5.0);

        d.set_xy(6.0, 8.0);
        d.update_last_position();
        assert_eq!((d.hitbox.delta_x, d.hitbox.delta_y), (3.0, 4.0));
        assert_eq!((d.hitbox.last_x, d.hitbox.last_y), (6.0, 8.0));
    }

    #[test]
    fn hitboxes_are_centered_and_tile_clamped() {
        let mut d = Demo { pos: PosComp::new(), hitbox: HitboxComp::new(20.0) };
        d.set_xy(100.0, 100.0);

        let mut rect = Rect::default();
        d.hitbox(&mut rect);
        assert_eq!(rect, Rect::new(90.0, 90.0, 20.0, 20.0));

        d.hitbox_tile(&mut rect);
        assert_eq!(rect.width, 7.8); // min(20*0.66, 7.8)
        assert_eq!(rect.x, 100.0 - 3.9);

        d.hitbox.hit_size = 4.0;
        d.hitbox_tile(&mut rect);
        assert!((rect.width - 2.64).abs() < 1e-6);
    }
}
