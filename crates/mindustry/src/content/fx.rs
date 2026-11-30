//! Mirrors `mindustry.content.Fx` — **partial**.
//!
//! Only the effects that are referenced as placeholders (`Fx.none`, `Fx.vapor`)
//! exist so far. Every visual effect needs the render layer, so the full table
//! is TODO; reference an `Effect` by `Option<Arc<Effect>>` (`None` means
//! `Fx.none`) until then.

use std::sync::{Arc, OnceLock};

use crate::entities::effect::Effect;

/// `Fx` placeholders.
pub struct Fx;

impl Fx {
    /// `Fx.none` — id 0, a zero-length effect that renders nothing.
    pub fn none() -> &'static Arc<Effect> {
        static NONE: OnceLock<Arc<Effect>> = OnceLock::new();
        NONE.get_or_init(|| Effect::new(0.0, 0.0))
    }

    /// `Fx.vapor` — placeholder until its renderer is ported.
    pub fn vapor() -> &'static Arc<Effect> {
        static VAPOR: OnceLock<Arc<Effect>> = OnceLock::new();
        VAPOR.get_or_init(|| Effect::with_life(40.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_is_stable() {
        let none = Fx::none();
        assert_eq!(none.lifetime, 0.0);
        assert!(Arc::ptr_eq(none, Fx::none()));
    }
}
