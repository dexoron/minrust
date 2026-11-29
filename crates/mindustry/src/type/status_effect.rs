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

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};

/// The subset of unit operations that status transition handlers require.
/// Implemented later by the real `Unit` entity.
pub trait StatusUnit {
    fn damage_pierce(&mut self, amount: f32);
    fn damage(&mut self, amount: f32);
    fn heal(&mut self, amount: f32);
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn bounds(&self) -> f32;
}

/// Mirrors `mindustry.entities.units.StatusEntry`.
#[derive(Clone, Debug)]
pub struct StatusEntry {
    pub effect_id: i16,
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
            effect_id: -1,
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

impl StatusEntry {
    pub fn set(&mut self, effect_id: i16, time: f32) -> &mut Self {
        self.effect_id = effect_id;
        self.time = time;
        self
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
    pub fn opposite(&self, others: &[Arc<StatusEffect>]) {
        for other in others {
            self.handle_opposite(other.id());
            other.handle_opposite(self.id());
        }
    }

    fn handle_opposite(&self, other_id: i16) {
        self.opposites.lock().unwrap().add(other_id);
        self.trans(
            other_id,
            Box::new(move |_unit, result, time| {
                result.time -= time * 0.5;
                if result.time <= 0.0 {
                    result.time = time;
                    result.effect_id = other_id;
                }
            }),
        );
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
    }

    impl StatusUnit for FakeUnit {
        fn damage_pierce(&mut self, amount: f32) {
            self.pierce_taken += amount;
        }
        fn damage(&mut self, amount: f32) {
            self.damage_taken += amount;
        }
        fn heal(&mut self, _amount: f32) {}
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
        entry.set(b.id(), 10.0);
        a.apply_transition(&mut unit, b.id(), &mut entry, 10.0);
        assert_eq!(entry.time, 5.0);
        assert_eq!(entry.effect_id, b.id());

        entry.set(b.id(), 1.0);
        a.apply_transition(&mut unit, b.id(), &mut entry, 10.0);
        // would end -> reset to the applied time
        assert_eq!(entry.time, 10.0);
        assert_eq!(entry.effect_id, b.id());
    }

    #[test]
    fn custom_affinity_handler_runs() {
        let a = Arc::new(StatusEffect::new("a"));
        let b = Arc::new(StatusEffect::new("b"));
        a.set_id(0);
        b.set_id(1);
        let a_id = a.id();
        a.affinity(
            &b,
            Box::new(move |unit, result, time| {
                unit.damage_pierce(8.0);
                result.set(a_id, result.time + time);
            }),
        );

        let mut unit = FakeUnit::default();
        let mut entry = StatusEntry::default();
        entry.set(b.id(), 2.0);
        assert!(a.reacts_with(b.id()));
        assert!(!a.reacts_with(999));
        a.apply_transition(&mut unit, b.id(), &mut entry, 3.0);
        assert_eq!(unit.pierce_taken, 8.0);
        assert_eq!(entry.effect_id, a_id);
        assert_eq!(entry.time, 5.0);
    }
}
