//! Mirrors `arc.math.geom.Point2`.

/// A point in a 2D grid, with integer x and y coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Point2 {
    pub x: i32,
    pub y: i32,
}

impl Point2 {
    pub const fn new(x: i32, y: i32) -> Self {
        Point2 { x, y }
    }

    /// A copy of `point`.
    pub const fn from_point(point: &Point2) -> Self {
        Point2 { x: point.x, y: point.y }
    }

    /// `Point2.unpack(int)`: `(short)(pos >>> 16)`, `(short)(pos & 0xFFFF)`.
    pub fn unpack(pos: i32) -> Self {
        Point2 { x: Point2::x(pos), y: Point2::y(pos) }
    }

    /// `Point2.pack(int, int)`: both components narrowed to shorts.
    pub fn pack(x: i32, y: i32) -> i32 {
        ((x as i16 as i32) << 16) | ((y as i16 as i32) & 0xFFFF)
    }

    /// `Point2.x(int)`: the high 16 bits, sign-extended.
    pub fn x(pos: i32) -> i32 {
        ((pos as u32) >> 16) as u16 as i16 as i32
    }

    /// `Point2.y(int)`: the low 16 bits, sign-extended.
    pub fn y(pos: i32) -> i32 {
        (pos & 0xFFFF) as u16 as i16 as i32
    }

    /// `pack()` for this point.
    pub fn to_packed(&self) -> i32 {
        Point2::pack(self.x, self.y)
    }

    pub fn set(&mut self, point: &Point2) -> &mut Self {
        self.x = point.x;
        self.y = point.y;
        self
    }

    pub fn set_xy(&mut self, x: i32, y: i32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    pub fn dst2(&self, other: &Point2) -> f32 {
        let xd = other.x - self.x;
        let yd = other.y - self.y;
        (xd * xd + yd * yd) as f32
    }

    pub fn dst2_xy(&self, x: i32, y: i32) -> f32 {
        let xd = x - self.x;
        let yd = y - self.y;
        (xd * xd + yd * yd) as f32
    }

    pub fn dst(&self, other: &Point2) -> f32 {
        self.dst2(other).sqrt()
    }

    pub fn dst_xy(&self, x: i32, y: i32) -> f32 {
        self.dst2_xy(x, y).sqrt()
    }

    pub fn add(&mut self, other: &Point2) -> &mut Self {
        self.x += other.x;
        self.y += other.y;
        self
    }

    pub fn add_xy(&mut self, x: i32, y: i32) -> &mut Self {
        self.x += x;
        self.y += y;
        self
    }

    pub fn sub(&mut self, other: &Point2) -> &mut Self {
        self.x -= other.x;
        self.y -= other.y;
        self
    }

    pub fn sub_xy(&mut self, x: i32, y: i32) -> &mut Self {
        self.x -= x;
        self.y -= y;
        self
    }

    pub fn cpy(&self) -> Point2 {
        *self
    }

    /// Rotates this point in 90-degree increments several times.
    pub fn rotate(&mut self, steps: i32) -> &mut Self {
        for _ in 0..steps.abs() {
            let x = self.x;
            if steps >= 0 {
                self.x = -self.y;
                self.y = x;
            } else {
                self.x = self.y;
                self.y = -x;
            }
        }
        self
    }

    pub fn equals_xy(&self, x: i32, y: i32) -> bool {
        self.x == x && self.y == y
    }

    pub fn equals(x: i32, y: i32, ox: i32, oy: i32) -> bool {
        x == ox && y == oy
    }
}

impl std::fmt::Display for Point2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_roundtrip() {
        for (x, y) in [(-20, -2), (0, 0), (12345, -12345), (i16::MIN as i32, i16::MAX as i32)] {
            let packed = Point2::pack(x, y);
            assert_eq!(Point2::x(packed), x, "x mismatch for ({x}, {y})");
            assert_eq!(Point2::y(packed), y, "y mismatch for ({x}, {y})");
            let p = Point2::unpack(packed);
            assert_eq!(p, Point2::new(x, y));
        }
    }

    #[test]
    fn narrows_to_short() {
        // 70000 narrows to 4464, like Java's `(short)` cast.
        assert_eq!(Point2::pack(70000, 0), Point2::pack(70000i32 as i16 as i32, 0));
        assert_eq!(Point2::unpack(Point2::pack(70000, 0)).x, 70000i32 as i16 as i32);
    }

    #[test]
    fn rotate_and_distance() {
        let mut p = Point2::new(1, 0);
        p.rotate(1);
        assert_eq!(p, Point2::new(0, 1));
        p.rotate(-1);
        assert_eq!(p, Point2::new(1, 0));

        let a = Point2::new(0, 0);
        let b = Point2::new(3, 4);
        assert_eq!(a.dst(&b), 5.0);
        assert_eq!(a.dst2(&b), 25.0);
    }
}
