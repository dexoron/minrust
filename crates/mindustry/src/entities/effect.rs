//! Mirrors `mindustry.entities.Effect` — **partial**.
//!
//! The port is headless, so `shouldCreate()` is always false (Java's own check
//! is `!headless && ...`): [`Effect::at`] and friends are therefore correctly
//! no-ops. Rendering (`renderer`, `render`, `EffectContainer`) and `EffectState`
//! spawning are TODO until the render layer exists.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use arc::graphics::Color;

/// Layer constant (mirrors `mindustry.graphics.Layer.effect`).
pub const LAYER_EFFECT: f32 = 0.0;

static NEXT_ID: AtomicI32 = AtomicI32::new(0);

/// Java's `Effect.all`: every created effect, indexed by id.
fn registry() -> &'static Mutex<Vec<Weak<Effect>>> {
    static REGISTRY: OnceLock<Mutex<Vec<Weak<Effect>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

/// An effect definition.
#[derive(Debug)]
pub struct Effect {
    /// Registration id (`Effect.all` index).
    pub id: i32,
    pub lifetime: f32,
    /// Clip size.
    pub clip: f32,
    /// Time delay before the effect starts.
    pub start_delay: f32,
    /// Amount added to rotation.
    pub base_rotation: f32,
    /// If true, parent unit data is followed.
    pub follow_parent: bool,
    /// If this and `follow_parent` are true, rotate with the parent.
    pub rot_with_parent: bool,
    pub layer: f32,
    pub layer_duration: f32,

    // TODO: `renderer`, `init()` hook and `EffectContainer`.
}

impl Effect {
    /// `new Effect(life, clipsize)` without a renderer (the port is headless).
    pub fn new(life: f32, clip: f32) -> Arc<Effect> {
        let mut registry = registry().lock().unwrap();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let effect = Arc::new(Effect {
            id,
            lifetime: life,
            clip,
            start_delay: 0.0,
            base_rotation: 0.0,
            follow_parent: true,
            rot_with_parent: false,
            layer: LAYER_EFFECT,
            layer_duration: 0.0,
        });
        let index = id as usize;
        if registry.len() <= index {
            registry.resize(index + 1, Weak::new());
        }
        registry[index] = Arc::downgrade(&effect);
        effect
    }

    /// Creates an effect with the default clip size (50).
    pub fn with_life(life: f32) -> Arc<Effect> {
        Effect::new(life, 50.0)
    }

    /// Mirrors `Effect.get(int)`.
    pub fn get(id: i32) -> Option<Arc<Effect>> {
        if id < 0 {
            return None;
        }
        registry().lock().unwrap().get(id as usize).and_then(|w| w.upgrade())
    }

    /// Mirrors `Effect.shouldCreate()`: false when headless.
    pub fn should_create(&self) -> bool {
        false
    }

    // The `at(...)` overloads all funnel into `create`, which is a no-op while
    // headless. They are kept so call sites read like the Java code.

    pub fn at(&self, _x: f32, _y: f32) {}

    pub fn at_rotation(&self, _x: f32, _y: f32, _rotation: f32) {}

    pub fn at_color(&self, _x: f32, _y: f32, _color: Color) {}

    pub fn at_full(&self, _x: f32, _y: f32, _rotation: f32, _color: Color, _data: Option<i32>) {}

    /// Mirrors the static `Effect.shake(...)`: no camera while headless.
    pub fn shake(_intensity: f32, _duration: f32, _x: f32, _y: f32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_sequential_and_retrievable() {
        let a = Effect::new(10.0, 20.0);
        let b = Effect::with_life(30.0);
        assert!(b.id > a.id);
        assert_eq!(Effect::get(a.id).unwrap().id, a.id);
        assert_eq!(Effect::get(a.id).unwrap().clip, 20.0);
        assert_eq!(b.lifetime, 30.0);
        assert!(Effect::get(-1).is_none());
    }

    #[test]
    fn headless_never_creates() {
        let e = Effect::with_life(1.0);
        assert!(!e.should_create());
        e.at(0.0, 0.0); // no-op, must not panic
        e.at_full(1.0, 2.0, 90.0, Color::WHITE, None);
    }
}
