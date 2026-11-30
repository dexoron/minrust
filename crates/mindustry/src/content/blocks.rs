//! Mirrors `mindustry.content.Blocks` — **partial**.
//!
//! Only `air` exists so far; it must stay the first registered block so that
//! `Block.isAir()` (`id == 0`) matches Java. Environment floors/walls and the
//! buildable blocks are added in Java's declaration order as they are ported.

use std::sync::Arc;

use crate::ctype::{ContentLoader, UnlockableContent};
use crate::world::Floor;

/// All blocks. Fields mirror the Java static fields.
pub struct Blocks {
    pub air: Arc<Floor>,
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

        Blocks { air }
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
        assert_eq!(loader.get_by(ContentType::Block).len(), 1);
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
}