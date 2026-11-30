//! Mirrors `mindustry.world.consumers.ConsumePower`.

use crate::world::building::Building;
use crate::world::Block;

use super::consume::{Consume, ConsumeBase};

/// Consumer class for blocks which consume power while connected to a graph.
#[derive(Debug, Clone, Copy)]
pub struct ConsumePower {
    pub base: ConsumeBase,
    /// The maximum amount of power which can be processed per tick.
    pub usage: f32,
    /// The maximum power capacity, in power units.
    pub capacity: f32,
    /// Whether this module can store power.
    pub buffered: bool,
}

impl ConsumePower {
    pub fn new(usage: f32, capacity: f32, buffered: bool) -> Self {
        ConsumePower { base: ConsumeBase::default(), usage, capacity, buffered }
    }

    /// `ConsumePower.requestedPower(Building)`.
    pub fn requested_power(&self, entity: &Building) -> f32 {
        if self.buffered {
            let status = entity.power.as_ref().map(|p| p.status).unwrap_or(0.0);
            (1.0 - status) * self.capacity
        } else {
            self.usage * if entity.should_consume() { 1.0 } else { 0.0 }
        }
    }
}

impl Consume for ConsumePower {
    fn base(&self) -> &ConsumeBase {
        &self.base
    }

    fn ignore(&self) -> bool {
        self.buffered
    }

    fn apply(&self, block: &mut Block) {
        block.has_power = true;
        block.cons_power = Some(*self);
    }

    fn efficiency(&self, build: &Building) -> f32 {
        build.power.as_ref().map(|p| p.status).unwrap_or(0.0)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Mirrors `Block.consumePower(float powerPerTick)`.
pub fn consume_power(usage: f32) -> ConsumePower {
    ConsumePower::new(usage, 0.0, false)
}

/// Mirrors `Block.consumePowerBuffered(float powerCapacity)`.
pub fn consume_power_buffered(capacity: f32) -> ConsumePower {
    ConsumePower::new(0.0, capacity, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_requested_power_math() {
        let c = ConsumePower::new(2.0, 0.0, false);
        assert!(!c.ignore());
        assert!(!c.is_optional());
        assert!(c.updates());
        assert_eq!(c.usage, 2.0);

        let b = ConsumePower::new(0.0, 100.0, true);
        assert!(b.ignore());
        assert_eq!(b.capacity, 100.0);
    }
}