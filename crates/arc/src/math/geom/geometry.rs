//! Mirrors `arc.math.geom.Geometry` (the parts needed so far).

use super::{Rect, Vec2};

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
