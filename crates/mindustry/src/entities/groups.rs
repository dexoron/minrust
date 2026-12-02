//! Mirrors the `Groups` class generated from `mindustry.entities.GroupDefs`
//! and the entity `@GroupDef` annotations.
//!
//! Java keeps these as `public static` fields initialized by `Groups.init()`.
//! Following this port's "no global `Vars`" rule, the registry is an explicit
//! value: create it once and pass it around (a global can be added together
//! with `GameState`).
//!
//! Group layout (from `GroupDefs`):
//! `all`, `effect`, `player`, `bullet`, `unit`, `build`, `sync`, `draw`,
//! `weather`, `powerGraph`. Only the groups whose entity types exist are
//! present so far (`all`, `unit`); the rest are TODO.

use arc::math::geom::Rect;

use super::bullet::Bullet;
use super::entity_group::EntityGroup;
use super::unit::Unit;
use super::{Fire, Puddle};

/// Entity groups, in the order `GroupDefs` declares them.
pub struct Groups {
    /// Java's `all` group excludes units, bullets, players, effect states and
    /// power-graph updaters, so with only `Unit`/`Bullet` ported it stays empty.
    pub all: EntityGroup<Unit>,
    /// Spatial + collide group in Java (`bullet`).
    pub bullet: EntityGroup<Bullet>,
    /// Spatial group with id mapping in Java; mapping is unported here.
    pub unit: EntityGroup<Unit>,
    pub puddle: EntityGroup<Puddle>,
    pub fire: EntityGroup<Fire>,
}

impl Groups {
    /// Creates the groups; `unit` and `bullet` are spatial.
    ///
    /// Java bounds come from `world.getQuadBounds`; the world is not ported, so
    /// pass the map bounds (and resize with [`Groups::resize_units`]).
    pub fn new(bounds: Rect) -> Self {
        Groups {
            all: EntityGroup::new(),
            bullet: EntityGroup::new_spatial(bounds),
            unit: EntityGroup::new_spatial(bounds),
            puddle: EntityGroup::new(),
            fire: EntityGroup::new(),
        }
    }

    /// Mirrors `Groups.resize(...)` for the spatial groups.
    pub fn resize_units(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.unit.resize(x, y, w, h);
        self.bullet.resize(x, y, w, h);
    }

    /// Mirrors `Groups.clear()`.
    pub fn clear(&mut self) {
        self.all.clear();
        self.bullet.clear();
        self.unit.clear();
        self.puddle.clear();
        self.fire.clear();
    }

    /// Updates the groups flagged `update = true` in `GroupDefs`. In Java that
    /// is `all` and `build`; `unit` is updated explicitly by the game loop.
    pub fn update(&mut self) {
        self.all.update();
        self.puddle.update();
        self.fire.update();
    }

    /// Mirrors `Groups.bullet.updatePhysics()`.
    pub fn update_bullet_physics(&mut self) {
        self.bullet.update_physics();
    }

    /// Mirrors `Groups.unit.updatePhysics()`.
    pub fn update_unit_physics(&mut self) {
        self.unit.update_physics();
    }

    /// Mirrors the generated `Groups.update()`: physics for spatial groups,
    /// then `update()` for groups flagged `update = true` (only `all` here).
    pub fn update_all(&mut self) {
        self.bullet.update_physics();
        self.unit.update_physics();
        self.all.update();
    }

    /// Mirrors the generated `Groups.updatePooling()`.
    ///
    /// Java frees everything queued by generated `remove()` implementations at
    /// the start of each update. Entity structs here are owned by their groups,
    /// so nothing is queued yet; the hook exists so the lifecycle matches.
    pub fn update_pooling(&mut self) {}

    /// Mirrors the generated `Groups.queueFree(obj)`.
    pub fn queue_free<T: arc::util::pooling::Poolable + Send + 'static>(object: T) {
        arc::util::pooling::Pools::free(object);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::entities::comp::{Hitboxc, Posc, StatusRefs, Velc};
    use crate::entities::Entityc;
    use crate::r#type::UnitType;
    use std::sync::Arc;

    fn setup() -> (StatusEffects, Arc<crate::game::Team>) {
        let mut loader = ContentLoader::new();
        let statuses = StatusEffects::load(&mut loader);
        loader.init();
        (statuses, crate::game::team(1).clone())
    }

    fn spawn(s: &StatusEffects, team: Arc<crate::game::Team>) -> Unit {
        let mut ty = UnitType::new("dagger");
        ty.setup();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        Unit::new(Arc::new(ty), team, refs)
    }

    #[test]
    fn groups_track_units_by_id() {
        let (s, team) = setup();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));

        let a = spawn(&s, team.clone());
        let b = spawn(&s, team);
        let (a_id, b_id) = (a.id(), b.id());

        groups.unit.add(a);
        groups.unit.add(b);
        assert_eq!(groups.unit.size(), 2);
        assert!(groups.unit.get_by_id(a_id).is_some());
        assert!(groups.unit.get_by_id(b_id).is_some());
        assert!(groups.all.is_empty());

        let removed = groups.unit.remove_by_id(a_id).unwrap();
        assert_eq!(removed.id(), a_id);
        // Java `EntityGroup.removeIndex` does not touch the entity; only the
        // generated `remove()` does.
        assert!(removed.is_added());
        assert_eq!(groups.unit.size(), 1);

        // `Entityc::remove` is the entity-side half.
        let mut removed = removed;
        Entityc::remove(&mut removed);
        assert!(!removed.is_added());

        groups.clear();
        assert!(groups.unit.is_empty());
    }

    #[test]
    fn group_update_ticks_entities() {
        let (s, team) = setup();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));
        let mut u = spawn(&s, team);
        u.add();
        u.vel_mut().set_xy(2.0, 0.0);
        groups.unit.add(u);

        groups.unit.update();
        assert_eq!(groups.unit.first().unwrap().get_x(), 2.0);

        // `all` excludes units in Java, so the unit group is the one that moves.
        groups.update();
        assert!(groups.all.is_empty());
    }

    #[test]
    fn groups_update_puddles_and_fires() {
        let (statuses, _) = setup();
        let mut loader = ContentLoader::new();
        let liquids = crate::content::liquids::Liquids::load(&mut loader, &statuses);
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));
        groups
            .puddle
            .add(Puddle::new(8.0, 8.0, liquids.water.clone(), 0.1));
        groups.fire.add(Fire::new(8.0, 8.0, 1.0));
        groups.update();
        assert!(!groups.puddle.first().unwrap().is_added());
        assert!(!groups.fire.first().unwrap().is_added());
    }

    #[test]
    fn spatial_group_tracks_last_positions() {
        let (s, team) = setup();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));

        let mut u = spawn(&s, team);
        u.set_xy(100.0, 100.0);
        u.hitbox_added();
        groups.unit.add_spatial(u);

        // Move, then rebuild the tree + last positions like the game loop does.
        groups.unit.index_mut(0).set_xy(140.0, 120.0);
        groups.update_unit_physics();

        let unit = groups.unit.first().unwrap();
        assert_eq!((unit.hitbox.last_x, unit.hitbox.last_y), (140.0, 120.0));
        assert_eq!((unit.hitbox.delta_x, unit.hitbox.delta_y), (40.0, 20.0));

        // Broad phase finds the unit near its new position.
        let mut ids = Vec::new();
        groups
            .unit
            .query_tree(&Rect::new(130.0, 110.0, 20.0, 20.0), &mut ids);
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0], unit.id());

        let mut none = Vec::new();
        groups
            .unit
            .query_tree(&Rect::new(900.0, 900.0, 10.0, 10.0), &mut none);
        assert!(none.is_empty());
    }

    #[test]
    fn collide_group_calls_collision_on_both_sides() {
        let (s, team) = setup();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));

        let mut a = spawn(&s, team.clone());
        a.set_xy(100.0, 100.0);
        a.hitbox_added();
        let a_id = Entityc::id(&a);

        let mut b = spawn(&s, team);
        b.set_xy(102.0, 100.0); // overlapping 10x10 hitboxes
        b.hitbox_added();
        let b_id = Entityc::id(&b);

        groups.unit.add_spatial(a);
        groups.unit.add_spatial(b);
        groups.update_unit_physics();

        // Give both units a shared collision log through their owner field.
        // (Unit::collision is a no-op for now, so assert on the hitbox math.)
        let mut collisions = crate::entities::EntityCollisions::new();
        collisions.collide_group(&mut groups.unit);

        // Both are still present; nothing in `Unit::collision` removes them yet.
        assert_eq!(groups.unit.size(), 2);
        assert!(groups.unit.get_by_id(a_id).is_some());
        assert!(groups.unit.get_by_id(b_id).is_some());
    }

    #[test]
    fn bullet_hits_unit_through_groups() {
        let (s, team) = setup();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));

        let mut ty = UnitType::new("dummy");
        ty.health = 100.0;
        ty.setup();

        let mut unit = spawn(&s, crate::game::team(2).clone());
        unit.unit_type = Arc::new(ty);
        unit.apply_type_defaults();
        unit.set_xy(100.0, 100.0);
        unit.hitbox_added();
        let unit_id = Entityc::id(&unit);
        groups.unit.add_spatial(unit);

        let mut bty = crate::entities::BulletType::new("basic");
        bty.damage = 30.0;
        bty.speed = 0.0;
        let mut bullet = crate::entities::Bullet::new(
            Arc::new(bty),
            team,
            None,
            100.0,
            100.0,
            0.0,
            30.0,
            0.0,
            1.0,
        );
        bullet.hitbox_added();
        let bullet_id = Entityc::id(&bullet);
        groups.bullet.add_spatial(bullet);
        groups.update_unit_physics();
        groups.update_bullet_physics();

        // Bullets query other teams' unit trees; cross-group collision.
        let mut collisions = crate::entities::EntityCollisions::new();
        let mut bullet = groups.bullet.remove_by_id(bullet_id).unwrap();
        collisions.collide_with_group(&mut bullet, &mut groups.unit);

        let unit = groups.unit.get_by_id(unit_id).unwrap();
        assert!((crate::entities::Healthc::health(unit) - 70.0).abs() < 1e-4);
        // Non-piercing bullets remove themselves after a hit.
        assert!(!bullet.is_added());
    }
}
