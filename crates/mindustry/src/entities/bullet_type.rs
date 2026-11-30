//! Mirrors `mindustry.entities.bullet.BulletType` — **partial**.
//!
//! Only the simulation-relevant fields are ported. Effects, sounds, sprites,
//! frags, splash damage, homing/weaving/trails, puddles, lightning and building
//! interaction are TODO (they need `Effect`/`Fx`, `Sound`, `world`).
//!
//! `hitEntity` covers armor handling, lifesteal, knockback and
//! [`BulletType::handle_pierce`]; applying `status` needs the concrete `Unit`
//! (TODO).

use std::any::Any;
use std::sync::Arc;

use arc::graphics::Color;
use arc::math::Mathf;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent};
use crate::r#type::StatusEffect;

use super::{Bullet, Hitboxc};

/// A bullet type.
pub struct BulletType {
    base: ContentBase,
    pub name: String,

    /// Lifetime in ticks.
    pub lifetime: f32,
    /// Min/max multipliers for lifetime applied when spawned.
    pub life_scale_rand_min: f32,
    pub life_scale_rand_max: f32,
    /// Speed in units/tick.
    pub speed: f32,
    /// Min/max multipliers for velocity applied when spawned.
    pub velocity_scale_rand_min: f32,
    pub velocity_scale_rand_max: f32,
    /// Direct damage dealt on hit.
    pub damage: f32,
    /// Hitbox size.
    pub hit_size: f32,
    /// Clipping hitbox.
    pub draw_size: f32,
    /// Angle offset applied when spawned.
    pub angle_offset: f32,
    pub random_angle_offset: f32,
    /// Drag as fraction of velocity.
    pub drag: f32,
    /// Acceleration per frame.
    pub accel: f32,

    /// Whether to pierce units.
    pub pierce: bool,
    /// Whether to pierce buildings.
    pub pierce_building: bool,
    /// Maximum # of pierced objects.
    pub pierce_cap: i32,
    /// Multiplier of damage decreased per health pierced.
    pub pierce_damage_factor: f32,
    /// If positive, limits non-splash damage to a fraction of max health.
    pub max_damage_fraction: f32,
    /// If false, this bullet isn't removed after `pierce_cap` is exceeded.
    pub remove_after_pierce: bool,
    /// Make the bullet vanish immediately after being created.
    pub instant_disappear: bool,

    /// Whether this bullet collides with entities at all.
    pub collides: bool,
    /// Whether this bullet collides with tiles.
    pub collides_tiles: bool,
    /// Whether this bullet collides with its own team's blocks.
    pub collides_team: bool,
    pub collides_air: bool,
    pub collides_ground: bool,

    /// Whether the hit ignores armor.
    pub pierce_armor: bool,
    /// Multiplier applied to armor on hit.
    pub armor_multiplier: f32,
    /// Knockback in velocity.
    pub knockback: f32,
    /// Should knockback follow the bullet's direction.
    pub impact: bool,
    /// Heals instead of damaging when > 0 (flat amount).
    pub heal_amount: f32,
    /// Heals as a percentage of max health.
    pub heal_percent: f32,
    /// Fraction of damage dealt returned as healing to the owner.
    pub lifesteal: f32,
    /// Status effect applied on hit.
    pub status: Option<Arc<StatusEffect>>,
    /// Status duration for the hit status.
    pub status_duration: f32,
    /// Chance of applying the status.
    pub status_chance: f32,
    /// Whether the bullet sticks to its target.
    pub sticky: bool,
    /// How much lifetime a sticky bullet gains on sticking.
    pub sticky_extra_lifetime: f32,
    /// Tint color for effects.
    pub hit_color: Color,
}

impl std::fmt::Debug for BulletType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BulletType").field("name", &self.name).field("id", &self.id()).finish()
    }
}

impl BulletType {
    pub fn new(name: impl Into<String>) -> Self {
        BulletType {
            base: ContentBase::new(),
            name: name.into(),
            lifetime: 40.0,
            life_scale_rand_min: 1.0,
            life_scale_rand_max: 1.0,
            speed: 1.0,
            velocity_scale_rand_min: 1.0,
            velocity_scale_rand_max: 1.0,
            damage: 1.0,
            hit_size: 4.0,
            draw_size: 40.0,
            angle_offset: 0.0,
            random_angle_offset: 0.0,
            drag: 0.0,
            accel: 0.0,
            pierce: false,
            pierce_building: false,
            pierce_cap: -1,
            pierce_damage_factor: 0.0,
            max_damage_fraction: -1.0,
            remove_after_pierce: true,
            instant_disappear: false,
            collides: true,
            collides_tiles: true,
            collides_team: false,
            collides_air: true,
            collides_ground: true,
            pierce_armor: false,
            armor_multiplier: 1.0,
            knockback: 0.0,
            impact: false,
            heal_amount: 0.0,
            heal_percent: 0.0,
            lifesteal: 0.0,
            status: None,
            status_duration: 0.0,
            status_chance: 1.0,
            sticky: false,
            sticky_extra_lifetime: 0.0,
            hit_color: Color::WHITE,
        }
    }

    /// Whether this bullet heals instead of damaging.
    pub fn heals(&self) -> bool {
        self.heal_amount != 0.0 || self.heal_percent != 0.0
    }

    /// Mirrors `BulletType.init(Bullet)` for the ported subset.
    pub fn init(&self, b: &mut Bullet) {
        if self.instant_disappear {
            b.timed.time = b.timed.lifetime + 1.0;
        }
    }

    /// Mirrors `BulletType.update(Bullet)` for the ported subset.
    pub fn update(&self, _b: &mut Bullet) {
        // TODO: trail, homing, weaving, interval bullets.
    }

    /// Mirrors `BulletType.hitEntity(Bullet, Hitboxc, float)`.
    pub fn hit_entity(&self, b: &mut Bullet, entity: &mut dyn Hitboxc, health: f32) {
        let mut health = health;

        if entity.healthc_mut().is_some() {
            let mut damage = crate::entities::comp::Damagec::damage(b);
            let shield = 0.0; // TODO: `Shieldc`
            if self.max_damage_fraction > 0.0 {
                let cap = entity
                    .healthc_mut()
                    .map(|h| h.max_health() * self.max_damage_fraction)
                    .unwrap_or(0.0)
                    + shield;
                damage = damage.min(cap);
                health = health.min(cap);
            } else {
                health += shield;
            }

            if self.lifesteal > 0.0 && b.owner.owner.is_some() {
                let result =
                    entity.healthc_mut().map(|h| h.health().min(damage).max(0.0)).unwrap_or(0.0);
                b.pending_heal = result * self.lifesteal;
            }

            if let Some(h) = entity.healthc_mut() {
                if self.pierce_armor {
                    h.damage_pierce(damage);
                } else if self.armor_multiplier != 1.0 {
                    h.damage_armor_mult(damage, self.armor_multiplier);
                } else {
                    h.damage(damage);
                }
            }
        }

        if entity.is_unit() && self.knockback != 0.0 {
            let mut angle;
            if self.impact {
                angle = b.rotation();
                if self.knockback < 0.0 {
                    angle += 180.0;
                }
            } else {
                let dx = entity.get_x() - b.pos.x;
                let dy = entity.get_y() - b.pos.y;
                angle = Mathf::angle(dx, dy);
            }
            let amount = self.knockback * 80.0;
            entity.hit_impulse(Mathf::cos_deg(angle) * amount, Mathf::sin_deg(angle) * amount);
        }

        self.handle_pierce(b, health, b.pos.x, b.pos.y);
    }

    /// Mirrors `BulletType.handlePierce(Bullet, float, float, float)`.
    pub fn handle_pierce(&self, b: &mut Bullet, initial_health: f32, _x: f32, _y: f32) {
        if self.pierce_damage_factor > 0.0 {
            crate::entities::comp::Damagec::set_damage(b, crate::entities::comp::Damagec::damage(b) - initial_health * self.pierce_damage_factor);
        }
        if self.remove_after_pierce && crate::entities::comp::Damagec::damage(b) <= 0.0 {
            b.hit = true;
            b.remove_bullet();
        }
    }

    /// Mirrors `BulletType.despawned(Bullet)` (effects omitted).
    pub fn despawned(&self, _b: &mut Bullet) {}

    /// Mirrors `BulletType.removed(Bullet)` (frags/trails omitted).
    pub fn removed(&self, _b: &mut Bullet) {}

    /// Mirrors `BulletType.damageMultiplier(Bullet)`; game rules are not ported.
    pub fn damage_multiplier(&self, _b: &Bullet) -> f32 {
        1.0
    }

    /// Mirrors `BulletType.testCollision(Bullet, Building)` — buildings are not
    /// ported, so there is never a collision.
    pub fn test_collision_building(&self, _b: &Bullet) -> bool {
        false
    }
}

impl Content for BulletType {
    fn content_type(&self) -> ContentType {
        ContentType::Bullet
    }
    fn id(&self) -> i16 {
        self.base.id()
    }
    fn set_id(&self, id: i16) {
        self.base.set_id(id);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_mappable(&self) -> Option<&dyn MappableContent> {
        Some(self)
    }
    fn is_removed(&self) -> bool {
        self.base.removed()
    }
}

impl MappableContent for BulletType {
    fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::Content;

    #[test]
    fn defaults_match_java() {
        let t = BulletType::new("basic");
        assert_eq!(t.lifetime, 40.0);
        assert_eq!(t.speed, 1.0);
        assert_eq!(t.damage, 1.0);
        assert_eq!(t.hit_size, 4.0);
        assert!(t.collides && t.collides_tiles && t.collides_air && t.collides_ground);
        assert!(!t.pierce && !t.collides_team);
        assert_eq!(t.armor_multiplier, 1.0);
        assert_eq!(t.pierce_cap, -1);
        assert!(!t.heals());
    }

    #[test]
    fn ids_are_assigned_by_loader() {
        let mut loader = crate::ctype::ContentLoader::new();
        let a = Arc::new(BulletType::new("a"));
        let b = Arc::new(BulletType::new("b"));
        loader.handle_content(a.clone());
        loader.handle_content(b.clone());
        assert_eq!(a.id(), 0);
        assert_eq!(b.id(), 1);
        assert_eq!(loader.get_by(ContentType::Bullet).len(), 2);
    }
}
