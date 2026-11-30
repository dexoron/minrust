//! Mirrors `mindustry.content.StatusEffects`.

use std::sync::Arc;

use arc::graphics::Color;

use crate::ctype::ContentLoader;
use crate::graphics::Pal;
use crate::r#type::StatusEffect;

/// All base-game status effects. Load order (and therefore id) matches
/// `StatusEffects.load()`.
///
/// TODO: `effect`/`applyEffect` (`Fx.*`) assignments are omitted until the
/// effect system is ported.
pub struct StatusEffects {
    pub none: Arc<StatusEffect>,
    pub burning: Arc<StatusEffect>,
    pub freezing: Arc<StatusEffect>,
    pub unmoving: Arc<StatusEffect>,
    pub slow: Arc<StatusEffect>,
    pub fast: Arc<StatusEffect>,
    pub wet: Arc<StatusEffect>,
    pub muddy: Arc<StatusEffect>,
    pub melting: Arc<StatusEffect>,
    pub sapped: Arc<StatusEffect>,
    pub electrified: Arc<StatusEffect>,
    pub spore_slowed: Arc<StatusEffect>,
    pub tarred: Arc<StatusEffect>,
    pub overdrive: Arc<StatusEffect>,
    pub overclock: Arc<StatusEffect>,
    pub shielded: Arc<StatusEffect>,
    pub boss: Arc<StatusEffect>,
    pub shocked: Arc<StatusEffect>,
    pub blasted: Arc<StatusEffect>,
    pub corroded: Arc<StatusEffect>,
    pub disarmed: Arc<StatusEffect>,
    pub invincible: Arc<StatusEffect>,
    pub dynamic: Arc<StatusEffect>,
}

impl StatusEffects {
    pub fn load(loader: &mut ContentLoader) -> Self {
        let none = eff(loader, "none", |_| {});

        let burning = eff(loader, "burning", |e| {
            e.color = Color::value_of("ffc455");
            e.damage = 0.167;
            e.transition_damage = 8.0;
        });
        let freezing = eff(loader, "freezing", |e| {
            e.color = Color::value_of("6ecdec");
            e.speed_multiplier = 0.6;
            e.health_multiplier = 0.8;
            e.transition_damage = 18.0;
        });
        let unmoving = eff(loader, "unmoving", |e| {
            e.color = Pal::GRAY;
            e.speed_multiplier = 0.0;
        });
        let slow = eff(loader, "slow", |e| {
            e.color = Pal::LIGHTISH_GRAY;
            e.speed_multiplier = 0.4;
            e.show = false;
        });
        let fast = eff(loader, "fast", |e| {
            e.color = Pal::BOOST_TO;
            e.speed_multiplier = 1.6;
        });
        let wet = eff(loader, "wet", |e| {
            e.color = Color::ROYAL;
            e.speed_multiplier = 0.94;
            e.effect_chance = 0.09;
            e.transition_damage = 14.0;
        });
        let muddy = eff(loader, "muddy", |e| {
            e.color = Color::value_of("46382a");
            e.speed_multiplier = 0.94;
            e.effect_chance = 0.09;
            e.show = false;
        });
        let melting = eff(loader, "melting", |e| {
            e.color = Color::value_of("ffa166");
            e.speed_multiplier = 0.8;
            e.health_multiplier = 0.8;
            e.damage = 0.3;
        });
        let sapped = eff(loader, "sapped", |e| {
            e.color = Pal::SAP;
            e.speed_multiplier = 0.7;
            e.health_multiplier = 0.8;
            e.effect_chance = 0.1;
        });
        let electrified = eff(loader, "electrified", |e| {
            e.color = Pal::HEAL;
            e.speed_multiplier = 0.7;
            e.reload_multiplier = 0.6;
            e.effect_chance = 0.1;
        });
        let spore_slowed = eff(loader, "spore-slowed", |e| {
            e.color = Pal::SPORE;
            e.speed_multiplier = 0.8;
            e.effect_chance = 0.04;
        });
        let tarred = eff(loader, "tarred", |e| {
            e.color = Color::value_of("313131");
            e.speed_multiplier = 0.6;
        });
        let overdrive = eff(loader, "overdrive", |e| {
            e.color = Pal::ACCENT;
            e.health_multiplier = 0.95;
            e.speed_multiplier = 1.15;
            e.damage_multiplier = 1.4;
            e.damage = -0.01;
            e.permanent = true;
        });
        let overclock = eff(loader, "overclock", |e| {
            e.color = Pal::ACCENT;
            e.speed_multiplier = 1.15;
            e.damage_multiplier = 1.15;
            e.reload_multiplier = 1.25;
            e.effect_chance = 0.07;
        });
        let shielded = eff(loader, "shielded", |e| {
            e.color = Pal::ACCENT;
            e.health_multiplier = 3.0;
            e.show = false;
        });
        let boss = eff(loader, "boss", |e| {
            // Team.crux.color
            e.color = Color::value_of("f25555");
            e.permanent = true;
            e.damage_multiplier = 1.3;
            e.health_multiplier = 1.5;
        });
        let shocked = eff(loader, "shocked", |e| {
            e.color = Pal::LANCER_LASER;
            e.reactive = true;
        });
        let blasted = eff(loader, "blasted", |e| {
            e.color = Color::value_of("ff795e");
            e.reactive = true;
        });
        let corroded = eff(loader, "corroded", |e| {
            e.color = Color::value_of("e4ffd6");
            e.interval_damage = 20.0;
            e.interval_damage_time = 15.0;
            e.effect_chance = 0.1;
        });
        let disarmed = eff(loader, "disarmed", |e| {
            e.color = Color::value_of("e9ead3");
            e.disarm = true;
            e.show = false;
        });
        let invincible = eff(loader, "invincible", |e| {
            e.health_multiplier = f32::INFINITY;
            e.show = false;
        });
        let dynamic = eff(loader, "dynamic", |e| {
            e.show = false;
            e.dynamic = true;
            e.permanent = true;
        });

        // --- init wiring (Java's `init(() -> {...})` blocks) ---

        {
            let wet = wet.clone();
            let freezing = freezing.clone();
            let tarred = tarred.clone();
            let burning2 = burning.clone();
            burning.init(move || {
                burning2.opposite(&[wet, freezing]);
                let burning3 = burning2.clone();
                let td = burning2.transition_damage;
                burning2.affinity(
                    &tarred,
                    Box::new(move |unit, result, time| {
                        unit.damage_pierce(td);
                        let t = (time + result.time).min(300.0);
                        result.set(&burning3, t);
                    }),
                );
            });
        }

        {
            let melting = melting.clone();
            let burning = burning.clone();
            let blasted = blasted.clone();
            let freezing2 = freezing.clone();
            freezing.init(move || {
                freezing2.opposite(&[melting, burning]);
                let td = freezing2.transition_damage;
                freezing2.affinity(
                    &blasted,
                    Box::new(move |unit, _result, _time| {
                        unit.damage_pierce(td);
                    }),
                );
            });
        }

        {
            let slow2 = slow.clone();
            let fast = fast.clone();
            slow.init(move || slow2.opposite(&[fast]));
        }
        {
            let fast2 = fast.clone();
            let slow = slow.clone();
            fast.init(move || fast2.opposite(&[slow]));
        }

        {
            let shocked = shocked.clone();
            let burning = burning.clone();
            let melting = melting.clone();
            let wet2 = wet.clone();
            wet.init(move || {
                let td = wet2.transition_damage;
                wet2.affinity(
                    &shocked,
                    Box::new(move |unit, _result, _time| {
                        unit.damage(td);
                    }),
                );
                wet2.opposite(&[burning, melting]);
            });
        }

        {
            let wet = wet.clone();
            let freezing = freezing.clone();
            let tarred = tarred.clone();
            let melting2 = melting.clone();
            melting.init(move || {
                melting2.opposite(&[wet, freezing]);
                let melting3 = melting2.clone();
                melting2.affinity(
                    &tarred,
                    Box::new(move |unit, result, time| {
                        unit.damage_pierce(8.0);
                        let t = (time + result.time).min(200.0);
                        result.set(&melting3, t);
                    }),
                );
            });
        }

        {
            let melting = melting.clone();
            let burning = burning.clone();
            let tarred2 = tarred.clone();
            tarred.init(move || {
                let m = melting.clone();
                let b = burning.clone();
                let m2 = m.clone();
                let b2 = b.clone();
                tarred2.affinity(
                    &m,
                    Box::new(move |_unit, result, time| {
                        let t = result.time + time;
                        result.set(&m2, t);
                    }),
                );
                tarred2.affinity(
                    &b,
                    Box::new(move |_unit, result, time| {
                        let t = result.time + time;
                        result.set(&b2, t);
                    }),
                );
            });
        }

        StatusEffects {
            none,
            burning,
            freezing,
            unmoving,
            slow,
            fast,
            wet,
            muddy,
            melting,
            sapped,
            electrified,
            spore_slowed,
            tarred,
            overdrive,
            overclock,
            shielded,
            boss,
            shocked,
            blasted,
            corroded,
            disarmed,
            invincible,
            dynamic,
        }
    }
}

fn eff(loader: &mut ContentLoader, name: &str, config: impl FnOnce(&mut StatusEffect)) -> Arc<StatusEffect> {
    let mut effect = StatusEffect::new(name);
    config(&mut effect);
    let effect = Arc::new(effect);
    loader.handle_content(effect.clone());
    effect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::{Content, ContentType, UnlockableContent};

    #[test]
    fn status_effects_load_in_order() {
        let mut loader = ContentLoader::new();
        let s = StatusEffects::load(&mut loader);
        assert_eq!(s.none.id(), 0);
        assert_eq!(s.burning.id(), 1);
        assert_eq!(s.dynamic.id(), 22);
        assert_eq!(loader.get_by(ContentType::Status).len(), 23);
    }

    #[test]
    fn init_blocks_are_run() {
        let mut loader = ContentLoader::new();
        let s = StatusEffects::load(&mut loader);
        // init() runs the wiring blocks
        loader.init();
        assert!(s.burning.reacts_with(s.tarred.id()));
        assert!(s.burning.reacts_with(s.wet.id()));
        assert!(!s.burning.reacts_with(s.overclock.id()));
        assert!(s.slow.reacts_with(s.fast.id()));
        assert!(s.fast.reacts_with(s.slow.id()));
        assert!(s.burning.opposites.lock().unwrap().contains(&s.wet.id()));
        assert!(s.wet.affinities.lock().unwrap().contains(&s.shocked.id()));
        assert!(s.shocked.affinities.lock().unwrap().contains(&s.wet.id()));
    }

    #[test]
    fn hidden_and_props() {
        let mut loader = ContentLoader::new();
        let s = StatusEffects::load(&mut loader);
        // Note: without bundles `localized_name == name`, so `is_hidden` is true
        // for every effect until localization is ported; `show=false` forces it too.
        assert!(s.slow.is_hidden());
        assert!(s.disarmed.is_hidden());
        assert_eq!(s.boss.damage_multiplier, 1.3);
        assert!(s.invincible.health_multiplier.is_infinite());
        assert!(s.disarmed.disarm);
        assert!(!s.burning.show_unlock());
    }
}
