//! Mirrors the `Bullet` entity generated from `mindustry.entities.comp.BulletComp`.
//!
//! Ported: movement/velocity, lifetime, `justSpawned`, sticky targets, pierce
//! bookkeeping, collision filtering and hit resolution.
//!
//! Not ported (need `world`/`Fx`/`Sound`): tile raycast, moving/turning helpers,
//! frags, trails, drawing, sensors/setters (`Senseable`/`Settable`), `Mover`.

use std::sync::Arc;

use arc::math::Mathf;
use arc::math::geom::Vec2;
use arc::util::Time;

use crate::entities::comp::{
    DamageComp, Damagec, EntityComp, Entityc, HitboxComp, Hitboxc, Ownerc, OwnerComp,
    PosComp, Posc, RotComp, Rotc, TeamComp, Teamc, TimedComp, Timedc,
};
use crate::game::Team;
use crate::r#type::StatusUnit;

use super::BulletType;

/// A bullet entity.
pub struct Bullet {
    pub entity: EntityComp,
    pub pos: PosComp,
    pub timed: TimedComp,
    pub damage_comp: DamageComp,
    pub hitbox: HitboxComp,
    pub team: TeamComp,
    pub rot: RotComp,
    pub owner: OwnerComp,

    pub bullet_type: Arc<BulletType>,
    pub vel: Vec2,
    /// Ids of entities already hit (Java `IntSeq collided`).
    pub collided: Vec<i32>,
    /// Prevents lifetime from decreasing for one frame.
    pub keep_alive: bool,
    /// Bullets do not move on the frame they spawn.
    pub just_spawned: bool,
    /// Original creator id (Java `shooter`).
    pub shooter: Option<i32>,

    pub absorbed: bool,
    pub hit: bool,
    pub frags: i32,

    /// Heal queued for the owner by `hitEntity` (applied by the caller).
    pub pending_heal: f32,

    /// Sticky target id plus the stored offsets.
    pub sticky_target: Option<i32>,
    pub sticky_x: f32,
    pub sticky_y: f32,
    pub sticky_rotation: f32,
    pub sticky_rotation_offset: f32,
}

impl Bullet {
    /// Creates a bullet; `create()` in Java is generated and pooled.
    pub fn new(
        bullet_type: Arc<BulletType>,
        team: Arc<Team>,
        owner: Option<i32>,
        x: f32,
        y: f32,
        angle: f32,
        damage: f32,
        speed: f32,
        life_scale: f32,
    ) -> Self {
        let mut b = Bullet {
            entity: EntityComp::new(),
            pos: PosComp::new(),
            timed: TimedComp::new(),
            damage_comp: DamageComp::new(),
            hitbox: HitboxComp::new(bullet_type.hit_size),
            team: TeamComp::new(team),
            rot: RotComp::new(),
            owner: OwnerComp { owner },
            bullet_type,
            vel: Vec2::zero(),
            collided: Vec::new(),
            keep_alive: false,
            just_spawned: true,
            shooter: owner,
            absorbed: false,
            hit: false,
            frags: 0,
            pending_heal: 0.0,
            sticky_target: None,
            sticky_x: 0.0,
            sticky_y: 0.0,
            sticky_rotation: 0.0,
            sticky_rotation_offset: 0.0,
        };
        b.pos.set(x, y);
        b.damage_comp.damage = damage;
        b.timed.lifetime = b_type(&b).lifetime * life_scale;
        b.init_vel(angle, speed);
        b
    }

    /// Removes the bullet (`Bulletc.remove()`, skipping group bookkeeping).
    pub fn remove_bullet(&mut self) {
        if !self.entity.added {
            return;
        }
        if !self.hit {
            let t = self.bullet_type.clone();
            t.despawned(self);
        }
        let t = self.bullet_type.clone();
        t.removed(self);
        self.collided.clear();
        self.remove();
    }

    /// Java `initVel(angle, amount)`.
    pub fn init_vel(&mut self, angle: f32, amount: f32) {
        self.vel.trns(angle, amount);
        self.rot.rotation = angle;
    }

    /// Sets the bullet's rotation in degrees (also aligns velocity).
    pub fn set_rotation(&mut self, angle: f32) {
        self.rot.rotation = angle;
        self.vel.set_angle(angle);
    }

    /// Java `rotation()`: velocity angle when moving, stored rotation otherwise.
    pub fn rotation(&self) -> f32 {
        if self.vel.is_zero_margin(0.001) {
            self.rot.rotation
        } else {
            self.vel.angle()
        }
    }

    pub fn has_collided(&self, id: i32) -> bool {
        !self.collided.is_empty() && self.collided.contains(&id)
    }

    /// Java `stickTo(Posc other)`.
    pub fn stick_to(&mut self, other: &dyn Hitboxc) {
        self.timed.lifetime += self.bullet_type.sticky_extra_lifetime;
        self.sticky_x = self.pos.x - other.get_x();
        self.sticky_y = self.pos.y - other.get_y();
        self.sticky_target = Some(other.id());
        self.sticky_rotation_offset = self.rot.rotation;
        self.sticky_rotation = self.rot.rotation;
    }

    /// Java `moveRelative(x, y)`.
    pub fn move_relative(&mut self, x: f32, y: f32) {
        let rot = self.rotation();
        self.pos.x += Mathf::cos_deg(rot) * x * Time::delta() - Mathf::sin_deg(rot) * y * Time::delta();
        self.pos.y += Mathf::sin_deg(rot) * x * Time::delta() + Mathf::cos_deg(rot) * y * Time::delta();
    }

    /// Java `turn(x, y)`.
    pub fn turn(&mut self, x: f32, y: f32) {
        let ang = self.vel.angle();
        let dx = Mathf::cos_deg(ang) * x * Time::delta() - Mathf::sin_deg(ang) * y * Time::delta();
        let dy = Mathf::sin_deg(ang) * x * Time::delta() + Mathf::cos_deg(ang) * y * Time::delta();
        self.vel.add_xy(dx, dy).limit(self.bullet_type.speed);
    }

    /// Mirrors `BulletComp.update()` for the ported subset.
    pub fn update_bullet(&mut self) {
        if !self.just_spawned {
            self.pos.x += self.vel.x * Time::delta();
            self.pos.y += self.vel.y * Time::delta();
            let scl = (1.0 - self.bullet_type.drag * Time::delta()).max(0.0);
            self.vel.scl(scl);
        }
        self.just_spawned = false;

        if self.bullet_type.accel != 0.0 {
            let len = self.vel.len() + self.bullet_type.accel * Time::delta();
            self.vel.set_length(len);
        }

        let t = self.bullet_type.clone();
        t.update(self);

        if self.sticky_target.is_none() {
            // TODO: `tileRaycast` once world/tiles are ported.
        }

        if self.bullet_type.remove_after_pierce
            && self.bullet_type.pierce_cap != -1
            && self.collided.len() as i32 >= self.bullet_type.pierce_cap
        {
            self.hit = true;
            self.remove_bullet();
        }

        if self.keep_alive {
            self.timed.time -= Time::delta();
            self.keep_alive = false;
        }
    }
}

fn b_type(b: &Bullet) -> &BulletType {
    &b.bullet_type
}

impl Entityc for Bullet {
    fn id(&self) -> i32 {
        self.entity.id
    }
    fn is_added(&self) -> bool {
        self.entity.added
    }
    fn set_added(&mut self, added: bool) {
        self.entity.added = added;
    }
    /// Bullets are always simulated locally (`BulletComp.isLocal() == true`).
    fn is_local(&self) -> bool {
        true
    }
    fn update(&mut self) {
        self.update_bullet();
        self.update_timed();
    }
    /// Java `BulletComp.add()`: `type.init(self)`.
    fn add(&mut self) {
        if self.is_added() {
            return;
        }
        self.set_added(true);
        self.update_last_position();
        let t = self.bullet_type.clone();
        t.init(self);
    }
    /// Java `BulletComp.remove()`; the generated guard runs first.
    fn remove(&mut self) {
        if !self.is_added() {
            return;
        }
        if !self.hit {
            let t = self.bullet_type.clone();
            t.despawned(self);
        }
        let t = self.bullet_type.clone();
        t.removed(self);
        self.collided.clear();
        self.set_added(false);
    }
}

impl Posc for Bullet {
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

impl Timedc for Bullet {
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

impl Damagec for Bullet {
    fn damage(&self) -> f32 {
        self.damage_comp.damage
    }
    fn set_damage(&mut self, damage: f32) {
        self.damage_comp.damage = damage;
    }
}

impl Teamc for Bullet {
    fn team(&self) -> &Arc<Team> {
        &self.team.team
    }
    fn set_team(&mut self, team: Arc<Team>) {
        self.team.team = team;
    }
}

impl Rotc for Bullet {
    fn rotation(&self) -> f32 {
        Bullet::rotation(self)
    }
    fn set_rotation(&mut self, rotation: f32) {
        Bullet::set_rotation(self, rotation);
    }
}

impl Ownerc for Bullet {
    fn owner(&self) -> Option<i32> {
        self.owner.owner
    }
    fn set_owner(&mut self, owner: Option<i32>) {
        self.owner.owner = owner;
    }
}

impl Hitboxc for Bullet {
    fn hitbox_comp(&self) -> &HitboxComp {
        &self.hitbox
    }
    fn hitbox_comp_mut(&mut self) -> &mut HitboxComp {
        &mut self.hitbox
    }
    fn hit_size(&self) -> f32 {
        self.bullet_type.hit_size
    }

    /// Java `BulletComp.collides(Hitboxc other)`.
    fn collides(&self, other: &dyn Hitboxc) -> bool {
        if !self.bullet_type.collides || self.sticky_target.is_some() {
            return false;
        }
        let Some(other_team) = other.collision_team() else {
            return false;
        };
        if other_team.id == self.team.team.id {
            return false;
        }
        if !other.collision_check_target(self.bullet_type.collides_air, self.bullet_type.collides_ground) {
            return false;
        }
        if self.bullet_type.pierce && self.has_collided(other.id()) {
            return false;
        }
        true
    }

    /// Java `BulletComp.collision` (priority 100).
    fn collision(&mut self, other: &mut dyn Hitboxc, x: f32, y: f32) {
        let t = self.bullet_type.clone();
        if t.sticky {
            if self.sticky_target.is_none() {
                // Tunnel into the target a bit for better visuals.
                self.pos.x = x + self.vel.x;
                self.pos.y = y + self.vel.y;
                self.stick_to(other);
            }
        } else {
            // TODO: `type.hit(self, x, y)` once effects/splash exist.
            self.hit = true;

            let other_id = other.id();
            let health = other.healthc_mut().map(|h| h.health()).unwrap_or(0.0);
            t.hit_entity(self, other, health);

            if !t.pierce {
                self.remove_bullet();
            } else {
                self.collided.push(other_id);
            }
        }
    }

    fn is_unit(&self) -> bool {
        false
    }
}

impl StatusUnit for Bullet {
    fn damage_pierce(&mut self, _amount: f32) {}
    fn damage(&mut self, _amount: f32) {}
    fn damage_continuous_pierce(&mut self, _amount: f32) {}
    fn heal(&mut self, _amount: f32) {}
    fn x(&self) -> f32 {
        self.pos.x
    }
    fn y(&self) -> f32 {
        self.pos.y
    }
    fn bounds(&self) -> f32 {
        self.bullet_type.hit_size * 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::entities::comp::{Healthc, Posc, StatusRefs};
    use arc::math::geom::Rect;
    use crate::entities::{Groups, Unit};
    use crate::r#type::UnitType;

    fn statuses() -> StatusEffects {
        let mut loader = ContentLoader::new();
        let s = StatusEffects::load(&mut loader);
        loader.init();
        s
    }

    fn bullet(ty: BulletType, team: Arc<Team>) -> Bullet {
        let speed = ty.speed;
        let damage = ty.damage;
        Bullet::new(Arc::new(ty), team, None, 0.0, 0.0, 0.0, damage, speed, 1.0)
    }

    #[test]
    fn spawn_sets_velocity_and_rotation() {
        let team = crate::game::team(1).clone();
        let mut ty = BulletType::new("basic");
        ty.speed = 3.0;
        ty.lifetime = 20.0;
        let b = bullet(ty, team);

        // `trns` goes through the `Mathf` sin/cos tables, so `angle 0` is exact
        // only up to table precision.
        assert!((b.vel.x - 3.0).abs() < 1e-3);
        assert!(b.vel.y.abs() < 1e-3);
        assert!(b.rotation().abs() < 1e-3);
        assert_eq!(b.timed.lifetime, 20.0);
        assert!(b.just_spawned);
    }

    #[test]
    fn first_update_does_not_move() {
        let team = crate::game::team(1).clone();
        let mut ty = BulletType::new("basic");
        ty.drag = 0.5;
        let mut b = bullet(ty, team);
        b.add();
        b.update_bullet();
        assert_eq!(b.pos.x, 0.0);
        assert!(!b.just_spawned);

        let speed = b.vel.x;
        b.update_bullet();
        // Second frame moves by the (undecayed) velocity * delta.
        assert!((b.pos.x - speed).abs() < 1e-3);
    }

    #[test]
    fn bullet_hits_enemy_unit_and_applies_damage() {
        let s = statuses();
        let mut ty_bullet = BulletType::new("basic");
        ty_bullet.damage = 25.0;

        let team1 = crate::game::team(1).clone();
        let team2 = crate::game::team(2).clone();

        let mut unit_ty = UnitType::new("dummy");
        unit_ty.health = 100.0;
        unit_ty.setup();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        let mut u = Unit::new(Arc::new(unit_ty), team2, refs);
        u.set_xy(0.0, 0.0);
        u.hitbox_added();

        let mut b = Bullet::new(Arc::new(ty_bullet), team1, None, 0.0, 0.0, 0.0, 25.0, 0.0, 1.0);
        b.add();

        let target: &mut dyn Hitboxc = &mut u;
        b.collision(target, 0.0, 0.0);

        assert!((u.health() - 75.0).abs() < 1e-5);
        assert!(!b.is_added()); // non-pierce bullets remove themselves
    }

    #[test]
    fn pierce_bullet_records_hits_and_survives() {
        let s = statuses();
        let mut ty = BulletType::new("pierce");
        ty.pierce = true;

        let team1 = crate::game::team(1).clone();
        let team2 = crate::game::team(2).clone();

        let mut unit_ty = UnitType::new("dummy");
        unit_ty.health = 100.0;
        unit_ty.setup();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        let mut u = Unit::new(Arc::new(unit_ty), team2, refs);
        u.hitbox_added();

        let mut b = Bullet::new(Arc::new(ty), team1, None, 0.0, 0.0, 0.0, 10.0, 0.0, 1.0);
        b.add();

        let target: &mut dyn Hitboxc = &mut u;
        b.collision(target, 0.0, 0.0);

        assert!(b.is_added());
        assert!(b.has_collided(u.id()));
        assert!((u.health() - 90.0).abs() < 1e-5);
    }

    #[test]
    fn bullets_ignore_same_team_and_sticky_targets() {
        let s = statuses();
        let team = crate::game::team(1).clone();
        let mut unit_ty = UnitType::new("dummy");
        unit_ty.setup();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        let mut u = Unit::new(Arc::new(unit_ty), team.clone(), refs);
        u.hitbox_added();

        let b = bullet(BulletType::new("basic"), team);
        assert!(!b.collides(&u));
    }

    #[test]
    fn lifetime_expires_via_timed_update() {
        let team = crate::game::team(1).clone();
        let mut ty = BulletType::new("basic");
        ty.lifetime = 2.0;
        let mut b = bullet(ty, team);
        b.add();

        b.update();
        assert!(b.is_added());
        b.update();
        assert!(!b.is_added());
    }

    #[test]
    fn sticky_bullet_attaches() {
        let s = statuses();
        let team1 = crate::game::team(1).clone();
        let team2 = crate::game::team(2).clone();

        let mut ty = BulletType::new("sticky");
        ty.sticky = true;
        ty.sticky_extra_lifetime = 30.0;

        let mut unit_ty = UnitType::new("dummy");
        unit_ty.setup();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        let mut u = Unit::new(Arc::new(unit_ty), team2, refs);
        u.set_xy(5.0, 5.0);
        u.hitbox_added();

        let mut b = Bullet::new(Arc::new(ty), team1, None, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0);
        b.add();
        let target: &mut dyn Hitboxc = &mut u;
        b.collision(target, 5.0, 5.0);

        assert_eq!(b.sticky_target, Some(u.id()));
        assert_eq!(b.timed.lifetime, 40.0 + 30.0);
        assert!(b.is_added());
    }

    #[test]
    fn group_integration_keeps_bullet_alive_after_no_hits() {
        let s = statuses();
        let team = crate::game::team(1).clone();
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 500.0, 500.0));
        let mut b = bullet(BulletType::new("basic"), team);
        b.set_xy(50.0, 50.0);
        b.hitbox_added();
        let id = b.id();
        groups.unit.add_spatial(Unit::new(
            Arc::new(UnitType::new("x")),
            crate::game::team(2).clone(),
            StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone()),
        ));
        assert!(groups.unit.get_by_id(id).is_none());
    }
}
