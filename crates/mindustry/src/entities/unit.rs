//! Mirrors the `Unit` entity generated from `mindustry.entities.comp.UnitComp`
//! and friends.
//!
//! Arc's annotation processor merges `@Component` classes into a flat entity
//! class. This is the Rust counterpart for the components ported so far:
//! `EntityComp`, `PosComp`, `VelComp`, `HealthComp`, `RotComp`, `TeamComp`,
//! `HitboxComp`, `StatusComp`, `ItemsComp`, `PhysicsComp` and `OwnerComp`.
//!
//! Not ported yet (see `UnitComp`): controllers/AI, weapons/mounts, abilities,
//! shields, payloads, legs/mechs/tanks, mining/building, drawing and sync.
//! `UnitComp.update()` is therefore reduced to the component updates.

use std::sync::Arc;

use arc::math::geom::Vec2;

use crate::entities::comp::{
    EntityComp, Entityc, HealthComp, Healthc, HitboxComp, Hitboxc, ItemsComp, Itemsc, OwnerComp,
    Ownerc, PhysicsComp, Physicsc, PosComp, Posc, RotComp, Rotc, ShieldComp, Shieldc, StatusComp,
    StatusRefs, Statusc, TeamComp, Teamc, Unitc, VelComp, Velc,
};
use crate::game::Team;
use crate::r#type::{StatusUnit, UnitType};

/// A unit entity.
pub struct Unit {
    pub entity: EntityComp,
    pub pos: PosComp,
    pub vel: VelComp,
    pub health: HealthComp,
    pub rot: RotComp,
    pub team: TeamComp,
    pub hitbox: HitboxComp,
    pub status: StatusComp,
    pub shield: ShieldComp,
    pub items: ItemsComp,
    pub physics: PhysicsComp,
    pub owner: OwnerComp,

    pub unit_type: Arc<UnitType>,
    /// 0 = grounded, 1 = fully flying (`UnitComp.elevation`).
    pub elevation: f32,
}

impl Unit {
    /// Creates a unit of the given type, applying `setType()` defaults.
    pub fn new(unit_type: Arc<UnitType>, team: Arc<Team>, refs: StatusRefs) -> Self {
        let mut unit = Unit {
            entity: EntityComp::new(),
            pos: PosComp::new(),
            vel: VelComp::new(),
            health: HealthComp::new(),
            rot: RotComp::new(),
            team: TeamComp::new(team),
            hitbox: HitboxComp::new(unit_type.hit_size),
            status: StatusComp::new(refs),
            shield: ShieldComp::new(),
            items: ItemsComp::new(),
            physics: PhysicsComp::new(),
            owner: OwnerComp::new(),
            unit_type,
            elevation: 0.0,
        };
        unit.apply_type_defaults();
        unit
    }

    /// Mirrors `UnitComp.setType()` for the fields that exist here.
    pub fn apply_type_defaults(&mut self) {
        self.health.max_health = self.unit_type.health;
        self.health.health = self.unit_type.health;
        self.vel.drag = self.unit_type.drag;
        self.hitbox.hit_size = self.unit_type.hit_size;
        if self.unit_type.flying {
            self.elevation = 1.0;
        }
    }

    /// Replaces the unit type, re-applying its defaults.
    pub fn set_type(&mut self, unit_type: Arc<UnitType>) {
        self.unit_type = unit_type;
        self.apply_type_defaults();
    }

    pub fn elevation(&self) -> f32 {
        self.elevation
    }

    /// Shared unit query exposed as an inherent method to avoid ambiguity
    /// between `Statusc` and `Unitc`, which are merged by Arc in Java.
    pub fn is_grounded(&self) -> bool {
        self.elevation < 0.001
    }

    pub fn is_flying(&self) -> bool {
        self.elevation >= 0.09
    }
}

impl Entityc for Unit {
    fn id(&self) -> i32 {
        self.entity.id
    }
    fn is_added(&self) -> bool {
        self.entity.added
    }
    fn set_added(&mut self, added: bool) {
        self.entity.added = added;
    }

    /// Java `@MethodPriority(-1)` velocity runs first, then the remaining
    /// component updates.
    fn update(&mut self) {
        self.unit_type.update(&mut self.elevation);
        self.update_velocity();
        self.update_statuses();
        self.update_items();
        self.update_hit_time();
        self.update_shield();
    }

    /// Generated `add()`: guard, group registration (done by `EntityGroup`),
    /// then the `HitboxComp.add()` override.
    fn add(&mut self) {
        if self.is_added() {
            return;
        }
        self.set_added(true);
        self.update_last_position();
    }
}

impl Posc for Unit {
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

impl Unitc for Unit {
    fn unit_type(&self) -> &UnitType {
        &self.unit_type
    }

    fn elevation(&self) -> f32 {
        self.elevation
    }
}

impl Velc for Unit {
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

impl Healthc for Unit {
    fn health(&self) -> f32 {
        self.health.health
    }
    fn set_health(&mut self, health: f32) {
        self.health.health = health;
    }
    fn max_health(&self) -> f32 {
        self.health.max_health
    }
    fn set_max_health(&mut self, max_health: f32) {
        self.health.max_health = max_health;
    }
    fn hit_time(&self) -> f32 {
        self.health.hit_time
    }
    fn set_hit_time(&mut self, hit_time: f32) {
        self.health.hit_time = hit_time;
    }
    fn dead(&self) -> bool {
        self.health.dead
    }
    fn set_dead(&mut self, dead: bool) {
        self.health.dead = dead;
    }

    fn absorb_damage(&mut self, amount: f32) -> f32 {
        Shieldc::absorb_damage(self, amount)
    }
}

impl Shieldc for Unit {
    fn shield(&self) -> f32 {
        self.shield.shield
    }
    fn set_shield(&mut self, shield: f32) {
        self.shield.shield = shield.max(0.0);
    }
    fn shield_alpha(&self) -> f32 {
        self.shield.shield_alpha
    }
    fn set_shield_alpha(&mut self, alpha: f32) {
        self.shield.shield_alpha = alpha;
    }
}

impl Rotc for Unit {
    fn rotation(&self) -> f32 {
        self.rot.rotation
    }
    fn set_rotation(&mut self, rotation: f32) {
        self.rot.rotation = rotation;
    }
}

impl Teamc for Unit {
    fn team(&self) -> &Arc<Team> {
        &self.team.team
    }
    fn set_team(&mut self, team: Arc<Team>) {
        self.team.team = team;
    }
}

impl Hitboxc for Unit {
    fn hitbox_comp(&self) -> &HitboxComp {
        &self.hitbox
    }
    fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
        &mut self.hitbox
    }
    /// Java `UnitComp.hitSize()` returns the imported field.
    fn hit_size(&self) -> f32 {
        self.hitbox.hit_size
    }
    /// Java `UnitComp.collision(Hitboxc other, float x, float y)`.
    fn collision(&mut self, _other: &mut dyn Hitboxc, _x: f32, _y: f32) {
        // TODO: `controller.hit(bullet)` + bullet-specific `hit` handling once
        // controllers and `BulletType` exist.
    }
    fn collides(&self, other: &dyn Hitboxc) -> bool {
        // Java `UnitComp.collides` -> `hittable()`.
        let _ = other;
        self.unit_type.hittable()
    }
    fn healthc_mut(&mut self) -> Option<&mut dyn Healthc> {
        Some(self)
    }
    fn collision_team(&self) -> Option<Arc<Team>> {
        Some(self.team.team.clone())
    }
    fn is_unit(&self) -> bool {
        true
    }
    /// Java `Unit.checkTarget(air, ground)` (simplified: type flags only).
    fn collision_check_target(&self, air: bool, ground: bool) -> bool {
        Unitc::team_targetable(self) && Unitc::check_target(self, air, ground)
    }
    fn hit_impulse(&mut self, x: f32, y: f32) {
        Physicsc::impulse(self, x, y);
    }
}

impl Physicsc for Unit {}

impl Itemsc for Unit {
    fn item_comp(&self) -> &ItemsComp {
        &self.items
    }
    fn item_comp_mut(&mut self) -> &mut ItemsComp {
        &mut self.items
    }
    fn item_capacity(&self) -> i32 {
        self.unit_type.item_capacity
    }
}

impl Ownerc for Unit {
    fn owner(&self) -> Option<i32> {
        self.owner.owner
    }
    fn set_owner(&mut self, owner: Option<i32>) {
        self.owner.owner = owner;
    }
}

impl StatusUnit for Unit {
    fn damage_pierce(&mut self, amount: f32) {
        Healthc::damage_pierce(self, amount);
    }
    fn damage(&mut self, amount: f32) {
        Healthc::damage(self, amount);
    }
    fn damage_continuous_pierce(&mut self, amount: f32) {
        Healthc::damage_continuous_pierce(self, amount);
    }
    fn heal(&mut self, amount: f32) {
        Healthc::heal(self, amount);
    }
    fn x(&self) -> f32 {
        self.pos.x
    }
    fn y(&self) -> f32 {
        self.pos.y
    }
    fn bounds(&self) -> f32 {
        self.hitbox.hit_size * 2.0
    }
}

impl Statusc for Unit {
    fn status_comp(&self) -> &StatusComp {
        &self.status
    }
    fn status_comp_mut(&mut self) -> &mut StatusComp {
        &mut self.status
    }
    fn unit_type(&self) -> &UnitType {
        &self.unit_type
    }
    /// Java `UnitComp.isGrounded()`.
    fn is_grounded(&self) -> bool {
        self.elevation < 0.001
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{Content, ContentLoader};
    use crate::entities::comp::{Healthc, Itemsc, Shieldc, Statusc};

    fn setup() -> (StatusEffects, Arc<Team>) {
        let mut loader = ContentLoader::new();
        let statuses = StatusEffects::load(&mut loader);
        loader.init();
        (statuses, crate::game::team(1).clone())
    }

    fn refs(s: &StatusEffects) -> StatusRefs {
        StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone())
    }

    fn unit(ty: UnitType, s: &StatusEffects, team: Arc<Team>) -> Unit {
        Unit::new(Arc::new(ty), team, refs(s))
    }

    #[test]
    fn type_defaults_are_applied() {
        let (s, team) = setup();
        let mut ty = UnitType::new("dagger");
        ty.health = 150.0;
        ty.hit_size = 8.0;
        ty.drag = 0.2;
        ty.setup();

        let u = unit(ty, &s, team);
        assert_eq!(u.max_health(), 150.0);
        assert_eq!(u.health(), 150.0);
        assert_eq!(u.hit_size(), 8.0);
        assert_eq!(u.drag(), 0.2);
        // Mathf.round(8*4, 10) = (32/10)*10 = 30
        assert_eq!(u.item_capacity(), 30);
        assert!(u.is_grounded());
        assert_eq!(u.bounds(), 16.0);
        assert_eq!(u.team().name, "sharded");
    }

    #[test]
    fn flying_type_sets_elevation() {
        let (s, team) = setup();
        let mut ty = UnitType::new("flare");
        ty.flying = true;
        ty.setup();

        let u = unit(ty, &s, team);
        assert_eq!(u.elevation(), 1.0);
        assert!(!u.is_grounded());
    }

    #[test]
    fn update_runs_component_lifecycle() {
        arc::util::Time::set_delta(1.0);
        let (s, team) = setup();
        let mut ty = UnitType::new("dagger");
        ty.setup();
        let mut u = unit(ty, &s, team);
        u.add();
        assert!(u.is_added());

        // Velocity integration moves the unit. Last-position tracking is done
        // by `EntityCollisions.updatePhysics` (Java `HitboxComp.update` is empty).
        u.vel_mut().set_xy(5.0, 0.0);
        u.update();
        assert_eq!(u.get_x(), 5.0);
        u.update_last_position();
        assert_eq!(u.hitbox.last_x, 5.0);
        assert_eq!(u.hitbox.delta_x, 5.0);

        // Status effects tick.
        u.apply_duration(&s.burning, 5.0);
        u.update();
        assert_eq!(u.get_duration(&s.burning), 4.0);

        // Items clamp to capacity and item time lerps.
        u.add_item_amount(
            &crate::content::items::Items::load(&mut ContentLoader::new()).copper,
            9999,
        );
        u.update();
        assert_eq!(u.items.stack.as_ref().unwrap().amount, u.item_capacity());
        assert!(u.items.item_time > 0.0);
    }

    #[test]
    fn health_and_status_damage_wire_through() {
        let (s, team) = setup();
        let mut ty = UnitType::new("dagger");
        ty.health = 100.0;
        ty.immunities.add(s.burning.id());
        ty.setup();
        let mut u = unit(ty, &s, team);

        u.apply_duration(&s.melting, 10.0); // 0.3 dmg/t
        u.update_statuses();
        assert!((u.health() - 99.7).abs() < 1e-5);

        // Immunities come from the unit type.
        assert!(u.is_immune(&s.burning));
        assert!(!u.is_immune(&s.melting));

        // Both `Healthc` and `StatusUnit` expose `damage`; qualify the call.
        Healthc::damage(&mut u, 1000.0);
        assert!(u.dead());
        assert!(!u.is_added());
    }

    #[test]
    fn shield_absorbs_damage_before_health_and_fades() {
        let (s, team) = setup();
        let mut ty = UnitType::new("shielded");
        ty.health = 100.0;
        ty.setup();
        let mut u = unit(ty, &s, team);
        u.set_shield(25.0);

        Healthc::damage(&mut u, 10.0);
        assert_eq!(u.health(), 100.0);
        assert_eq!(u.shield(), 15.0);
        assert_eq!(u.shield_alpha(), 1.0);

        Healthc::damage_pierce(&mut u, 20.0);
        assert_eq!(u.health(), 95.0);
        assert_eq!(u.shield(), 0.0);

        arc::util::Time::set_delta(1.0);
        u.update_shield();
        assert!((u.shield_alpha() - 14.0 / 15.0).abs() < 1e-6);
    }
}
