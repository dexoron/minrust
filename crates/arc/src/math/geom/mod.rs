//! Mirrors `arc.math.geom`.

mod geometry;
mod point2;
mod quad_tree;
mod rect;
mod vec2;

pub use geometry::{
    circle, circle_bounded, d4, d4x, d4y, d8, d8edge, D4, D4C, D4X, D4Y, D8, D8EDGE,
};
pub use geometry::overlap;
pub use point2::Point2;
pub use quad_tree::{QuadTree, QuadTreeObject, RectObject};
pub use rect::Rect;
pub use vec2::Vec2;

/// Mirrors `arc.math.geom.Position`.
pub trait Position {
    fn get_x(&self) -> f32;
    fn get_y(&self) -> f32;
}
