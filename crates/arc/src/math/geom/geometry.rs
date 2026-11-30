//! Mirrors `arc.math.geom.Geometry` (the parts needed so far).

use crate::math::Mathf;

use super::{Point2, Rect, Vec2};

/// Points representing cardinal directions, starting at the left and going
/// counter-clockwise (`Geometry.d4`).
pub const D4: [Point2; 4] =
    [Point2::new(1, 0), Point2::new(0, 1), Point2::new(-1, 0), Point2::new(0, -1)];

/// Cardinal directions plus a center point (`Geometry.d4c`).
pub const D4C: [Point2; 5] = [
    Point2::new(1, 0),
    Point2::new(0, 1),
    Point2::new(-1, 0),
    Point2::new(0, -1),
    Point2::new(0, 0),
];

pub const D4X: [i32; 4] = [1, 0, -1, 0];
pub const D4Y: [i32; 4] = [0, 1, 0, -1];

/// Points representing 8 directions (`Geometry.d8`).
pub const D8: [Point2; 8] = [
    Point2::new(1, 0),
    Point2::new(1, 1),
    Point2::new(0, 1),
    Point2::new(-1, 1),
    Point2::new(-1, 0),
    Point2::new(-1, -1),
    Point2::new(0, -1),
    Point2::new(1, -1),
];

/// The four diagonal directions (`Geometry.d8edge`).
pub const D8EDGE: [Point2; 4] =
    [Point2::new(1, 1), Point2::new(-1, 1), Point2::new(-1, -1), Point2::new(1, -1)];

/// `Geometry.d4(int)`.
pub fn d4(i: i32) -> Point2 {
    D4[Mathf::mod_i(i, 4) as usize]
}

/// `Geometry.d4x(int)`.
pub fn d4x(i: i32) -> i32 {
    D4X[Mathf::mod_i(i, 4) as usize]
}

/// `Geometry.d4y(int)`.
pub fn d4y(i: i32) -> i32 {
    D4Y[Mathf::mod_i(i, 4) as usize]
}

/// `Geometry.d8(int)`.
pub fn d8(i: i32) -> Point2 {
    D8[Mathf::mod_i(i, 8) as usize]
}

/// `Geometry.d8edge(int)`.
pub fn d8edge(i: i32) -> Point2 {
    D8EDGE[Mathf::mod_i(i, 4) as usize]
}

/// `Geometry.circle(int, int, int, Intc2)`: every in-radius coordinate around
/// `(x, y)` (unbounded, the caller clamps).
pub fn circle(x: i32, y: i32, radius: i32, cons: &mut impl FnMut(i32, i32)) {
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            if Mathf::within_origin(dx as f32, dy as f32, radius as f32) {
                cons(dx + x, dy + y);
            }
        }
    }
}

/// `Geometry.circle(int, int, int, int, int, Intc2)`: clamped to a
/// `width`×`height` grid.
pub fn circle_bounded(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    cons: &mut impl FnMut(i32, i32),
) {
    for dx in (x - radius).max(0)..=(x + radius).min(width - 1) {
        for dy in (y - radius).max(0)..=(y + radius).min(height - 1) {
            if Mathf::within(dx as f32, dy as f32, x as f32, y as f32, radius as f32) {
                cons(dx, dy);
            }
        }
    }
}

/// Checks for collisions between two rectangles and returns the delta vector
/// that should be applied to `a`.
///
/// Java reuses the static `tmp1`; this returns a new vector.
pub fn overlap(a: &Rect, b: &Rect, x_axis: bool) -> Vec2 {
    let mut penetration = 0.0f32;
    let mut axis = Vec2::zero();

    let ax = a.x + a.width / 2.0;
    let bx = b.x + b.width / 2.0;
    let ay = a.y + a.height / 2.0;
    let by = b.y + b.height / 2.0;

    // Vector from A to B.
    let nx = ax - bx;
    let ny = ay - by;

    let aex = a.width / 2.0;
    let bex = b.width / 2.0;

    let x_overlap = aex + bex - nx.abs();
    if x_overlap.abs() > 0.0 {
        let aey = a.height / 2.0;
        let bey = b.height / 2.0;

        let y_overlap = aey + bey - ny.abs();
        if y_overlap.abs() > 0.0 {
            // Find out which axis is the axis of least penetration.
            if x_overlap.abs() < y_overlap.abs() {
                axis.x = if nx < 0.0 { 1.0 } else { -1.0 };
                axis.y = 0.0;
                penetration = x_overlap;
            } else {
                axis.x = 0.0;
                axis.y = if ny < 0.0 { 1.0 } else { -1.0 };
                penetration = y_overlap;
            }
        }
    }

    let _ = x_axis;
    let m = penetration.max(0.0);

    // Apply correctional impulse.
    let cx = m * axis.x;
    let cy = m * axis.y;

    Vec2::new(-cx, -cy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlap_picks_least_penetration() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        // b overlaps 2 units on x, 4 on y -> push out on x.
        let b = Rect::new(8.0, 6.0, 10.0, 10.0);
        let v = overlap(&a, &b, true);
        assert_eq!(v, Vec2::new(-2.0, 0.0));

        let b = Rect::new(4.0, 8.0, 10.0, 10.0);
        let v = overlap(&a, &b, false);
        assert_eq!(v, Vec2::new(0.0, -2.0));
    }
}
