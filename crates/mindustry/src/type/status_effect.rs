//! Mirrors `mindustry.type.StatusEffect` plus the closely related
//! `mindustry.entities.units.StatusEntry` and its transition-handler plumbing.
//!
//! Java `StatusEffect` keeps mutable sets/maps (`affinities`, `opposites`,
//! `transitions`) that are filled during `init()` while the effect is already
//! shared as a static field. Here those live behind [`Mutex`] so the effect can
//! still be `Send + Sync` and shared as `Arc`.
//!
//! Transition handlers in Java take a `Unit`; the real `Unit` is not ported yet,
//! so handlers operate on the [`StatusUnit`] trait (the subset of unit
//! operations the handlers need). Effects/particles (`Fx`) are omitted with a
//! TODO until the effect system exists.

use std::any::Any;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};

use arc::graphics::Color;
use arc::structs::{ObjectMap, ObjectSet};
use arc::util::Time;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};

/// The subset of unit operations that status effects require.
/// Implemented later by the real `Unit` entity.
pub trait StatusUnit {
    fn damage_pierce(&mut self, amount: f32);
    fn damage(&mut self, amount: f32);
    /// `HealthComp.damageContinuousPierce(amount)`.
    fn damage_continuous_pierce(&mut self, amount: f32);
    fn heal(&mut self, amount: f32);
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn bounds(&self) -> f32;
}

/// Mirrors `mindustry.entities.units.StatusEntry`.
///
/// Java stores the `StatusEffect` object itself; here that is an `Arc` so
/// entries remain cheap and the effect can be shared.
#[derive(Clone, Debug)]
pub struct StatusEntry {
    pub effect: Option<Arc<StatusEffect>>,
    pub time: f32,
    /// For interval damage.
    pub damage_time: f32,

    // for the dynamic effect only
    pub damage_multiplier: f32,
    pub health_multiplier: f32,
    pub speed_multiplier: f32,
    pub reload_multiplier: f32,
    pub build_speed_multiplier: f32,
    pub drag_multiplier: f32,
    pub armor_override: f32,
}

impl Default for StatusEntry {
    fn default() -> Self {
        StatusEntry {
            effect: None,
            time: 0.0,
            damage_time: 0.0,
            damage_multiplier: 1.0,
            health_multiplier: 1.0,
            speed_multiplier: 1.0,
            reload_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            drag_multiplier: 1.0,
            armor_override: -1.0,
        }
    }
}

impl arc::util::pooling::Poolable for StatusEntry {
    /// Mirrors the generated `Poolable.reset()` semantics used when an entry is
    /// freed back into the `Pools` registry (all fields to their defaults).
    fn reset(&mut self) {
        *self = StatusEntry::default();
    }
}

impl StatusEntry {
    pub fn set(&mut self, effect: &Arc<StatusEffect>, time: f32) -> &mut Self {
        self.effect = Some(effect.clone());
        self.time = time;
        self
    }

    /// Content id of the entry's effect, or `-1` when empty (Java `null`).
    pub fn effect_id(&self) -> i16 {
        self.effect.as_ref().map(|e| e.id()).unwrap_or(-1)
    }
}

/// Mirrors `StatusEffect.TransitionHandler`.
pub type TransitionHandler = Box<dyn Fn(&mut dyn StatusUnit, &mut StatusEntry, f32) + Send + Sync>;

/// A status effect.
pub struct StatusEffect {
    base: ContentBase,
    pub name: String,
    pub localized_name: String,
    pub description: Option<String>,
    pub always_unlocked: bool,
    unlocked: AtomicBool,

    /// Damage dealt by the unit with the effect.
    pub damage_multiplier: f32,
    /// Unit health multiplier.
    pub health_multiplier: f32,
    /// Unit speed multiplier.
    pub speed_multiplier: f32,
    /// Unit reload multiplier.
    pub reload_multiplier: f32,
    /// Unit build speed multiplier.
    pub build_speed_multiplier: f32,
    /// Unit drag multiplier.
    pub drag_multiplier: f32,
    /// Damage dealt upon transition to an affinity.
    pub transition_damage: f32,
    /// Unit weapon(s) disabled.
    pub disarm: bool,
    /// Damage per frame.
    pub damage: f32,
    /// Spacing (in ticks) between interval damage. <=0 to disable.
    pub interval_damage_time: f32,
    /// Damage dealt by interval damage.
    pub interval_damage: f32,
    /// If true, interval damage is armor piercing.
    pub interval_damage_pierce: bool,
    /// Chance of visual effect(s) appearing.
    pub effect_chance: f32,
    /// Should the effect be given a parent.
    pub parentize_effect: bool,
    /// If true, the effect never disappears.
    pub permanent: bool,
    /// If true, this effect will only react with other effects and cannot be applied.
    pub reactive: bool,
    /// Special flag for the dynamic effect type with custom stats - do not use.
    pub dynamic: bool,
    /// Whether to show this effect in the database.
    pub show: bool,
    /// Tint color of effect.
    pub color: Color,
    /// Whether the apply effect should display even if effect is already on the unit.
    pub apply_extend: bool,
    /// Tint color of apply effect.
    pub apply_color: Color,
    /// Should the apply effect be given a parent.
    pub parentize_apply_effect: bool,
    /// Set to false to disable outline generation.
    pub outline: bool,

    // TODO: `effect`, `applyEffect` (Effect/Fx) once the effect system exists.
    /// Affinity values for stat displays.
    pub affinities: Mutex<ObjectSet<i16>>,
    /// Opposite values for stat displays.
    pub opposites: Mutex<ObjectSet<i16>>,
    /// Transition handler map, keyed by target effect id.
    protected_transitions: Mutex<ObjectMap<i16, TransitionHandler>>,
    /// Called on init.
    initblock: Mutex<Option<Box<dyn FnOnce() + Send + Sync>>>,
}

impl fmt::Debug for StatusEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StatusEffect").field("name", &self.name).field("id", &self.id()).finish()
    }
}

impl StatusEffect {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        StatusEffect {
            base: ContentBase::new(),
            localized_name: name.clone(),
            name,
            description: None,
            always_unlocked: false,
            unlocked: AtomicBool::new(false),

            damage_multiplier: 1.0,
            health_multiplier: 1.0,
            speed_multiplier: 1.0,
            reload_multiplier: 1.0,
            build_speed_multiplier: 1.0,
            drag_multiplier: 1.0,
            transition_damage: 0.0,
            disarm: false,
            damage: 0.0,
            interval_damage_time: 0.0,
            interval_damage: 0.0,
            interval_damage_pierce: false,
            effect_chance: 0.15,
            parentize_effect: false,
            permanent: false,
            reactive: false,
            dynamic: false,
            show: true,
            color: Color::WHITE,
            apply_extend: false,
            apply_color: Color::WHITE,
            parentize_apply_effect: false,
            outline: true,

            affinities: Mutex::new(ObjectSet::new()),
            opposites: Mutex::new(ObjectSet::new()),
            protected_transitions: Mutex::new(ObjectMap::new()),
            initblock: Mutex::new(None),
        }
    }

    /// Registers a callback run during `init()` (mirrors `StatusEffect.init(Runnable)`).
    pub fn init(&self, run: impl FnOnce() + Send + Sync + 'static) {
        *self.initblock.lock().unwrap() = Some(Box::new(run));
    }

    fn run_init(&self) {
        let block = self.initblock.lock().unwrap().take();
        if let Some(block) = block {
            block();
        }
    }

    /// Registers a transition handler for `effect`.
    pub fn trans(&self, effect_id: i16, handler: TransitionHandler) {
        self.protected_transitions.lock().unwrap().put(effect_id, handler);
    }

    /// Registers an affinity and its transition handler.
    pub fn affinity(&self, effect: &Arc<StatusEffect>, handler: TransitionHandler) {
        self.affinities.lock().unwrap().add(effect.id());
        effect.affinities.lock().unwrap().add(self.id());
        self.trans(effect.id(), handler);
    }

    /// Declares opposite effects.
    ///
    /// Takes `&Arc<Self>` (rather than `&self`) because the reverse handler has
    /// to capture a shared handle to this effect, mirroring Java's
    /// `other.handleOpposite(this)`.
    pub fn opposite(self: &Arc<Self>, others: &[Arc<StatusEffect>]) {
        for other in others {
            self.handle_opposite(other);
            other.handle_opposite(self);
        }
    }

    fn handle_opposite(&self, other: &Arc<StatusEffect>) {
        self.opposites.lock().unwrap().add(other.id());
        let other = other.clone();
        self.trans(other.id(), Box::new(move |_unit, result, time| {
            result.time -= time * 0.5;
            if result.time <= 0.0 {
                result.time = time;
                result.effect = Some(other.clone());
            }
        }));
    }

    pub fn reacts_with(&self, effect_id: i16) -> bool {
        self.protected_transitions.lock().unwrap().contains_key(&effect_id)
    }

    /// Called when transitioning between two status effects.
    /// Returns whether a reaction occurred.
    pub fn apply_transition(
        &self,
        unit: &mut dyn StatusUnit,
        to_id: i16,
        entry: &mut StatusEntry,
        time: f32,
    ) -> bool {
        let guard = self.protected_transitions.lock().unwrap();
        if let Some(handler) = guard.get(&to_id) {
            handler(unit, entry, time);
            true
        } else {
            false
        }
    }

    /// Runs every tick on the affected unit while time is greater than 0.
    ///
    /// TODO: the random `Fx` branch is omitted until the effect system exists.
    pub fn update_unit(&self, unit: &mut dyn StatusUnit, entry: &mut StatusEntry) {
        if self.damage > 0.0 {
            unit.damage_continuous_pierce(self.damage);
        } else if self.damage < 0.0 {
            unit.heal(-1.0 * self.damage * Time::delta());
        }

        if self.interval_damage_time > 0.0 {
            entry.damage_time += Time::delta();
            if entry.damage_time >= self.interval_damage_time {
                entry.damage_time %= self.interval_damage_time;
                if self.interval_damage_pierce {
                    unit.damage_pierce(self.interval_damage);
                } else {
                    unit.damage(self.interval_damage);
                }
            }
        }
    }

    /// Called when status effect is removed.
    pub fn on_removed(&self, _unit: &mut dyn StatusUnit) {}

    /// Called when the effect is (re)applied.
    ///
    /// TODO: `applyEffect` (`Fx`) is not ported yet.
    pub fn applied(&self, _unit: &mut dyn StatusUnit, _time: f32, _extend: bool) {}

    /// TODO: `draw` needs the render layer.
    pub fn draw_unit(&self, _unit: &mut dyn StatusUnit, _time: f32) {}
}

impl Content for StatusEffect {
    fn content_type(&self) -> ContentType {
        ContentType::Status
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
    fn init(&self) {
        self.run_init();
    }
}

impl MappableContent for StatusEffect {
    fn name(&self) -> &str {
        &self.name
    }
}

impl UnlockableContent for StatusEffect {
    fn localized_name(&self) -> &str {
        &self.localized_name
    }
    fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    fn always_unlocked(&self) -> bool {
        self.always_unlocked
    }
    fn unlocked(&self) -> bool {
        self.unlocked.load(AtomicOrdering::Relaxed)
    }
    fn unlock(&self) {
        if !self.unlocked() && !self.always_unlocked {
            self.unlocked.store(true, AtomicOrdering::Relaxed);
        }
    }
    fn lock(&self) {
        if self.unlocked() {
            self.unlocked.store(false, AtomicOrdering::Relaxed);
        }
    }
    fn is_hidden(&self) -> bool {
        self.localized_name == self.name || !self.show
    }
    fn show_unlock(&self) -> bool {
        false
    }
}

impl PartialEq for StatusEffect {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}
impl Eq for StatusEffect {}
impl PartialOrd for StatusEffect {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for StatusEffect {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id().cmp(&other.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::Content;

    #[derive(Default)]
    struct FakeUnit {
        damage_taken: f32,
        pierce_taken: f32,
        healed: f32,
    }

    impl StatusUnit for FakeUnit {
        fn damage_pierce(&mut self, amount: f32) {
            self.pierce_taken += amount;
        }
        fn damage(&mut self, amount: f32) {
            self.damage_taken += amount;
        }
        fn damage_continuous_pierce(&mut self, amount: f32) {
            self.pierce_taken += amount;
        }
        fn heal(&mut self, amount: f32) {
            self.healed += amount;
        }
        fn x(&self) -> f32 {
            0.0
        }
        fn y(&self) -> f32 {
            0.0
        }
        fn bounds(&self) -> f32 {
            0.0
        }
    }

    #[test]
    fn opposite_handler_adjusts_time() {
        let a = Arc::new(StatusEffect::new("a"));
        let b = Arc::new(StatusEffect::new("b"));
        a.set_id(0);
        b.set_id(1);
        a.opposite(&[b.clone()]);

        let mut unit = FakeUnit::default();
        let mut entry = StatusEntry::default();
        entry.set(&b, 10.0);
        a.apply_transition(&mut unit, b.id(), &mut entry, 10.0);
        assert_eq!(entry.time, 5.0);
        assert_eq!(entry.effect_id(), b.id());

        entry.set(&b, 1.0);
        a.apply_transition(&mut unit, b.id(), &mut entry, 10.0);
        // would end -> reset to the applied time
        assert_eq!(entry.time, 10.0);
        assert_eq!(entry.effect_id(), b.id());
    }

    #[test]
    fn custom_affinity_handler_runs() {
        let a = Arc::new(StatusEffect::new("a"));
        let b = Arc::new(StatusEffect::new("b"));
        a.set_id(0);
        b.set_id(1);
        let a2 = a.clone();
        a.affinity(
            &b,
            Box::new(move |unit, result, time| {
                unit.damage_pierce(8.0);
                let t = result.time + time;
                result.set(&a2, t);
            }),
        );

        let mut unit = FakeUnit::default();
        let mut entry = StatusEntry::default();
        entry.set(&b, 2.0);
        assert!(a.reacts_with(b.id()));
        assert!(!a.reacts_with(999));
        a.apply_transition(&mut unit, b.id(), &mut entry, 3.0);
        assert_eq!(unit.pierce_taken, 8.0);
        assert_eq!(entry.effect_id(), a.id());
        assert_eq!(entry.time, 5.0);
    }

    #[test]
    fn update_applies_continuous_and_interval_damage() {
        Time::set_delta(1.0);
        let mut e = StatusEffect::new("corroded");
        e.damage = 0.5;
        e.interval_damage = 20.0;
        e.interval_damage_time = 2.0;

        let mut unit = FakeUnit::default();
        let mut entry = StatusEntry::default();
        let effect = Arc::new(e);
        entry.set(&effect, 10.0);

        effect.update_unit(&mut unit, &mut entry);
        assert_eq!(unit.pierce_taken, 0.5);
        assert_eq!(entry.damage_time, 1.0);
        effect.update_unit(&mut unit, &mut entry);
        assert_eq!(unit.pierce_taken, 1.0); // continuous damage only
        assert_eq!(unit.damage_taken, 20.0); // interval damage is not piercing
        assert_eq!(entry.damage_time, 0.0);
    }
}
