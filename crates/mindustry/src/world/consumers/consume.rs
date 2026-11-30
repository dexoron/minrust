//! Mirrors `mindustry.world.consumers.Consume` (the base class).
//!
//! Java's `Consume` is an abstract class with `Floatf<Building>` multipliers;
//! here it is a trait backed by [`ConsumeBase`] for the shared flags. The
//! multiplier is a plain function pointer so consumers stay `Send + Sync`
//! (blocks are shared as `Arc<Block>`).

use std::fmt;

use crate::world::building::Building;
use crate::world::Block;

/// The data shared by every consumer (`Consume.optional`/`booster`/`update`).
#[derive(Debug, Clone, Copy)]
pub struct ConsumeBase {
    /// If true, this consumer will not influence consumer validity.
    pub optional: bool,
    /// If true, this consumer will be displayed as a boost input.
    pub booster: bool,
    /// If false, this consumer is still checked but must be updated manually.
    pub update: bool,
}

impl Default for ConsumeBase {
    fn default() -> Self {
        ConsumeBase { optional: false, booster: false, update: true }
    }
}

/// A resource consumer attached to a [`Block`].
pub trait Consume: Send + Sync + fmt::Debug {
    fn base(&self) -> &ConsumeBase;

    /// `Consume.ignore()` — ignored by validity/update lists.
    fn ignore(&self) -> bool {
        false
    }

    /// `Consume.apply(Block)` — extra filters/fields on the block.
    fn apply(&self, _block: &mut Block) {}

    /// Called when a consumption is triggered manually (`consume()`).
    fn trigger(&self, _build: &mut Building) {}

    /// Per-tick update while the building runs.
    fn update(&self, _build: &mut Building) {}

    /// `[0, 1]` efficiency multiplier based on input.
    fn efficiency(&self, _build: &Building) -> f32 {
        1.0
    }

    /// Multiplier for efficiency; may exceed 1 (does not affect base efficiency).
    fn efficiency_multiplier(&self, _build: &Building) -> f32 {
        1.0
    }

    // --- builders (Java's `optional()`, `boost()`, `update()`) -------------

    fn is_optional(&self) -> bool {
        self.base().optional
    }

    fn is_booster(&self) -> bool {
        self.base().booster
    }

    fn updates(&self) -> bool {
        self.base().update
    }

    fn as_any(&self) -> &dyn std::any::Any;
}

/// Default item-cost multiplier (`Consume.multiplier`).
pub fn one(_build: &Building) -> f32 {
    1.0
}
