//! Mirrors `arc.math.geom.Rect`.
//!
//! `(x, y)` is the bottom-left corner, as in libGDX.

use super::Vec2;

/// A 2D rectangle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Rect { x, y, width, height }
    }

    pub fn set(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self
    }

    pub fn set_rect(&mut self, rect: &Rect) -> &mut Self {
        self.set(rect.x, rect.y, rect.width, rect.height)
    }

    /// Sets this rectangle to a square centered on `(x, y)`.
    pub fn set_centered(&mut self, x: f32, y: f32, size: f32) -> &mut Self {
        self.set(x - size / 2.0, y - size / 2.0, size, size)
    }

    /// Sets this rectangle to `width`x`height` centered on `(x, y)`.
    pub fn set_centered_wh(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.set(x - width / 2.0, y - height / 2.0, width, height)
    }

    /// Moves the rectangle so that its center is at `(x, y)`.
    pub fn set_center(&mut self, x: f32, y: f32) -> &mut Self {
        self.set_position(x - self.width / 2.0, y - self.height / 2.0)
    }

    pub fn set_position(&mut self, x: f32, y: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    pub fn set_size(&mut self, width: f32, height: f32) -> &mut Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Sets a square size.
    pub fn set_size_square(&mut self, size: f32) -> &mut Self {
        self.set_size(size, size)
    }

    pub fn move_by(&mut self, cx: f32, cy: f32) -> &mut Self {
        self.x += cx;
        self.y += cy;
        self
    }

    pub fn get_center(&self, out: &mut Vec2) {
        out.set_xy(self.x + self.width / 2.0, self.y + self.height / 2.0);
    }

    pub fn overlaps(&self, r: &Rect) -> bool {
        self.x < r.x + r.width
            && self.x + self.width > r.x
            && self.y < r.y + r.height
            && self.y + self.height > r.y
    }

    pub fn overlaps_xywh(&self, rx: f32, ry: f32, rwidth: f32, rheight: f32) -> bool {
        self.x < rx + rwidth
            && self.x + self.width > rx
            && self.y < ry + rheight
            && self.y + self.height > ry
    }

    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        self.x <= x && self.x + self.width >= x && self.y <= y && self.y + self.height >= y
    }

    pub fn contains_rect(&self, rect: &Rect) -> bool {
        let xmin = rect.x;
        let xmax = xmin + rect.width;
        let ymin = rect.y;
        let ymax = ymin + rect.height;
        ((xmin > self.x && xmin < self.x + self.width) && (xmax > self.x && xmax < self.x + self.width))
            && ((ymin > self.y && ymin < self.y + self.height) && (ymax > self.y && ymax < self.y + self.height))
    }

    pub fn grow(&mut self, amount: f32) -> &mut Self {
        self.grow_xy(amount, amount)
    }

    pub fn grow_xy(&mut self, amount_x: f32, amount_y: f32) -> &mut Self {
        self.x -= amount_x / 2.0;
        self.y -= amount_y / 2.0;
        self.width += amount_x;
        self.height += amount_y;
        self
    }

    pub fn merge(&mut self, rect: &Rect) -> &mut Self {
        let min_x = self.x.min(rect.x);
        let max_x = (self.x + self.width).max(rect.x + rect.width);
        self.x = min_x;
        self.width = max_x - min_x;

        let min_y = self.y.min(rect.y);
        let max_y = (self.y + self.height).max(rect.y + rect.height);
        self.y = min_y;
        self.height = max_y - min_y;
        self
    }

    pub fn merge_point(&mut self, x: f32, y: f32) -> &mut Self {
        let min_x = self.x.min(x);
        let max_x = (self.x + self.width).max(x);
        self.x = min_x;
        self.width = max_x - min_x;

        let min_y = self.y.min(y);
        let max_y = (self.y + self.height).max(y);
        self.y = min_y;
        self.height = max_y - min_y;
        self
    }

    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    pub fn perimeter(&self) -> f32 {
        2.0 * (self.width + self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_and_overlap() {
        let mut r = Rect::default();
        r.set_centered(10.0, 20.0, 8.0);
        assert_eq!((r.x, r.y, r.width, r.height), (6.0, 16.0, 8.0, 8.0));

        let mut other = Rect::default();
        other.set_centered(14.0, 20.0, 8.0); // x range [10, 18]: overlaps [6, 14]
        assert!(r.overlaps(&other));
        other.set_centered(18.0, 20.0, 8.0); // x range [14, 22]: edges touch only
        assert!(!r.overlaps(&other));
        other.set_centered(17.0, 20.0, 8.0);
        assert!(r.overlaps(&other));
        assert!(r.contains_point(10.0, 20.0));
        assert!(!r.contains_point(15.0, 20.0));
    }

    #[test]
    fn merge_and_grow() {
        let mut a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(5.0, 5.0, 10.0, 10.0);
        a.merge(&b);
        assert_eq!((a.x, a.y, a.width, a.height), (0.0, 0.0, 15.0, 15.0));

        a.grow(2.0);
        assert_eq!((a.x, a.y, a.width, a.height), (-1.0, -1.0, 17.0, 17.0));
        assert_eq!(a.area(), 289.0);
    }
}
