//! Mirrors `mindustry.entities.EntityCollisions`.
//!
//! The static `solid`/`legsSolid`/`waterSolid` predicates take an explicit
//! [`World`] (there is no global `Vars.world`); every entry point also accepts a
//! [`SolidPred`] so callers can pass any of them as a closure.
//!
//! `QuadTree` is also not ported yet: [`EntityCollisions::update_physics`] and
//! [`EntityCollisions::collide_group`] are TODO (they need the spatial index and
//! a `Hitboxc`-aware entity group). The rectangle sweep and the swept-AABB
//! intersection are fully ported.

use arc::math::Mathf;
use arc::math::geom::{overlap, Rect, Vec2};
use crate::VARS_TILESIZE;

use super::comp::{Entityc, Hitboxc};
use crate::world::World;
use super::entity_group::EntityGroup;

/// Moves in 1-unit chunks.
const SEG: f32 = 1.0;
const MAX_DELTA: f32 = 1000.0;

/// Mirrors `EntityCollisions.SolidPred`.
pub trait SolidPred {
    fn solid(&self, x: i32, y: i32) -> bool;
}

impl<F: Fn(i32, i32) -> bool> SolidPred for F {
    fn solid(&self, x: i32, y: i32) -> bool {
        self(x, y)
    }
}

/// `EntityCollisions.solid(int, int)`: out-of-bounds counts as solid.
pub fn solid(world: &World, x: i32, y: i32) -> bool {
    world.solid(x, y)
}

/// `EntityCollisions.legsSolid(int, int)`.
pub fn legs_solid(world: &World, x: i32, y: i32) -> bool {
    world.tile(x, y).map(|t| t.leg_solid()).unwrap_or(true)
}

/// `EntityCollisions.waterSolid(int, int)`.
pub fn water_solid(world: &World, x: i32, y: i32) -> bool {
    world
        .tile(x, y)
        .map(|t| world.solid(x, y) || !t.floor().is_liquid)
        .unwrap_or(true)
}

/// A predicate that never reports a solid tile.
pub struct NeverSolid;

impl SolidPred for NeverSolid {
    fn solid(&self, _x: i32, _y: i32) -> bool {
        false
    }
}

/// Collision helpers (Java keeps these in one reusable instance).
#[derive(Debug, Default)]
pub struct EntityCollisions {
    vector: Vec2,
    r1: Rect,
    r2: Rect,
    tmp: Rect,
}

impl EntityCollisions {
    pub fn new() -> Self {
        EntityCollisions::default()
    }

    /// Moves the entity only if it does not start inside a solid tile.
    pub fn move_check(
        &mut self,
        entity: &mut dyn Hitboxc,
        deltax: f32,
        deltay: f32,
        solid: &dyn SolidPred,
    ) {
        if !solid.solid(entity.tile_x(), entity.tile_y()) {
            self.move_entity(entity, deltax, deltay, solid);
        }
    }

    /// Moves the entity, resolving solid-tile overlaps (Java `move`).
    pub fn move_entity(
        &mut self,
        entity: &mut dyn Hitboxc,
        mut deltax: f32,
        mut deltay: f32,
        solid: &dyn SolidPred,
    ) {
        // Check for NaN.
        if (deltax.abs() < 0.0001 && deltay.abs() < 0.0001)
            || deltax.is_nan()
            || deltay.is_nan()
        {
            return;
        }

        deltax = Mathf::clamp_f(deltax, -MAX_DELTA, MAX_DELTA);
        deltay = Mathf::clamp_f(deltay, -MAX_DELTA, MAX_DELTA);

        let mut movedx = false;
        entity.hitbox_tile(&mut self.r1);
        let r = Mathf::round(self.r1.width / VARS_TILESIZE).max(1);

        while deltax.abs() > 0.0 || !movedx {
            movedx = true;
            let step = deltax.abs().min(SEG) * Mathf::sign(deltax) as f32;
            self.move_delta(entity, step, 0.0, r, true, solid);

            if deltax.abs() >= SEG {
                deltax -= SEG * Mathf::sign(deltax) as f32;
            } else {
                deltax = 0.0;
            }
        }

        let mut movedy = false;
        while deltay.abs() > 0.0 || !movedy {
            movedy = true;
            let step = deltay.abs().min(SEG) * Mathf::sign(deltay) as f32;
            self.move_delta(entity, 0.0, step, r, false, solid);

            if deltay.abs() >= SEG {
                deltay -= SEG * Mathf::sign(deltay) as f32;
            } else {
                deltay = 0.0;
            }
        }
    }

    /// Moves along one axis and pushes out of any overlapping solid tiles.
    pub fn move_delta(
        &mut self,
        entity: &mut dyn Hitboxc,
        deltax: f32,
        deltay: f32,
        r: i32,
        x_axis: bool,
        solid: &dyn SolidPred,
    ) {
        entity.hitbox_tile(&mut self.r1);
        entity.hitbox_tile(&mut self.r2);
        self.r1.x += deltax;
        self.r1.y += deltay;

        let tilex =
            Mathf::round((self.r1.x + self.r1.width / 2.0) / VARS_TILESIZE);
        let tiley =
            Mathf::round((self.r1.y + self.r1.height / 2.0) / VARS_TILESIZE);

        for dx in -r..=r {
            for dy in -r..=r {
                let wx = dx + tilex;
                let wy = dy + tiley;
                if solid.solid(wx, wy) {
                    self.tmp
                        .set_size_square(VARS_TILESIZE)
                        .set_center(wx as f32 * VARS_TILESIZE, wy as f32 * VARS_TILESIZE);

                    if self.tmp.overlaps(&self.r1) {
                        let v = overlap(&self.r1, &self.tmp, x_axis);
                        self.r1.x += v.x;
                        self.r1.y += v.y;
                    }
                }
            }
        }

        let (dx, dy) = (self.r1.x - self.r2.x, self.r1.y - self.r2.y);
        entity.trns_xy(dx, dy);
    }

    /// Whether `rect` overlaps any solid tile around its center.
    pub fn overlaps_tile(&mut self, rect: &Rect, solid: Option<&dyn SolidPred>) -> bool {
        let solid = match solid {
            Some(s) => s,
            None => return false,
        };

        rect.get_center(&mut self.vector);
        let r = Mathf::round(self.r1.width / VARS_TILESIZE).max(1);

        // Assumes tiles are centered.
        let tilex = Mathf::round(self.vector.x / VARS_TILESIZE);
        let tiley = Mathf::round(self.vector.y / VARS_TILESIZE);

        for dx in -r..=r {
            for dy in -r..=r {
                let wx = dx + tilex;
                let wy = dy + tiley;
                if solid.solid(wx, wy) {
                    self.r2
                        .set_centered(wx as f32 * VARS_TILESIZE, wy as f32 * VARS_TILESIZE, VARS_TILESIZE);
                    if self.r2.overlaps(rect) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Swept AABB intersection between rectangles `a` and `b` moving by
    /// `(vax, vay)` / `(vbx, vby)`. Writes the impact point to `out`.
    pub fn collide_rect(
        x1: f32,
        y1: f32,
        w1: f32,
        h1: f32,
        vx1: f32,
        vy1: f32,
        x2: f32,
        y2: f32,
        w2: f32,
        h2: f32,
        vx2: f32,
        vy2: f32,
        out: &mut Vec2,
    ) -> bool {
        let px = vx1;
        let py = vy1;

        let mut vx1 = vx1;
        let mut vy1 = vy1;
        vx1 -= vx2;
        vy1 -= vy2;

        let (x_inv_entry, x_inv_exit);
        let (y_inv_entry, y_inv_exit);

        if vx1 > 0.0 {
            x_inv_entry = x2 - (x1 + w1);
            x_inv_exit = (x2 + w2) - x1;
        } else {
            x_inv_entry = (x2 + w2) - x1;
            x_inv_exit = x2 - (x1 + w1);
        }

        if vy1 > 0.0 {
            y_inv_entry = y2 - (y1 + h1);
            y_inv_exit = (y2 + h2) - y1;
        } else {
            y_inv_entry = (y2 + h2) - y1;
            y_inv_exit = y2 - (y1 + h1);
        }

        let x_entry = x_inv_entry / vx1;
        let x_exit = x_inv_exit / vx1;
        let y_entry = y_inv_entry / vy1;
        let y_exit = y_inv_exit / vy1;

        let entry_time = x_entry.max(y_entry);
        let exit_time = x_exit.min(y_exit);

        if entry_time > exit_time
            || x_exit < 0.0
            || y_exit < 0.0
            || x_entry > 1.0
            || y_entry > 1.0
        {
            false
        } else {
            out.set_xy(x1 + w1 / 2.0 + px * entry_time, y1 + h1 / 2.0 + py * entry_time);
            true
        }
    }

    /// Refreshes collision state for a spatial group: rebuild the tree, then
    /// remember each entity's position (Java `updatePhysics`).
    pub fn update_physics<T: Entityc + Hitboxc>(&mut self, group: &mut EntityGroup<T>) {
        group.update_physics();
    }

    /// Runs narrow-phase collision for every entity in the group (Java
    /// `collide(EntityGroup)`).
    pub fn collide_group<T: Entityc + Hitboxc>(&mut self, group: &mut EntityGroup<T>) {
        for i in 0..group.size() {
            self.update_collision(group, i);
        }
    }

    /// Collides one entity against every candidate in another group.
    ///
    /// This is the cross-group half Java gets from `Hitboxc.getCollisions`
    /// (bullets query the team trees of other teams).
    pub fn collide_with_group<A, T>(&mut self, entity: &mut A, group: &mut EntityGroup<T>)
    where
        A: Hitboxc,
        T: Entityc + Hitboxc,
    {
        entity.hitbox(&mut self.r1);
        self.r1.x += entity.last_x() - entity.get_x();
        self.r1.y += entity.last_y() - entity.get_y();

        entity.hitbox(&mut self.r2);
        self.r2.merge(&self.r1);

        let mut candidates = Vec::new();
        group.query_tree(&self.r2, &mut candidates);

        let entity_id = entity.id();
        for candidate_id in candidates {
            if candidate_id == entity_id {
                continue;
            }
            let Some(candidate_index) = group.index_of_id(candidate_id) else {
                continue;
            };

            let overlaps = {
                let other = group.index(candidate_index);
                other.hitbox(&mut self.r1);
                self.r2.overlaps(&self.r1)
            };
            if !overlaps {
                continue;
            }

            let mut point = Vec2::new(entity.get_x(), entity.get_y());
            let mut other_rect = Rect::default();
            group.index(candidate_index).hitbox(&mut other_rect);

            // Narrow phase uses live hitboxes, as in `checkCollide`.
            let a_hit = {
                let mut r = Rect::default();
                entity.hitbox(&mut r);
                r
            };
            let a_last = (entity.last_x(), entity.last_y());
            let a_pos = (entity.get_x(), entity.get_y());
            let b_last = {
                let b = group.index(candidate_index);
                (b.last_x(), b.last_y())
            };
            let b_pos = {
                let b = group.index(candidate_index);
                (b.get_x(), b.get_y())
            };

            self.r1 = a_hit;
            self.r1.x += a_last.0 - a_pos.0;
            self.r1.y += a_last.1 - a_pos.1;

            self.r2 = other_rect;
            self.r2.x += b_last.0 - b_pos.0;
            self.r2.y += b_last.1 - b_pos.1;

            let collides = {
                let b = group.index(candidate_index);
                entity.collides(b) && b.collides(entity)
            };
            if !collides {
                continue;
            }

            let vax = a_pos.0 - a_last.0;
            let vay = a_pos.1 - a_last.1;
            let vbx = b_pos.0 - b_last.0;
            let vby = b_pos.1 - b_last.1;

            let did_collide = self.r1.overlaps(&self.r2)
                || Self::collide_rect(
                    self.r1.x,
                    self.r1.y,
                    self.r1.width,
                    self.r1.height,
                    vax,
                    vay,
                    self.r2.x,
                    self.r2.y,
                    self.r2.width,
                    self.r2.height,
                    vbx,
                    vby,
                    &mut point,
                );
            if !did_collide {
                continue;
            }

            let other = group.index_mut(candidate_index);
            let other_dyn: &mut dyn Hitboxc = other;
            entity.collision(other_dyn, point.x, point.y);
            if !entity.is_added() {
                return;
            }
        }
    }

    fn update_collision<T: Entityc + Hitboxc>(&mut self, group: &mut EntityGroup<T>, index: usize) {
        let solid_id = group.index(index).id();

        // r2 = current hitbox merged with the last-position hitbox.
        {
            let solid = group.index(index);
            solid.hitbox(&mut self.r1);
            self.r1.x += solid.last_x() - solid.get_x();
            self.r1.y += solid.last_y() - solid.get_y();

            solid.hitbox(&mut self.r2);
            self.r2.merge(&self.r1);
        }

        let mut candidates = Vec::new();
        // Java asks the entity for candidates (`getCollisions`); the default
        // (non-bullet) implementation is the group's own tree.
        group.index(index).get_collisions(&self.r2, &mut candidates);
        if candidates.is_empty() {
            group.query_tree(&self.r2, &mut candidates);
        }

        // Narrow phase: skip self, and re-check every candidate's live hitbox.
        for candidate_id in candidates {
            if candidate_id == solid_id {
                continue;
            }
            let Some(candidate_index) = group.index_of_id(candidate_id) else {
                continue;
            };

            let overlaps = {
                let other = group.index(candidate_index);
                other.hitbox(&mut self.r1);
                self.r2.overlaps(&self.r1)
            };
            if !overlaps {
                continue;
            }

            if !self.check_collide(group, index, candidate_index) {
                continue;
            }

            // Break out when this object was removed by the collision.
            if !group.index(index).is_added() {
                return;
            }
        }
    }

    /// Returns whether the entities actually collided (Java `checkCollide`).
    fn check_collide<T: Entityc + Hitboxc>(
        &mut self,
        group: &mut EntityGroup<T>,
        a_index: usize,
        b_index: usize,
    ) -> bool {
        let (a_id, b_id, a_hit, b_hit, a_last, b_last) = {
            let a = group.index(a_index);
            let b = group.index(b_index);
            let mut ah = Rect::default();
            let mut bh = Rect::default();
            a.hitbox(&mut ah);
            b.hitbox(&mut bh);
            (
                a.id(),
                b.id(),
                ah,
                bh,
                (a.last_x(), a.last_y()),
                (b.last_x(), b.last_y()),
            )
        };

        if a_id == b_id {
            return false;
        }

        let a_pos = {
            let a = group.index(a_index);
            (a.get_x(), a.get_y())
        };
        let b_pos = {
            let b = group.index(b_index);
            (b.get_x(), b.get_y())
        };

        self.r1 = a_hit;
        self.r1.x += a_last.0 - a_pos.0;
        self.r1.y += a_last.1 - a_pos.1;

        self.r2 = b_hit;
        self.r2.x += b_last.0 - b_pos.0;
        self.r2.y += b_last.1 - b_pos.1;

        let vax = a_pos.0 - a_last.0;
        let vay = a_pos.1 - a_last.1;
        let vbx = b_pos.0 - b_last.0;
        let vby = b_pos.1 - b_last.1;

        let collides = {
            let a = group.index(a_index);
            let b = group.index(b_index);
            a.collides(b) && b.collides(a)
        };
        if !collides {
            return false;
        }

        let mut point = Vec2::new(a_pos.0, a_pos.1);
        let did_collide = self.r1.overlaps(&self.r2)
            || Self::collide_rect(
                self.r1.x,
                self.r1.y,
                self.r1.width,
                self.r1.height,
                vax,
                vay,
                self.r2.x,
                self.r2.y,
                self.r2.width,
                self.r2.height,
                vbx,
                vby,
                &mut point,
            );

        if !did_collide {
            return false;
        }

        // `collision` may mutate either entity, so borrow them as a pair.
        let Some((a, b)) = group.pair_mut(a_index, b_index) else {
            return false;
        };
        let b_dyn: &mut dyn Hitboxc = b;
        a.collision(b_dyn, point.x, point.y);
        let a_dyn: &mut dyn Hitboxc = a;
        b.collision(a_dyn, point.x, point.y);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, HitboxComp, Hitboxc, PosComp};

    struct Body {
        entity: EntityComp,
        pos: PosComp,
        hitbox: HitboxComp,
    }

    impl Body {
        fn new(x: f32, y: f32, hit_size: f32) -> Self {
            let mut pos = PosComp::new();
            pos.set(x, y);
            Body {
                entity: EntityComp::new(),
                pos,
                hitbox: HitboxComp { last_x: x, last_y: y, ..HitboxComp::new(hit_size) },
            }
        }
    }

    impl crate::entities::comp::Entityc for Body {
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

    impl crate::entities::comp::Posc for Body {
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

    impl Hitboxc for Body {
        fn hitbox_comp(&self) -> &HitboxComp {
            &self.hitbox
        }
        fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
            &mut self.hitbox
        }
    }

    #[test]
    fn free_move_trns_by_delta() {
        let mut c = EntityCollisions::new();
        let mut b = Body::new(0.0, 0.0, 4.0);
        c.move_entity(&mut b, 5.0, 3.0, &NeverSolid);
        assert_eq!((b.pos.x, b.pos.y), (5.0, 3.0));
    }

    #[test]
    fn solid_tile_blocks_movement() {
        let mut c = EntityCollisions::new();
        let mut b = Body::new(0.0, 0.0, 4.0);
        // Tile (1, 0) occupies world x in [4, 12].
        let solid = |x: i32, y: i32| x == 1 && y == 0;
        c.move_entity(&mut b, 20.0, 0.0, &solid);
        // The hitbox (radius 2) cannot pass the tile edge at x = 4.
        assert!(b.pos.x < 4.0);
        assert!(b.pos.x > 0.0);
    }

    #[test]
    fn move_check_ignores_solid_start() {
        let mut c = EntityCollisions::new();
        let mut b = Body::new(0.0, 0.0, 4.0);
        let solid = |x: i32, y: i32| x == 0 && y == 0;
        c.move_check(&mut b, 10.0, 0.0, &solid);
        assert_eq!((b.pos.x, b.pos.y), (0.0, 0.0));
    }

    #[test]
    fn swept_collision_hits() {
        let mut out = Vec2::zero();
        // A moves diagonally by (10, 10) into B at (10, 10).
        // With a zero component the upstream math divides by zero and reports a
        // miss, so both axes must move.
        let hit = EntityCollisions::collide_rect(
            0.0, 0.0, 4.0, 4.0, 10.0, 10.0, 10.0, 10.0, 4.0, 4.0, 0.0, 0.0, &mut out,
        );
        assert!(hit);
        // Entry at t = 0.6: 2 + 10*0.6 = 8 on both axes.
        assert!((out.x - 8.0).abs() < 1e-4);
        assert!((out.y - 8.0).abs() < 1e-4);

        let miss = EntityCollisions::collide_rect(
            0.0, 0.0, 4.0, 4.0, 10.0, 10.0, 100.0, 100.0, 4.0, 4.0, 0.0, 0.0, &mut out,
        );
        assert!(!miss);
    }

    #[test]
    fn overlaps_tile_checks_neighborhood() {
        let mut c = EntityCollisions::new();
        let mut rect = Rect::default();
        rect.set_centered(4.0, 4.0, 4.0);
        let solid = |x: i32, y: i32| x == 1 && y == 0;
        assert!(c.overlaps_tile(&rect, Some(&solid)));
        assert!(!c.overlaps_tile(&rect, None));
    }
}

#[cfg(test)]
mod tile_predicate_tests {
    use super::*;
    use crate::content::blocks::Blocks;
    use crate::ctype::ContentLoader;
    use crate::world::Floor;
    use std::sync::Arc;

    fn world() -> World {
        let mut loader = ContentLoader::new();
        let items = crate::content::items::Items::load(&mut loader);
        let status =
            crate::content::status_effects::StatusEffects::load(&mut loader);
        let liquids = crate::content::liquids::Liquids::load(&mut loader, &status);
        let blocks = Blocks::load(&mut loader, &items, &liquids);
        World::new(4, 4, blocks.air_floor())
    }

    #[test]
    fn predicates_use_world_tiles() {
        let mut w = world();
        assert!(!solid(&w, 0, 0));
        assert!(solid(&w, -1, 0)); // out of bounds is solid
        assert!(!legs_solid(&w, 0, 0));
        // `waterSolid` is true for solid ground (i.e. not water).
        assert!(water_solid(&w, 0, 0));

        let mut water = Floor::new("water");
        water.is_liquid = true;
        w.set_floor(1, 1, Arc::new(water));
        assert!(!water_solid(&w, 1, 1)); // liquid, no solid block

        let mut wall_block = crate::world::Block::new("wall");
        wall_block.solid = true;
        let team = crate::game::team(0).clone();
        w.set_block(2, 2, Arc::new(wall_block), team, 0);
        assert!(solid(&w, 2, 2));
        assert!(water_solid(&w, 2, 2));
    }
}
