//! Mirrors `arc.math.geom.Vec2`.

use std::fmt;

use crate::math::geom::Position;
use crate::math::interp::Interp;
use crate::math::mathf::Mathf;
use crate::math::rand::Rand;
use crate::util::time::Time;

/// Encapsulates a 2D vector.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    /// Constructs a new vector at (0,0).
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    pub const fn zero() -> Self {
        Vec2 { x: 0.0, y: 0.0 }
    }

    pub const fn x_axis() -> Self {
        Vec2 { x: 1.0, y: 0.0 }
    }

    pub const fn y_axis() -> Self {
        Vec2 { x: 0.0, y: 1.0 }
    }

    pub fn trns(&mut self, angle: f32, amount: f32) -> &mut Self {
        self.set_xy(amount, 0.0).rotate(angle)
    }

    pub fn trns_xy(&mut self, angle: f32, x: f32, y: f32) -> &mut Self {
        self.set_xy(x, y).rotate(angle)
    }

    pub fn trns_exact(&mut self, angle: f32, amount: f32) -> &mut Self {
        self.set_xy(amount, 0.0)
            .rotate_rad_exact(angle * Mathf::DEGREES_TO_RADIANS)
    }

    /// Snaps this vector's coordinates to integers.
    pub fn snap(&mut self) -> &mut Self {
        self.set_xy(self.x as i32 as f32, self.y as i32 as f32)
    }

    pub fn cpy(&self) -> Vec2 {
        *self
    }

    pub fn len(&self) -> f32 {
        ((self.x as f64 * self.x as f64 + self.y as f64 * self.y as f64).sqrt()) as f32
    }

    pub fn len2(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn set(&mut self, v: Vec2) -> &mut Self {
        self.x = v.x;
        self.y = v.y;
        self
    }

    pub fn set_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    pub fn sub(&mut self, v: Vec2) -> &mut Self {
        self.x -= v.x;
        self.y -= v.y;
        self
    }

    pub fn sub_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x -= x;
        self.y -= y;
        self
    }

    pub fn nor(&mut self) -> &mut Self {
        let len = self.len();
        if len != 0.0 {
            self.x /= len;
            self.y /= len;
        }
        self
    }

    pub fn add(&mut self, v: Vec2) -> &mut Self {
        self.x += v.x;
        self.y += v.y;
        self
    }

    pub fn add_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x += x;
        self.y += y;
        self
    }

    pub fn add_scl(&mut self, vec: Vec2, scl: f32) -> &mut Self {
        self.x += vec.x * scl;
        self.y += vec.y * scl;
        self
    }

    pub fn dot(&self, v: Vec2) -> f32 {
        self.x * v.x + self.y * v.y
    }

    pub fn dot_xy(&self, ox: f32, oy: f32) -> f32 {
        self.x * ox + self.y * oy
    }

    pub fn scl(&mut self, scalar: f32) -> &mut Self {
        self.x *= scalar;
        self.y *= scalar;
        self
    }

    pub fn inv(&mut self) -> &mut Self {
        self.scl(-1.0)
    }

    pub fn scl_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x *= x;
        self.y *= y;
        self
    }

    pub fn scl_vec(&mut self, v: Vec2) -> &mut Self {
        self.x *= v.x;
        self.y *= v.y;
        self
    }

    pub fn mul_add(&mut self, vec: Vec2, scalar: f32) -> &mut Self {
        self.x += vec.x * scalar;
        self.y += vec.y * scalar;
        self
    }

    pub fn mul_add_vec(&mut self, vec: Vec2, mul_vec: Vec2) -> &mut Self {
        self.x += vec.x * mul_vec.x;
        self.y += vec.y * mul_vec.y;
        self
    }

    pub fn dst(&self, v: Vec2) -> f32 {
        let x_d = v.x - self.x;
        let y_d = v.y - self.y;
        ((x_d as f64 * x_d as f64 + y_d as f64 * y_d as f64).sqrt()) as f32
    }

    pub fn dst_xy(&self, x: f32, y: f32) -> f32 {
        let x_d = x - self.x;
        let y_d = y - self.y;
        ((x_d as f64 * x_d as f64 + y_d as f64 * y_d as f64).sqrt()) as f32
    }

    pub fn dst2(&self, v: Vec2) -> f32 {
        let x_d = v.x - self.x;
        let y_d = v.y - self.y;
        x_d * x_d + y_d * y_d
    }

    pub fn dst2_xy(&self, x: f32, y: f32) -> f32 {
        let xd = x - self.x;
        let yd = y - self.y;
        xd * xd + yd * yd
    }

    pub fn clamp_length(&mut self, min: f32, max: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 >= max * max {
            self.limit(max)
        } else if len2 <= min * min {
            self.set_length(min)
        } else {
            self
        }
    }

    pub fn limit(&mut self, limit: f32) -> &mut Self {
        self.limit2(limit * limit)
    }

    pub fn limit2(&mut self, limit2: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 > limit2 {
            return self.scl(Mathf::sqrt(limit2 / len2));
        }
        self
    }

    pub fn clamp(&mut self, min: f32, max: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 == 0.0 {
            return self;
        }
        let max2 = max * max;
        if len2 > max2 {
            return self.scl(Mathf::sqrt(max2 / len2));
        }
        let min2 = min * min;
        if len2 < min2 {
            return self.scl(Mathf::sqrt(min2 / len2));
        }
        self
    }

    pub fn set_length(&mut self, len: f32) -> &mut Self {
        self.set_length2(len * len)
    }

    pub fn set_length2(&mut self, len2: f32) -> &mut Self {
        let old_len2 = self.len2();
        if old_len2 == 0.0 || old_len2 == len2 {
            self
        } else {
            self.scl(Mathf::sqrt(len2 / old_len2))
        }
    }

    pub fn clamp_xy(&mut self, minx: f32, miny: f32, maxx: f32, maxy: f32) -> &mut Self {
        self.x = Mathf::clamp_f(self.x, minx, maxx);
        self.y = Mathf::clamp_f(self.y, miny, maxy);
        self
    }

    /// Tries to parse `"(x,y)"`; on failure sets zero.
    pub fn try_from_string(&mut self, v: &str) -> &mut Self {
        if let Some((x, y)) = parse_vec2(v) {
            return self.set_xy(x, y);
        }
        self.set_xy(0.0, 0.0)
    }

    /// Parses `"(x,y)"`.
    pub fn from_string(&mut self, v: &str) -> &mut Self {
        match parse_vec2(v) {
            Some((x, y)) => self.set_xy(x, y),
            None => panic!("Malformed Vec2: {v}"),
        }
    }

    pub fn crs(&self, v: Vec2) -> f32 {
        self.x * v.y - self.y * v.x
    }

    pub fn crs_xy(&self, x: f32, y: f32) -> f32 {
        self.x * y - self.y * x
    }

    /// Angle in degrees relative to the x-axis, between 0 and 360.
    pub fn angle(&self) -> f32 {
        let mut angle = Mathf::atan2(self.x, self.y) * Mathf::RADIANS_TO_DEGREES;
        if angle < 0.0 {
            angle += 360.0;
        }
        angle
    }

    /// Angle in degrees relative to the given vector, between -180 and +180.
    pub fn angle_to(&self, reference: Vec2) -> f32 {
        ((self.crs(reference) as f64).atan2(self.dot(reference) as f64) as f32) * Mathf::RADIANS_TO_DEGREES
    }

    /// Sets this vector to a random direction with the specified length.
    pub fn rnd(&mut self, length: f32) -> &mut Self {
        self.set_to_random_direction().scl(length)
    }

    /// Angle in radians relative to the x-axis.
    pub fn angle_rad(&self) -> f32 {
        (self.y as f64).atan2(self.x as f64) as f32
    }

    /// Angle in radians relative to the given vector.
    pub fn angle_rad_to(&self, reference: Vec2) -> f32 {
        (self.crs(reference) as f64).atan2(self.dot(reference) as f64) as f32
    }

    pub fn set_angle(&mut self, degrees: f32) -> &mut Self {
        self.set_angle_rad(degrees * Mathf::DEGREES_TO_RADIANS)
    }

    pub fn set_angle_rad(&mut self, radians: f32) -> &mut Self {
        self.set_xy(self.len(), 0.0);
        self.rotate_rad(radians);
        self
    }

    pub fn rotate_to(&mut self, angle: f32, speed: f32) -> &mut Self {
        self.set_angle(crate::math::angles::Angles::move_toward(self.angle(), angle, speed))
    }

    pub fn rotate(&mut self, degrees: f32) -> &mut Self {
        self.rotate_rad(degrees * Mathf::DEGREES_TO_RADIANS)
    }

    pub fn rotate_around(&mut self, reference: Vec2, degrees: f32) -> &mut Self {
        self.sub(reference).rotate(degrees).add(reference)
    }

    pub fn rotate_rad(&mut self, radians: f32) -> &mut Self {
        let cos = Mathf::cos(radians);
        let sin = Mathf::sin(radians);
        let new_x = self.x * cos - self.y * sin;
        let new_y = self.x * sin + self.y * cos;
        self.x = new_x;
        self.y = new_y;
        self
    }

    pub fn rotate_rad_exact(&mut self, radians: f32) -> &mut Self {
        let cos = (radians as f64).cos() as f32;
        let sin = (radians as f64).sin() as f32;
        let new_x = self.x * cos - self.y * sin;
        let new_y = self.x * sin + self.y * cos;
        self.x = new_x;
        self.y = new_y;
        self
    }

    pub fn rotate_around_rad(&mut self, reference: Vec2, radians: f32) -> &mut Self {
        self.sub(reference).rotate_rad(radians).add(reference)
    }

    /// Rotates by 90 degrees; `>= 0` is counter-clockwise, `< 0` is clockwise.
    pub fn rotate90(&mut self, dir: i32) -> &mut Self {
        let x = self.x;
        if dir >= 0 {
            self.x = -self.y;
            self.y = x;
        } else {
            self.x = self.y;
            self.y = -x;
        }
        self
    }

    pub fn approach_delta(&mut self, target: Vec2, alpha: f32) -> &mut Self {
        self.approach(target, Time::delta() * alpha)
    }

    pub fn approach(&mut self, target: Vec2, alpha: f32) -> &mut Self {
        let mut dx = self.x - target.x;
        let mut dy = self.y - target.y;
        let alpha2 = alpha * alpha;
        let len2 = Mathf::len2(dx, dy);

        if len2 > alpha2 {
            let scl = Mathf::sqrt(alpha2 / len2);
            dx *= scl;
            dy *= scl;
            self.sub_xy(dx, dy)
        } else {
            self.set_xy(target.x, target.y)
        }
    }

    pub fn lerp_past(&mut self, target: Vec2, alpha: f32) -> &mut Self {
        self.x += (target.x - self.x) * alpha;
        self.y += (target.y - self.y) * alpha;
        self
    }

    pub fn lerp_delta_xy(&mut self, tx: f32, ty: f32, alpha: f32) -> &mut Self {
        let alpha = Mathf::clamp01(alpha * Time::delta());
        let inv = 1.0 - alpha;
        self.x = (self.x * inv) + (tx * alpha);
        self.y = (self.y * inv) + (ty * alpha);
        self
    }

    pub fn lerp_delta_pos(&mut self, target: &dyn Position, alpha: f32) -> &mut Self {
        let alpha = Mathf::clamp01(alpha * Time::delta());
        let inv = 1.0 - alpha;
        self.x = (self.x * inv) + (target.get_x() * alpha);
        self.y = (self.y * inv) + (target.get_y() * alpha);
        self
    }

    pub fn lerp_pos(&mut self, target: &dyn Position, alpha: f32) -> &mut Self {
        let inv = 1.0 - alpha;
        self.x = (self.x * inv) + (target.get_x() * alpha);
        self.y = (self.y * inv) + (target.get_y() * alpha);
        self
    }

    pub fn lerp_xy(&mut self, tx: f32, ty: f32, alpha: f32) -> &mut Self {
        let inv = 1.0 - alpha;
        self.x = (self.x * inv) + (tx * alpha);
        self.y = (self.y * inv) + (ty * alpha);
        self
    }

    pub fn lerp(&mut self, target: Vec2, alpha: f32) -> &mut Self {
        let inv = 1.0 - alpha;
        self.x = (self.x * inv) + (target.x * alpha);
        self.y = (self.y * inv) + (target.y * alpha);
        self
    }

    pub fn interpolate(&mut self, target: Vec2, alpha: f32, interpolation: &Interp) -> &mut Self {
        self.lerp(target, interpolation.apply(alpha))
    }

    pub fn set_to_random_direction(&mut self) -> &mut Self {
        let theta = Mathf::random_range(0.0, Mathf::PI2);
        self.set_xy(Mathf::cos(theta), Mathf::sin(theta))
    }

    pub fn set_to_random_direction_rand(&mut self, rand: &mut Rand) -> &mut Self {
        let theta = rand.random_range(0.0, Mathf::PI2);
        self.set_xy(Mathf::cos(theta), Mathf::sin(theta))
    }

    pub fn epsilon_equals(&self, other: Vec2, epsilon: f32) -> bool {
        if (other.x - self.x).abs() > epsilon {
            return false;
        }
        (other.y - self.y).abs() <= epsilon
    }

    pub fn epsilon_equals_xy(&self, x: f32, y: f32, epsilon: f32) -> bool {
        if (x - self.x).abs() > epsilon {
            return false;
        }
        (y - self.y).abs() <= epsilon
    }

    pub fn is_nan(&self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    pub fn is_infinite(&self) -> bool {
        self.x.is_infinite() || self.y.is_infinite()
    }

    pub fn is_unit(&self) -> bool {
        self.is_unit_margin(0.000000001)
    }

    pub fn is_unit_margin(&self, margin: f32) -> bool {
        (self.len2() - 1.0).abs() < margin
    }

    pub fn is_zero(&self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    pub fn is_zero_margin(&self, margin: f32) -> bool {
        self.len2() < margin
    }

    pub fn is_on_line(&self, other: Vec2) -> bool {
        Mathf::zero(self.x * other.y - self.y * other.x)
    }

    pub fn is_collinear(&self, other: Vec2) -> bool {
        self.is_on_line(other) && self.dot(other) > 0.0
    }

    pub fn is_collinear_opposite(&self, other: Vec2) -> bool {
        self.is_on_line(other) && self.dot(other) < 0.0
    }

    pub fn is_perpendicular(&self, vector: Vec2) -> bool {
        Mathf::zero(self.dot(vector))
    }

    pub fn has_same_direction(&self, vector: Vec2) -> bool {
        self.dot(vector) > 0.0
    }

    pub fn has_opposite_direction(&self, vector: Vec2) -> bool {
        self.dot(vector) < 0.0
    }

    pub fn set_zero(&mut self) -> &mut Self {
        self.x = 0.0;
        self.y = 0.0;
        self
    }
}

impl Position for Vec2 {
    fn get_x(&self) -> f32 {
        self.x
    }
    fn get_y(&self) -> f32 {
        self.y
    }
}

impl std::hash::Hash for Vec2 {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut h: i32 = 1;
        h = 31i32.wrapping_mul(h).wrapping_add(self.x.to_bits() as i32);
        h = 31i32.wrapping_mul(h).wrapping_add(self.y.to_bits() as i32);
        state.write_i32(h);
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

fn parse_vec2(v: &str) -> Option<(f32, f32)> {
    let bytes = v.as_bytes();
    if bytes.len() < 5 || bytes[0] != b'(' || bytes[bytes.len() - 1] != b')' {
        return None;
    }
    let comma = v[1..].find(',')? + 1;
    let x = v[1..comma].trim().parse::<f32>().ok()?;
    let y = v[comma + 1..v.len() - 1].trim().parse::<f32>().ok()?;
    Some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_ops() {
        let mut v = Vec2::new(3.0, 4.0);
        assert_eq!(v.len(), 5.0);
        assert_eq!(v.len2(), 25.0);
        v.add_xy(1.0, 1.0);
        assert_eq!((v.x, v.y), (4.0, 5.0));
        v.nor();
        assert!((v.len() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn rotate_90() {
        let mut v = Vec2::new(1.0, 0.0);
        v.rotate90(1);
        assert!(v.epsilon_equals(Vec2::new(0.0, 1.0), 1e-6));
        v.rotate90(-1);
        assert!(v.epsilon_equals(Vec2::new(1.0, 0.0), 1e-6));
    }

    #[test]
    fn parse_and_display() {
        let mut v = Vec2::zero();
        v.from_string("(1.5,-2.25)");
        assert_eq!(v.to_string(), "(1.5,-2.25)");
        v.try_from_string("garbage");
        assert!(v.is_zero());
    }

    #[test]
    fn limit_clamps() {
        let mut v = Vec2::new(10.0, 0.0);
        v.limit(2.0);
        assert!((v.len() - 2.0).abs() < 1e-5);
    }
}
