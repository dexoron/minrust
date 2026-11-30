//! Mirrors `arc.math.geom`.

mod geometry;
mod quad_tree;
mod rect;
mod vec2;

pub use geometry::overlap;
pub use quad_tree::{QuadTree, QuadTreeObject, RectObject};
pub use rect::Rect;
pub use vec2::Vec2;

/// Mirrors `arc.math.geom.Position`.
pub trait Position {
    fn get_x(&self) -> f32;
    fn get_y(&self) -> f32;
}
