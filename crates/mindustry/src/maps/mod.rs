//! Headless map generation primitives.

use crate::world::{Floor, World};
use std::sync::Arc;

pub trait MapGenerator: Send + Sync {
    fn generate(&self, world: &mut World);
}
pub struct EmptyGenerator {
    pub floor: Arc<Floor>,
}
impl MapGenerator for EmptyGenerator {
    fn generate(&self, world: &mut World) {
        let width = world.tiles.width;
        let height = world.tiles.height;
        for y in 0..height {
            for x in 0..width {
                world.set_floor(x, y, self.floor.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Floor;

    #[test]
    fn empty_generator_fills_every_tile() {
        let air = Arc::new(Floor::new("air"));
        let stone = Arc::new(Floor::new("stone"));
        let mut world = World::new(3, 2, air);
        EmptyGenerator {
            floor: stone.clone(),
        }
        .generate(&mut world);
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(world.tile(x, y).unwrap().floor().block.name, "stone");
            }
        }
    }
}
