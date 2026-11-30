//! Mirrors `mindustry.content.Blocks` — **partial**.
//!
//! `air` must stay the first registered block so that `Block.isAir()`
//! (`id == 0`) matches Java. Buildable blocks are registered in Java's
//! declaration order (skipping blocks that are not ported yet).

use std::sync::Arc;

use crate::ctype::{ContentLoader, UnlockableContent};
use crate::world::blocks::distribution::{
    conveyor, junction, overflow_gate, router, sorter,
};
use crate::world::{Block, Floor};

/// All blocks. Fields mirror the Java static fields.
pub struct Blocks {
    pub air: Arc<Floor>,

    // --- distribution ---
    pub conveyor: Arc<Block>,
    pub junction: Arc<Block>,
    pub sorter: Arc<Block>,
    pub router: Arc<Block>,
    pub overflow_gate: Arc<Block>,
}

impl Blocks {
    /// Creates `Blocks.air` (`AirBlock`) and registers it as content id 0.
    pub fn load(loader: &mut ContentLoader) -> Self {
        let mut air = Floor::new("air");
        air.block_mut().always_replace = true;
        air.block_mut().fills_tile = true;
        air.can_shadow = false;
        air.needs_surface = false;
        air.supports_overlay = false;
        air.block_mut().init_block();
        let air = Arc::new(air);

        loader.handle_content(air.clone());

        // Java declaration order: conveyor, junction, sorter, router,
        // overflowGate (unported blocks in between are skipped).
        let mut conveyor = conveyor("conveyor", 0.035, 5.0);
        conveyor.health = 45;
        let conveyor = arc(loader, conveyor);

        let mut junction = junction("junction");
        junction.health = 30;
        junction.build_cost_multiplier = 3.0;
        let junction = arc(loader, junction);

        let mut sorter = sorter("sorter");
        sorter.build_cost_multiplier = 3.0;
        let sorter = arc(loader, sorter);

        let mut router = router("router");
        router.build_cost_multiplier = 4.0;
        let router = arc(loader, router);

        let mut overflow_gate = overflow_gate("overflow-gate", false);
        overflow_gate.build_cost_multiplier = 3.0;
        let overflow_gate = arc(loader, overflow_gate);

        Blocks {
            air,
            conveyor,
            junction,
            sorter,
            router,
            overflow_gate,
        }
    }

    /// `Blocks.air.asFloor()` (Java `Block.asFloor`).
    pub fn air_floor(&self) -> Arc<Floor> {
        self.air.clone()
    }

    /// The air block used for empty tile slots (`Blocks.air` viewed as a
    /// `Block`).
    pub fn air_block(&self) -> Arc<crate::world::Block> {
        self.air.block.clone()
    }

    /// Name of the air block (used in tests/logging).
    pub fn air_name(&self) -> &str {
        self.air.localized_name()
    }
}

fn arc(loader: &mut ContentLoader, mut block: Block) -> Arc<Block> {
    block.init_block();
    let block = Arc::new(block);
    loader.handle_content(block.clone());
    block
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::{Content, ContentType};
    use crate::world::World;

    #[test]
    fn air_is_first_block_and_is_air() {
        let mut loader = ContentLoader::new();
        let blocks = Blocks::load(&mut loader);
        assert_eq!(blocks.air.id(), 0);
        assert!(blocks.air.block.is_air());
        assert!(blocks.air_block().is_air());
        assert!(!blocks.air.block.solid);
        assert!(blocks.air.block.always_replace);
        assert!(!blocks.air.can_shadow);
        assert_eq!(loader.get_by(ContentType::Block).len(), 6);
        assert_eq!(blocks.air_name(), "air");
    }

    #[test]
    fn world_starts_full_of_air() {
        let mut loader = ContentLoader::new();
        let blocks = Blocks::load(&mut loader);
        let world = World::new(3, 3, blocks.air_floor());
        for tile in world.tiles.iter() {
            assert!(tile.block().is_air());
            assert!(tile.floor().block.is_air());
            assert!(tile.passable());
        }
    }

    #[test]
    fn distribution_blocks_register_in_java_order() {
        let mut loader = ContentLoader::new();
        let blocks = Blocks::load(&mut loader);
        assert_eq!(blocks.air.id(), 0);
        assert_eq!(blocks.conveyor.id(), 1);
        assert_eq!(blocks.junction.id(), 2);
        assert_eq!(blocks.sorter.id(), 3);
        assert_eq!(blocks.router.id(), 4);
        assert_eq!(blocks.overflow_gate.id(), 5);

        assert_eq!(blocks.conveyor.name, "conveyor");
        assert_eq!(blocks.conveyor.health, 45);
        assert_eq!(blocks.conveyor.item_capacity, 3);
        assert!(blocks.conveyor.rotate && blocks.conveyor.update);
        assert_eq!(blocks.junction.health, 30);
        assert_eq!(blocks.junction.buffer_capacity, 6);
        assert!(blocks.router.no_update_disabled);
        assert!(blocks.overflow_gate.instant_transfer);
        assert_eq!(blocks.overflow_gate.item_capacity, 0);
    }
}
