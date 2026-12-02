//! Mirrors `mindustry.world.blocks.defense` (ported blocks).

use crate::world::Block;

/// Creates a `Wall` (`Wall(String)`).
pub fn wall(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.solid = true;
    b.destructible = true;
    b.build_cost_multiplier = 6.0;
    b.can_overdrive = false;
    b
}