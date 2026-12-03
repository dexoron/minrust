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

/// A small 2D camera used by both CPU and future GPU backends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2d {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub viewport_width: f32,
    pub viewport_height: f32,
}

impl Camera2d {
    pub fn new(viewport_width: f32, viewport_height: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            viewport_width,
            viewport_height,
        }
    }

    pub fn world_to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.x) * self.zoom, (y - self.y) * self.zoom)
    }

    pub fn screen_to_world(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.zoom + self.x, y / self.zoom + self.y)
    }

    pub fn visible(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        let (screen_x, screen_y) = self.world_to_screen(x, y);
        let screen_width = width * self.zoom;
        let screen_height = height * self.zoom;
        screen_x < self.viewport_width
            && screen_y < self.viewport_height
            && screen_x + screen_width > 0.0
            && screen_y + screen_height > 0.0
    }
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
        self.render_camera(world, None)
    }

    pub fn render_camera(&self, world: &World, camera: Option<&Camera2d>) -> RenderFrame {
        let mut frame = RenderFrame::new();
        frame.clear(self.background);
        for tile in world.tiles.iter() {
            let color = tile.block().map_color;
            let quad = TileQuad {
                x: tile.x as f32 * self.tile_size,
                y: tile.y as f32 * self.tile_size,
                size: self.tile_size,
                color,
            };
            if let Some(camera) = camera {
                if !camera.visible(quad.x, quad.y, quad.size, quad.size) {
                    continue;
                }
                let (x, y) = camera.world_to_screen(quad.x, quad.y);
                frame.tile(TileQuad {
                    x,
                    y,
                    size: quad.size * camera.zoom,
                    color,
                });
            } else {
                frame.tile(quad);
            }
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

    #[test]
    fn camera_transforms_and_clips_tiles() {
        let mut loader = crate::ctype::ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks = Blocks::load(&mut loader, &items, &liquids);
        let world = World::new(4, 1, blocks.air_floor());
        let mut camera = Camera2d::new(16.0, 8.0);
        camera.zoom = 2.0;
        camera.x = 8.0;

        let frame = WorldRenderer::default().render_camera(&world, Some(&camera));
        assert_eq!(frame.commands.len(), 2); // clear + the tile at world x=8
        assert!(matches!(
            frame.commands[1],
            RenderCommand::Tile(TileQuad {
                x: 0.0,
                size: 16.0,
                ..
            })
        ));
        assert_eq!(camera.screen_to_world(0.0, 0.0), (8.0, 0.0));
    }
}
