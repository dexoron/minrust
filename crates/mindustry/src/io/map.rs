//! Headless tile-map serialization.

use std::sync::Arc;

use arc::util::io::{Reads, Writes};

use crate::ctype::{Content, ContentLoader, ContentType};
use crate::world::{Block, Floor, Tile, World};

const MAP_MAGIC: i32 = 0x4D4D4150; // "MMAP"
const MAP_VERSION: i32 = 1;

pub struct MapIO;

impl MapIO {
    /// Writes dimensions, content IDs, tile metadata and the floor/overlay/block
    /// references. Buildings are deliberately excluded; they are world state.
    pub fn write(world: &World) -> Vec<u8> {
        let mut out = Writes::new();
        out.i(MAP_MAGIC);
        out.i(MAP_VERSION);
        out.i(world.tiles.width);
        out.i(world.tiles.height);
        for y in 0..world.tiles.height {
            for x in 0..world.tiles.width {
                let tile = world.tiles.getn(x, y);
                out.s(tile.floor().id() as i32);
                out.s(tile.overlay().id() as i32);
                out.s(tile.block().id() as i32);
                out.b(tile.data as i32);
                out.b(tile.floor_data as i32);
                out.b(tile.overlay_data as i32);
                out.i(tile.extra_data);
            }
        }
        out.into_bytes()
    }

    /// Reads a map using the explicit content registry. Unknown or removed
    /// content IDs are rejected instead of silently turning into air.
    pub fn read(bytes: &[u8], content: &ContentLoader) -> World {
        let mut input = Reads::new(bytes);
        if input.i() != MAP_MAGIC {
            panic!("Invalid map magic");
        }
        if input.i() != MAP_VERSION {
            panic!("Unsupported map version");
        }
        let width = input.i();
        let height = input.i();
        if width <= 0 || height <= 0 || (width as i64) * (height as i64) > 16_000_000 {
            panic!("Invalid map dimensions: {width}x{height}");
        }
        let air = resolve_floor(content, 0);
        let mut world = World::new(width, height, air.clone());
        for y in 0..height {
            for x in 0..width {
                let floor = resolve_floor(content, input.s());
                let overlay = resolve_floor(content, input.s());
                let block = resolve_block(content, input.s());
                let tile = Tile::with_block(x, y, floor, overlay, block);
                world.tiles.set(x, y, tile);
                let tile = world.tiles.getn_mut(x, y);
                tile.data = input.b();
                tile.floor_data = input.b();
                tile.overlay_data = input.b();
                tile.extra_data = input.i();
            }
        }
        if !input.is_empty() {
            panic!("Trailing bytes after map");
        }
        world
    }
}

fn resolve_floor(content: &ContentLoader, id: i16) -> Arc<Floor> {
    content
        .get_by_id(ContentType::Block, id)
        .and_then(|value| Arc::downcast::<Floor>(value).ok())
        .unwrap_or_else(|| panic!("Unknown floor content id: {id}"))
}

fn resolve_block(content: &ContentLoader, id: i16) -> Arc<Block> {
    content
        .get_by_id(ContentType::Block, id)
        .and_then(|value| match Arc::downcast::<Block>(value) {
            Ok(block) => Some(block),
            Err(value) => Arc::downcast::<Floor>(value)
                .ok()
                .map(|floor| floor.block.clone()),
        })
        .unwrap_or_else(|| panic!("Unknown block content id: {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{
        blocks::Blocks, items::Items, liquids::Liquids, status_effects::StatusEffects,
    };
    use crate::world::Tile;

    fn content() -> (Blocks, ContentLoader) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks = Blocks::load(&mut loader, &items, &liquids);
        (blocks, loader)
    }

    #[test]
    fn roundtrip_preserves_tiles_and_metadata() {
        let (blocks, loader) = content();
        let mut world = World::new(2, 2, blocks.air_floor());
        world.tiles.set(
            1,
            0,
            Tile::with_block(
                1,
                0,
                blocks.air_floor(),
                blocks.air_floor(),
                blocks.conveyor.clone(),
            ),
        );
        let tile = world.tiles.getn_mut(1, 0);
        tile.data = -3;
        tile.floor_data = 7;
        tile.overlay_data = -8;
        tile.extra_data = 123456;

        let restored = MapIO::read(&MapIO::write(&world), &loader);
        let tile = restored.tiles.getn(1, 0);
        assert_eq!(restored.tiles.width, 2);
        assert_eq!(restored.tiles.height, 2);
        assert_eq!(tile.block().id(), blocks.conveyor.id());
        assert_eq!(tile.data, -3);
        assert_eq!(tile.floor_data, 7);
        assert_eq!(tile.overlay_data, -8);
        assert_eq!(tile.extra_data, 123456);
    }

    #[test]
    #[should_panic(expected = "Invalid map magic")]
    fn invalid_magic_is_rejected() {
        MapIO::read(&[0, 0, 0, 0], &ContentLoader::new());
    }
}
