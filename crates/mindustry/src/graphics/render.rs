//! Backend-neutral render commands for the first headless rendering layer.

use arc::graphics::Color;

use crate::world::World;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileQuad {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RenderCommand {
    Clear(Color),
    Tile(TileQuad),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderFrame {
    pub commands: Vec<RenderCommand>,
}

impl RenderFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self, color: Color) {
        self.commands.push(RenderCommand::Clear(color));
    }

    pub fn tile(&mut self, quad: TileQuad) {
        self.commands.push(RenderCommand::Tile(quad));
    }
}

/// Converts the simulation's visible tile state into backend-neutral commands.
/// A GPU, terminal or debug backend can consume the resulting frame later.
#[derive(Debug, Clone, Copy)]
pub struct WorldRenderer {
    pub tile_size: f32,
    pub background: Color,
}

impl Default for WorldRenderer {
    fn default() -> Self {
        Self {
            tile_size: crate::VARS_TILESIZE,
            background: Color::BLACK,
        }
    }
}

impl WorldRenderer {
    pub fn render(&self, world: &World) -> RenderFrame {
        let mut frame = RenderFrame::new();
        frame.clear(self.background);
        for tile in world.tiles.iter() {
            let color = tile.block().map_color;
            frame.tile(TileQuad {
                x: tile.x as f32 * self.tile_size,
                y: tile.y as f32 * self.tile_size,
                size: self.tile_size,
                color,
            });
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{
        blocks::Blocks, items::Items, liquids::Liquids, status_effects::StatusEffects,
    };

    #[test]
    fn renders_one_command_per_tile_after_clear() {
        let mut loader = crate::ctype::ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks = Blocks::load(&mut loader, &items, &liquids);
        let world = World::new(2, 3, blocks.air_floor());

        let frame = WorldRenderer::default().render(&world);
        assert_eq!(frame.commands.len(), 7);
        assert!(matches!(
            frame.commands[0],
            RenderCommand::Clear(Color { .. })
        ));
        assert!(matches!(
            frame.commands[1],
            RenderCommand::Tile(TileQuad { x: 0.0, y: 0.0, .. })
        ));
        assert!(matches!(
            frame.commands[6],
            RenderCommand::Tile(TileQuad {
                x: 8.0,
                y: 16.0,
                ..
            })
        ));
    }
}
