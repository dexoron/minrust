//! Mirrors `mindustry.entities.comp.StatusComp`; generated interface `Statusc`.
//!
//! Java reads the global content statics `StatusEffects.none/boss/dynamic`; this
//! port uses explicit [`StatusRefs`] instead (content registration is explicit).
//!
//! Stubs / TODOs until their systems are ported:
//! - `state.isCampaign()` unlock on apply (no game state yet);
//! - `floorOn().status` / `statusDuration` ([`Statusc::status_floor`], no world);
//! - `StatusEffect.effect`/`applyEffect`/`draw` visuals (`Fx`);
//! - `Tmp.c1` scratch color ([`Statusc::status_color`] returns a new [`Color`]).

use std::sync::Arc;

use arc::graphics::Color;
use arc::structs::{Bits, Seq};
use arc::util::pooling::Pools;
use arc::util::Time;

use crate::ctype::Content;
use crate::r#type::{StatusEffect, StatusEntry, StatusUnit, UnitType};
use crate::VARS_TILESIZE;

use super::health_comp::Healthc;
use super::pos_comp::Posc;

/// The special effects `StatusComp` refers to.
///
/// Java reads `StatusEffects.none`, `.boss` and `.dynamic` from the global
/// content registry; here they are supplied explicitly when a unit is created.
#[derive(Clone, Debug)]
pub struct StatusRefs {
    pub none: Arc<StatusEffect>,
    pub boss: Arc<StatusEffect>,
    pub dynamic: Arc<StatusEffect>,
}

impl StatusRefs {
    pub fn new(
        none: Arc<StatusEffect>,
        boss: Arc<StatusEffect>,
        dynamic: Arc<StatusEffect>,
    ) -> Self {
        StatusRefs { none, boss, dynamic }
    }
}

/// Status interface (generated `Statusc`).
pub trait Statusc: Posc + Healthc + StatusUnit {
    fn status_comp(&self) -> &StatusComp;
    fn status_comp_mut(&mut self) -> &mut StatusComp;

    /// The unit's type (`@Import UnitType type`).
    fn unit_type(&self) -> &UnitType;

    /// `isGrounded()` — implemented by the movement/unit components.
    fn is_grounded(&self) -> bool;

    /// Java `floorOn().status` and `floorOn().statusDuration`.
    ///
    /// TODO: needs `world`/tile floors; defaults to no floor status.
    fn status_floor(&self) -> Option<(Arc<StatusEffect>, f32)> {
        None
    }

    /// Applies a status effect for 1 tick (for permanent effects).
    fn apply(&mut self, effect: &Arc<StatusEffect>)
    where
        Self: Sized,
    {
        self.apply_duration(effect, 1.0);
    }

    /// Adds a status effect to this unit.
    fn apply_duration(&mut self, effect: &Arc<StatusEffect>, duration: f32)
    where
        Self: Sized,
    {
        self.apply_status(effect, duration, false);
    }

    fn get_duration(&self, effect: &Arc<StatusEffect>) -> f32 {
        match self.status_comp().statuses.find(|e| same_effect(e.effect.as_ref(), effect)) {
            Some(entry) => entry.time,
            None => 0.0,
        }
    }

    fn set_duration(&mut self, effect: &Arc<StatusEffect>, duration: f32)
    where
        Self: Sized,
    {
        self.apply_status(effect, duration, true);
    }

    /// Java `applyStatus(effect, duration, shorten)`.
    fn apply_status(&mut self, effect: &Arc<StatusEffect>, duration: f32, shorten: bool)
    where
        Self: Sized,
    {
        // Don't apply empty or immune effects.
        if Arc::ptr_eq(effect, &self.status_comp().refs.none) || self.is_immune(effect) {
            return;
        }

        if shorten && duration == 0.0 {
            if self.has_effect(effect) {
                self.unapply(effect);
            }
            return;
        }

        // TODO: `if(state.isCampaign()) effect.unlock();` — no game state yet.

        if !self.status_comp().statuses.is_empty() {
            for i in 0..self.status_comp().statuses.size() {
                let same = {
                    let entry = self.status_comp().statuses.get(i);
                    same_effect(entry.effect.as_ref(), effect)
                };

                if same {
                    let time = {
                        let c = self.status_comp_mut();
                        let entry = c.statuses.get_mut(i);
                        entry.time = if shorten { duration } else { entry.time.max(duration) };
                        entry.time
                    };
                    effect.applied(self, time, true);
                    return;
                }

                // Take the entry out so `self` (as `StatusUnit`) can be passed
                // to the transition handler without aliasing it.
                let mut entry = self.status_comp_mut().statuses.remove(i);
                let reacted = match entry.effect.clone() {
                    Some(current) => current.apply_transition(self, effect.id(), &mut entry, duration),
                    None => false,
                };
                self.status_comp_mut().statuses.insert(i, entry);
                if reacted {
                    return;
                }
            }
        }

        if !effect.reactive {
            // No opposites found; add the effect directly.
            let mut entry = Pools::obtain(StatusEntry::default);
            entry.damage_time = 0.0;
            entry.set(effect, duration);
            self.status_comp_mut().applied.set(effect.id() as usize);
            self.status_comp_mut().statuses.add(entry);
            effect.applied(self, duration, false);
        }
    }

    fn clear_statuses(&mut self)
    where
        Self: Sized,
    {
        while !self.status_comp().statuses.is_empty() {
            let entry = self.status_comp_mut().statuses.remove(0);
            if let Some(effect) = &entry.effect {
                effect.on_removed(self);
            }
        }
    }

    /// Removes a status effect.
    fn unapply(&mut self, effect: &Arc<StatusEffect>)
    where
        Self: Sized,
    {
        let index = self
            .status_comp()
            .statuses
            .iter()
            .position(|e| same_effect(e.effect.as_ref(), effect));

        if let Some(index) = index {
            let entry = self.status_comp_mut().statuses.remove(index);
            if let Some(effect) = &entry.effect {
                effect.on_removed(self);
            }
            Pools::free(entry);
        }
    }

    fn is_boss(&self) -> bool {
        let boss = self.status_comp().refs.boss.clone();
        self.has_effect(&boss)
    }

    fn is_immune(&self, effect: &Arc<StatusEffect>) -> bool {
        self.unit_type().immunities.contains(&effect.id())
    }

    fn status_color(&self) -> Color {
        if self.status_comp().statuses.is_empty() {
            return Color::WHITE;
        }

        let mut r = 1.0f32;
        let mut g = 1.0f32;
        let mut b = 1.0f32;
        let mut total = 0.0f32;
        for entry in self.status_comp().statuses.iter() {
            let intensity = if entry.time < 10.0 { entry.time / 10.0 } else { 1.0 };
            if let Some(effect) = &entry.effect {
                r += effect.color.r * intensity;
                g += effect.color.g * intensity;
                b += effect.color.b * intensity;
            }
            total += intensity;
        }
        let count = self.status_comp().statuses.size() as f32 + total;
        Color::new(r / count, g / count, b / count, 1.0)
    }

    /// Applies a dynamic status effect with custom stat multipliers.
    ///
    /// Returns the entry to write multipliers to. If the dynamic status was
    /// already applied, returns the previous entry.
    fn apply_dynamic_status(&mut self) -> &mut StatusEntry
    where
        Self: Sized,
    {
        let dynamic = self.status_comp().refs.dynamic.clone();

        if self.has_effect(&dynamic) {
            let existing = self
                .status_comp()
                .statuses
                .iter()
                .position(|s| s.effect.as_ref().map(|e| e.dynamic).unwrap_or(false));
            if let Some(index) = existing {
                return self.status_comp_mut().statuses.get_mut(index);
            }
        }

        let mut entry = Pools::obtain(StatusEntry::default);
        entry.set(&dynamic, f32::INFINITY);
        self.status_comp_mut().applied.set(dynamic.id() as usize);
        self.status_comp_mut().statuses.add(entry);
        dynamic.applied(self, f32::INFINITY, false);

        let last = self.status_comp().statuses.size() - 1;
        self.status_comp_mut().statuses.get_mut(last)
    }

    /// Uses a dynamic status effect to override speed (in tiles/second).
    fn status_speed(&mut self, speed: f32)
    where
        Self: Sized,
    {
        // type.speed should never be 0
        let multiplier = speed / (self.unit_type().speed * 60.0 / VARS_TILESIZE);
        self.apply_dynamic_status().speed_multiplier = multiplier;
    }

    /// Uses a dynamic status effect to change damage.
    fn status_damage_multiplier(&mut self, damage_multiplier: f32)
    where
        Self: Sized,
    {
        self.apply_dynamic_status().damage_multiplier = damage_multiplier;
    }

    /// Uses a dynamic status effect to change reload.
    fn status_reload_multiplier(&mut self, reload_multiplier: f32)
    where
        Self: Sized,
    {
        self.apply_dynamic_status().reload_multiplier = reload_multiplier;
    }

    /// Uses a dynamic status effect to override max health.
    fn status_max_health(&mut self, health: f32)
    where
        Self: Sized,
    {
        // maxHealth should never be zero
        let multiplier = health / self.max_health();
        self.apply_dynamic_status().health_multiplier = multiplier;
    }

    /// Uses a dynamic status effect to override build speed.
    fn status_build_speed(&mut self, build_speed: f32)
    where
        Self: Sized,
    {
        // buildSpeed should never be zero
        let multiplier = build_speed / self.unit_type().build_speed;
        self.apply_dynamic_status().build_speed_multiplier = multiplier;
    }

    /// Uses a dynamic status effect to override drag.
    fn status_drag(&mut self, drag: f32)
    where
        Self: Sized,
    {
        let type_drag = self.unit_type().drag;
        // prevent divide by 0 (drag can be zero, if someone makes a broken unit)
        let multiplier = if type_drag == 0.0 { 0.0 } else { drag / type_drag };
        self.apply_dynamic_status().drag_multiplier = multiplier;
    }

    /// Uses a dynamic status effect to override armor.
    fn status_armor(&mut self, armor: f32)
    where
        Self: Sized,
    {
        self.apply_dynamic_status().armor_override = armor;
    }

    /// Java `StatusComp.update()` (the status portion).
    fn update_statuses(&mut self)
    where
        Self: Sized,
    {
        if self.is_grounded() && !self.unit_type().hovering {
            if let Some((effect, duration)) = self.status_floor() {
                self.apply_duration(&effect, duration);
            }
        }

        {
            let c = self.status_comp_mut();
            c.applied.clear_all();
            c.armor_override = -1.0;
            c.speed_multiplier = 1.0;
            c.damage_multiplier = 1.0;
            c.health_multiplier = 1.0;
            c.reload_multiplier = 1.0;
            c.build_speed_multiplier = 1.0;
            c.drag_multiplier = 1.0;
            c.disarmed = false;
        }

        if self.status_comp().statuses.is_empty() {
            return;
        }

        let mut index = 0;
        while index < self.status_comp().statuses.size() {
            let mut entry = self.status_comp_mut().statuses.remove(index);
            entry.time = (entry.time - Time::delta()).max(0.0);

            let expired = match &entry.effect {
                None => true,
                Some(effect) => entry.time <= 0.0 && !effect.permanent,
            };

            if expired {
                if let Some(effect) = &entry.effect {
                    effect.on_removed(self);
                }
                Pools::free(entry);
                // `index` is not advanced: the next entry shifted into place.
                continue;
            }

            let effect = entry.effect.clone().unwrap();
            self.status_comp_mut().applied.set(effect.id() as usize);

            if effect.dynamic {
                let c = self.status_comp_mut();
                c.speed_multiplier *= entry.speed_multiplier;
                c.health_multiplier *= entry.health_multiplier;
                c.damage_multiplier *= entry.damage_multiplier;
                c.reload_multiplier *= entry.reload_multiplier;
                c.build_speed_multiplier *= entry.build_speed_multiplier;
                c.drag_multiplier *= entry.drag_multiplier;
                // armor is a special case; many units have it set it to 0, so an
                // override at values >= 0 is used
                if entry.armor_override >= 0.0 {
                    c.armor_override = entry.armor_override;
                }
            } else {
                let c = self.status_comp_mut();
                c.speed_multiplier *= effect.speed_multiplier;
                c.health_multiplier *= effect.health_multiplier;
                c.damage_multiplier *= effect.damage_multiplier;
                c.reload_multiplier *= effect.reload_multiplier;
                c.build_speed_multiplier *= effect.build_speed_multiplier;
                c.drag_multiplier *= effect.drag_multiplier;
            }

            if effect.disarm {
                self.status_comp_mut().disarmed = true;
            }

            effect.update_unit(self, &mut entry);
            self.status_comp_mut().statuses.insert(index, entry);
            index += 1;
        }
    }

    fn status_bits(&self) -> &Bits {
        &self.status_comp().applied
    }

    fn draw_statuses(&mut self)
    where
        Self: Sized,
    {
        for i in 0..self.status_comp().statuses.size() {
            let (effect, time) = {
                let entry = self.status_comp().statuses.get(i);
                (entry.effect.clone(), entry.time)
            };
            if let Some(effect) = effect {
                effect.draw_unit(self, time);
            }
        }
    }

    fn has_effect(&self, effect: &Arc<StatusEffect>) -> bool {
        let id = effect.id();
        id >= 0 && self.status_comp().applied.get(id as usize)
    }
}

fn same_effect(current: Option<&Arc<StatusEffect>>, effect: &Arc<StatusEffect>) -> bool {
    current.map(|e| Arc::ptr_eq(e, effect)).unwrap_or(false)
}

/// The fields owned by `StatusComp`.
#[derive(Clone, Debug)]
pub struct StatusComp {
    pub statuses: Seq<StatusEntry>,
    /// Java sizes this from `content.getBy(ContentType.status).size`; [`Bits`]
    /// grows on demand, so an empty set behaves identically.
    pub applied: Bits,

    // These are considered read-only.
    // Note: armor is a special case; it is an override when >= 0, otherwise ignored.
    pub speed_multiplier: f32,
    pub damage_multiplier: f32,
    pub health_multiplier: f32,
    pub reload_multiplier: f32,
    pub build_speed_multiplier: f32,
    pub drag_multiplier: f32,
    pub armor_override: f32,
    pub disarmed: bool,

    /// `StatusEffects.none` / `.boss` / `.dynamic`.
    pub refs: StatusRefs,
}

impl StatusComp {
    pub fn new(refs: StatusRefs) -> Self {
        StatusComp {
            statuses: Seq::with_capacity(4),
            applied: Bits::new(),
            speed_multiplier: 1.0,
            damage_multiplier: 1.0,
            health_multiplier: 1.0,
            reload_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            drag_multiplier: 1.0,
            armor_override: -1.0,
            disarmed: false,
            refs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{ContentLoader, UnlockableContent};
    use crate::entities::comp::{EntityComp, Entityc, HealthComp, PosComp};
    use arc::util::Time;

    fn load() -> StatusEffects {
        let mut loader = ContentLoader::new();
        let s = StatusEffects::load(&mut loader);
        loader.init();
        s
    }

    fn refs(s: &StatusEffects) -> StatusRefs {
        StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone())
    }

    struct Demo {
        entity: EntityComp,
        pos: PosComp,
        health: HealthComp,
        status: StatusComp,
        unit_type: UnitType,
        grounded: bool,
    }

    impl Demo {
        fn new(s: &StatusEffects) -> Self {
            Demo {
                entity: EntityComp::new(),
                pos: PosComp::new(),
                health: HealthComp::new(),
                status: StatusComp::new(refs(s)),
                unit_type: UnitType::new("demo"),
                grounded: true,
            }
        }
    }

    impl Entityc for Demo {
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

    impl Healthc for Demo {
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
    }

    impl StatusUnit for Demo {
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
            self.unit_type.hit_size
        }
    }

    impl Statusc for Demo {
        fn status_comp(&self) -> &StatusComp {
            &self.status
        }
        fn status_comp_mut(&mut self) -> &mut StatusComp {
            &mut self.status
        }
        fn unit_type(&self) -> &UnitType {
            &self.unit_type
        }
        fn is_grounded(&self) -> bool {
            self.grounded
        }
    }

    #[test]
    fn apply_sets_entry_and_bit() {
        let s = load();
        let mut d = Demo::new(&s);
        d.apply_duration(&s.burning, 60.0);

        assert_eq!(d.status.statuses.size(), 1);
        assert!(d.has_effect(&s.burning));
        assert_eq!(d.get_duration(&s.burning), 60.0);
        assert!(!d.has_effect(&s.wet));
        assert!(d.status_color().r > 0.0 && d.status_color().g > 0.0);
    }

    #[test]
    fn stacking_extends_and_setting_shortens() {
        let s = load();
        let mut d = Demo::new(&s);

        d.apply_duration(&s.burning, 10.0);
        d.apply_duration(&s.burning, 50.0);
        assert_eq!(d.status.statuses.size(), 1);
        assert_eq!(d.get_duration(&s.burning), 50.0);

        d.apply_duration(&s.burning, 20.0); // shorter apply does not shorten
        assert_eq!(d.get_duration(&s.burning), 50.0);

        d.set_duration(&s.burning, 7.0); // explicit set shortens
        assert_eq!(d.get_duration(&s.burning), 7.0);

        d.set_duration(&s.burning, 0.0); // zero set removes the entry
        assert_eq!(d.status.statuses.size(), 0);
        // Java keeps the `applied` bit until the next update, so refresh it.
        d.update_statuses();
        assert!(!d.has_effect(&s.burning));
    }

    #[test]
    fn none_and_reactive_are_ignored() {
        let s = load();
        let mut d = Demo::new(&s);
        d.apply_duration(&s.none, 10.0);
        d.apply_duration(&s.shocked, 10.0); // reactive
        assert_eq!(d.status.statuses.size(), 0);
    }

    #[test]
    fn immunity_skips_apply() {
        let s = load();
        let mut d = Demo::new(&s);
        d.unit_type.immunities.add(s.burning.id());
        d.apply_duration(&s.burning, 10.0);
        assert!(!d.has_effect(&s.burning));
    }

    #[test]
    fn opposite_effects_react() {
        let s = load();
        let mut d = Demo::new(&s);
        d.apply_duration(&s.wet, 10.0);
        assert!(d.has_effect(&s.wet));

        // wet is opposite to burning: applying burning shortens wet.
        d.apply_duration(&s.burning, 2.0);
        assert!(d.has_effect(&s.wet));
        assert!(!d.has_effect(&s.burning));
        assert_eq!(d.get_duration(&s.wet), 9.0);

        // large application flips wet into burning.
        d.set_duration(&s.wet, 0.1);
        d.apply_duration(&s.burning, 10.0);
        // The transition rewrites the existing entry; `applied` is stale until update.
        assert_eq!(d.status.statuses.size(), 1);
        assert_eq!(d.status.statuses.get(0).effect_id(), s.burning.id());
        assert_eq!(d.get_duration(&s.burning), 10.0);

        d.update_statuses();
        assert!(!d.has_effect(&s.wet));
        assert!(d.has_effect(&s.burning));
    }

    #[test]
    fn update_ticks_and_expires() {
        Time::set_delta(1.0);
        let s = load();
        let mut d = Demo::new(&s);
        d.set_max_health(100.0);
        d.set_health(100.0);
        d.apply_duration(&s.burning, 2.0);

        d.update_statuses();
        assert_eq!(d.get_duration(&s.burning), 1.0);
        assert!(d.has_effect(&s.burning));

        d.update_statuses();
        assert!(!d.has_effect(&s.burning));
        assert_eq!(d.status.statuses.size(), 0);

        // permanent effects stay
        d.apply_duration(&s.overdrive, 1.0);
        d.update_statuses();
        d.update_statuses();
        assert!(d.has_effect(&s.overdrive));
    }

    #[test]
    fn update_accumulates_multipliers_and_damage() {
        Time::set_delta(1.0);
        let s = load();
        let mut d = Demo::new(&s);
        d.set_max_health(100.0);
        d.set_health(100.0);

        d.apply_duration(&s.wet, 10.0);
        d.apply_duration(&s.overclock, 10.0);
        d.apply_duration(&s.electrified, 10.0);
        d.apply_duration(&s.shielded, 10.0);
        d.update_statuses();

        let c = &d.status;
        assert!((c.speed_multiplier - 0.94 * 1.15 * 0.7).abs() < 1e-6);
        assert!((c.reload_multiplier - 1.25 * 0.6).abs() < 1e-6);
        // shielded: healthMultiplier = 3
        assert!((c.health_multiplier - 3.0).abs() < 1e-6);
        assert!(!c.disarmed);

        d.apply_duration(&s.disarmed, 10.0);
        d.update_statuses();
        assert!(d.status.disarmed);
    }

    #[test]
    fn continuous_and_interval_damage() {
        Time::set_delta(1.0);
        let s = load();
        let mut d = Demo::new(&s);
        d.set_max_health(100.0);
        d.set_health(100.0);

        d.apply_duration(&s.melting, 100.0); // damage = 0.3/t
        d.update_statuses();
        assert!((d.health() - 99.7).abs() < 1e-5);

        // corroded: 20 damage every 15 ticks
        d.apply_duration(&s.corroded, 100.0);
        for _ in 0..14 {
            d.update_statuses();
        }
        assert!((d.health() - (99.7 - 0.3 * 14.0)).abs() < 1e-4); // no interval yet
        d.update_statuses();
        assert!((d.health() - (99.7 - 0.3 * 15.0 - 20.0)).abs() < 1e-3);
    }

    #[test]
    fn dynamic_status_overrides_stats() {
        Time::set_delta(1.0);
        let s = load();
        let mut d = Demo::new(&s);
        d.set_max_health(100.0);
        d.set_health(100.0);
        d.unit_type.speed = 2.0;
        d.unit_type.build_speed = 1.5;
        d.unit_type.drag = 0.4;

        d.status_speed(2.0 * 60.0 / VARS_TILESIZE);
        d.status_damage_multiplier(2.0);
        d.status_max_health(50.0);
        d.status_build_speed(3.0);
        d.status_drag(0.2);
        d.status_armor(5.0);

        // Repeated calls reuse the same entry.
        d.status_speed(2.0 * 60.0 / VARS_TILESIZE);
        assert_eq!(d.status.statuses.size(), 1);

        d.update_statuses();
        let c = &d.status;
        assert!((c.speed_multiplier - 1.0).abs() < 1e-6);
        assert!((c.damage_multiplier - 2.0).abs() < 1e-6);
        assert!((c.health_multiplier - 0.5).abs() < 1e-6);
        assert!((c.build_speed_multiplier - 2.0).abs() < 1e-6);
        assert!((c.drag_multiplier - 0.5).abs() < 1e-6);
        assert_eq!(c.armor_override, 5.0);
    }

    #[test]
    fn clear_and_unapply_fire_removed() {
        let s = load();
        let mut d = Demo::new(&s);
        d.apply_duration(&s.overdrive, 10.0);
        d.apply_duration(&s.wet, 10.0);
        assert_eq!(d.status.statuses.size(), 2);
        d.unapply(&s.overdrive);
        assert_eq!(d.status.statuses.size(), 1);
        assert_eq!(d.status.statuses.get(0).effect_id(), s.wet.id());
        assert_eq!(d.get_duration(&s.overdrive), 0.0);
        assert_eq!(d.get_duration(&s.wet), 10.0);

        d.clear_statuses();
        assert_eq!(d.status.statuses.size(), 0);
    }

    #[test]
    fn boss_and_bits() {
        let s = load();
        let mut d = Demo::new(&s);
        assert!(!d.is_boss());
        d.apply_duration(&s.boss, 10.0);
        assert!(d.is_boss());
        assert!(d.status_bits().get(s.boss.id() as usize));
        assert_eq!(d.status_bits().length(), s.boss.id() as usize + 1);
    }

    #[test]
    fn unlocking_marks_effect() {
        let s = load();
        assert!(!s.burning.unlocked());
        s.burning.unlock();
        assert!(s.burning.unlocked());
    }
}
