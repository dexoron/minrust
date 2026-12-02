//! Mirrors `mindustry.entities.comp.HealthComp`; generated interface `Healthc`.

use arc::util::Time;

use super::super::Entityc;

/// The static hit duration used by `HealthComp`.
pub const HIT_DURATION: f32 = 9.0;

/// Health interface (generated `Healthc`). All of the original component logic
/// lives here as provided methods; entities only supply the field accessors.
pub trait Healthc: Entityc {
    fn health(&self) -> f32;
    fn set_health(&mut self, health: f32);
    fn max_health(&self) -> f32;
    fn set_max_health(&mut self, max_health: f32);
    fn hit_time(&self) -> f32;
    fn set_hit_time(&mut self, hit_time: f32);
    fn dead(&self) -> bool;
    fn set_dead(&mut self, dead: bool);

    /// Components such as `ShieldComp` may consume damage before health.
    fn absorb_damage(&mut self, amount: f32) -> f32 {
        amount
    }

    /// Implemented by other components.
    fn killed(&mut self) {}

    fn is_valid(&self) -> bool {
        !self.dead() && self.is_added()
    }

    fn healthf(&self) -> f32 {
        self.health() / self.max_health()
    }

    /// The per-tick hit-time update (Java `HealthComp.update()`).
    fn update_hit_time(&mut self) {
        self.set_hit_time(self.hit_time() - Time::delta() / HIT_DURATION);
    }

    fn kill(&mut self) {
        if self.dead() {
            return;
        }
        self.set_health(self.health().min(0.0));
        self.set_dead(true);
        self.killed();
        self.remove();
    }

    /// Full-heal (Java `heal()` with no args).
    fn heal_full(&mut self) {
        self.set_dead(false);
        self.set_health(self.max_health());
    }

    fn damaged(&self) -> bool {
        self.health() < self.max_health() - 0.001
    }

    /// Damage and pierce armor.
    fn damage_pierce(&mut self, amount: f32) {
        let remaining = self.absorb_damage(amount);
        self.damage_after_absorption(remaining);
    }

    fn damage_pierce_effect(&mut self, amount: f32, _with_effect: bool) {
        self.damage(amount);
    }

    /// Damage and multiply armor received.
    fn damage_armor_mult(&mut self, amount: f32, _armor_mult: f32) {
        self.damage(amount);
    }

    fn damage_armor_mult_effect(&mut self, amount: f32, _armor_mult: f32, _with_effect: bool) {
        self.damage(amount);
    }

    fn damage(&mut self, amount: f32) {
        let remaining = self.absorb_damage(amount);
        self.damage_after_absorption(remaining);
    }

    fn damage_after_absorption(&mut self, amount: f32) {
        if self.health().is_nan() {
            self.set_health(0.0);
        }
        self.set_health(self.health() - amount);
        self.set_hit_time(1.0);
        if self.health() <= 0.0 && !self.dead() {
            self.kill();
        }
    }

    fn damage_effect(&mut self, amount: f32, with_effect: bool) {
        let pre = self.hit_time();
        self.damage(amount);
        if !with_effect {
            self.set_hit_time(pre);
        }
    }

    fn damage_continuous(&mut self, amount: f32) {
        let with_effect = self.hit_time() <= -10.0 + HIT_DURATION;
        self.damage_effect(amount * Time::delta(), with_effect);
    }

    fn damage_continuous_pierce(&mut self, amount: f32) {
        let with_effect = self.hit_time() <= -20.0 + HIT_DURATION;
        self.damage_pierce_effect(amount * Time::delta(), with_effect);
    }

    fn clamp_health(&mut self) {
        let h = self.health().min(self.max_health());
        self.set_health(if h.is_nan() { 0.0 } else { h });
    }

    /// Heals by a flat amount.
    fn heal(&mut self, amount: f32) {
        self.set_health(self.health() + amount);
        self.clamp_health();
    }

    /// Heals by a 0-1 fraction of max health.
    fn heal_fract(&mut self, amount: f32) {
        self.heal(amount * self.max_health());
    }
}

/// The fields owned by `HealthComp`.
#[derive(Debug, Clone, Copy)]
pub struct HealthComp {
    pub health: f32,
    pub hit_time: f32,
    pub max_health: f32,
    pub dead: bool,
}

impl HealthComp {
    pub fn new() -> Self {
        HealthComp {
            health: 0.0,
            hit_time: 0.0,
            max_health: 1.0,
            dead: false,
        }
    }
}

impl Default for HealthComp {
    fn default() -> Self {
        HealthComp::new()
    }
}
