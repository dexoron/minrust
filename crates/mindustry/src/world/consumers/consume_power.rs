//! Mirrors `mindustry.world.consumers.ConsumePower`.
//!
//! The Java `Consume` base class (efficiency/trigger/display machinery) is not
//! ported; only the power consumer data and its `requestedPower` calculation
//! are needed by the power graph.

use crate::world::building::Building;

/// Consumer class for blocks which consume power while connected to a graph.
#[derive(Debug, Clone, Copy)]
pub struct ConsumePower {
    /// The maximum amount of power which can be processed per tick.
    pub usage: f32,
    /// The maximum power capacity, in power units.
    pub capacity: f32,
    /// Whether this module can store power.
    pub buffered: bool,
}

impl ConsumePower {
    pub fn new(usage: f32, capacity: f32, buffered: bool) -> Self {
        ConsumePower { usage, capacity, buffered }
    }

    /// `ConsumePower.ignore()` — buffered consumers are ignored for efficiency.
    pub fn ignore(&self) -> bool {
        self.buffered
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
    fn requested_power_branches() {
        // `requestedPower` needs a `Building`; the arithmetic of the unbuffered
        // branch is exercised through the power graph tests. Here only the
        // argument-independent parts are checked.
        let c = ConsumePower::new(2.0, 0.0, false);
        assert!(!c.ignore());
        assert_eq!(c.usage, 2.0);

        let b = ConsumePower::new(0.0, 100.0, true);
        assert!(b.ignore());
        assert_eq!(b.capacity, 100.0);
    }
}