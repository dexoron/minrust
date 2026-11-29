//! Mirrors `arc.math.Mathf`.
//!
//! Rust has no overloads, so Java overloads that differ only by parameter types
//! or arity get distinct names (e.g. `clamp` / `clamp01`, `random` / `random_f`).

use std::cell::RefCell;
use std::sync::LazyLock;

use crate::math::geom::Vec2;
use crate::math::rand::Rand;
use crate::util::time::Time;

const SIN_BITS: u32 = 14;
const SIN_MASK: i32 = !(-1i32 << SIN_BITS);
const SIN_COUNT: usize = (SIN_MASK + 1) as usize;
const RAD_FULL: f32 = 3.1415927 * 2.0;
const DEG_FULL: f32 = 360.0;
const RAD_TO_INDEX: f32 = SIN_COUNT as f32 / RAD_FULL;
const DEG_TO_INDEX: f32 = SIN_COUNT as f32 / DEG_FULL;

const BIG_ENOUGH_INT: i32 = 16 * 1024;
const BIG_ENOUGH_FLOOR: f64 = BIG_ENOUGH_INT as f64;
const CEIL: f64 = 0.9999999;
const BIG_ENOUGH_ROUND: f64 = BIG_ENOUGH_INT as f64 + 0.5;

static SIN_TABLE: LazyLock<[f32; SIN_COUNT]> = LazyLock::new(|| {
    let mut table = [0f32; SIN_COUNT];
    for i in 0..SIN_COUNT {
        table[i] = (((i as f32 + 0.5) / SIN_COUNT as f32 * RAD_FULL) as f64).sin() as f32;
    }
    let mut i = 0;
    while i < 360 {
        let idx = ((i as f32 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize;
        table[idx] = ((i as f32 * Mathf::DEGREES_TO_RADIANS) as f64).sin() as f32;
        i += 90;
    }
    table[0] = 0.0;
    table[((90.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = 1.0;
    table[((180.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = 0.0;
    table[((270.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = -1.0;
    table
});

thread_local! {
    static RAND: RefCell<Rand> = RefCell::new(Rand::new());
    static SEEDR: RefCell<Rand> = RefCell::new(Rand::new());
}

/// Mirrors `arc.math.Mathf`.
pub struct Mathf;

impl Mathf {
    pub const FLOAT_ROUNDING_ERROR: f32 = 0.000001;
    pub const PI: f32 = 3.1415927;
    pub const HALF_PI: f32 = Mathf::PI / 2.0;
    pub const PI2: f32 = Mathf::PI * 2.0;
    pub const E: f32 = 2.7182818;
    pub const SQRT2: f32 = std::f32::consts::SQRT_2;
    pub const SQRT3: f32 = 1.7320508;
    /// multiply by this to convert from radians to degrees
    pub const RADIANS_TO_DEGREES: f32 = 180.0 / Mathf::PI;
    pub const RAD_DEG: f32 = Mathf::RADIANS_TO_DEGREES;
    /// multiply by this to convert from degrees to radians
    pub const DEGREES_TO_RADIANS: f32 = Mathf::PI / 180.0;
    pub const DEG_RAD: f32 = Mathf::DEGREES_TO_RADIANS;
    pub const DOUBLE_DEG_RAD: f64 = 0.017453292519943295;
    pub const DOUBLE_RAD_DEG: f64 = 57.29577951308232;

    /// Runs a closure with the global `Mathf.rand` RNG.
    pub fn rand_do<R>(f: impl FnOnce(&mut Rand) -> R) -> R {
        RAND.with(|r| f(&mut r.borrow_mut()))
    }

    /// Returns the sine in radians from a lookup table.
    pub fn sin(radians: f32) -> f32 {
        SIN_TABLE[((radians * RAD_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// Returns the cosine in radians from a lookup table.
    pub fn cos(radians: f32) -> f32 {
        SIN_TABLE[((((radians + Mathf::PI / 2.0) * RAD_TO_INDEX) as i32) & SIN_MASK) as usize]
    }

    /// Returns the sine in radians from a lookup table.
    pub fn sin_deg(degrees: f32) -> f32 {
        SIN_TABLE[((degrees * DEG_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// Returns the cosine in radians from a lookup table.
    pub fn cos_deg(degrees: f32) -> f32 {
        SIN_TABLE[((((degrees + 90.0) * DEG_TO_INDEX) as i32) & SIN_MASK) as usize]
    }

    pub fn absin(scl: f32, mag: f32) -> f32 {
        Mathf::absin_at(Time::time(), scl, mag)
    }

    pub fn absin_at(in_: f32, scl: f32, mag: f32) -> f32 {
        (Mathf::sin_scaled(in_, scl * 2.0, mag) + mag) / 2.0
    }

    pub fn tan(radians: f32, scl: f32, mag: f32) -> f32 {
        (Mathf::sin(radians / scl)) / (Mathf::cos(radians / scl)) * mag
    }

    pub fn sin_scaled_time(scl: f32, mag: f32) -> f32 {
        Mathf::sin(Time::time() / scl) * mag
    }

    pub fn sin_scaled(radians: f32, scl: f32, mag: f32) -> f32 {
        Mathf::sin(radians / scl) * mag
    }

    pub fn cos_scaled(radians: f32, scl: f32, mag: f32) -> f32 {
        Mathf::cos(radians / scl) * mag
    }

    pub fn angle(x: f32, y: f32) -> f32 {
        let mut result = Mathf::atan2(x, y) * Mathf::RAD_DEG;
        if result < 0.0 {
            result += 360.0;
        }
        result
    }

    pub fn angle_exact(x: f32, y: f32) -> f32 {
        let mut result = ((y as f64).atan2(x as f64) as f32) * Mathf::RAD_DEG;
        if result < 0.0 {
            result += 360.0;
        }
        result
    }

    /// Wraps the given angle to the range `[-PI, PI]`.
    pub fn wrap_angle_around_zero(a: f32) -> f32 {
        if a >= 0.0 {
            let mut rotation = a % Mathf::PI2;
            if rotation > Mathf::PI {
                rotation -= Mathf::PI2;
            }
            rotation
        } else {
            let mut rotation = -a % Mathf::PI2;
            if rotation > Mathf::PI {
                rotation -= Mathf::PI2;
            }
            -rotation
        }
    }

    fn atn(i: f64) -> f32 {
        let n = i.abs();
        let c = (n - 1.0) / (n + 1.0);
        let c2 = c * c;
        let c3 = c * c2;
        let c5 = c3 * c2;
        let c7 = c5 * c2;
        let c9 = c7 * c2;
        let c11 = c9 * c2;
        ((std::f64::consts::PI * 0.25)
            + (0.99997726 * c - 0.33262347 * c3 + 0.19354346 * c5 - 0.11643287 * c7
                + 0.05265332 * c9
                - 0.0117212 * c11))
            .copysign(i) as f32
    }

    /// Close approximation of `atan2`, taking y and x in that unusual order.
    pub fn atan2(x_in: f32, y: f32) -> f32 {
        let mut x = x_in;
        let mut n = y / x;
        if n != n {
            n = if y == x { 1.0 } else { -1.0 };
        } else if n - n != n - n {
            x = 0.0;
        }

        if x > 0.0 {
            Mathf::atn(n as f64)
        } else if x < 0.0 {
            if y >= 0.0 {
                Mathf::atn(n as f64) + Mathf::PI
            } else {
                Mathf::atn(n as f64) - Mathf::PI
            }
        } else if y > 0.0 {
            x + Mathf::HALF_PI
        } else if y < 0.0 {
            x - Mathf::HALF_PI
        } else {
            x + y
        }
    }

    pub fn digits(n: i32) -> i32 {
        if n < 100000 {
            if n < 100 {
                if n < 10 {
                    1
                } else {
                    2
                }
            } else if n < 1000 {
                3
            } else if n < 10000 {
                4
            } else {
                5
            }
        } else if n < 10000000 {
            if n < 1000000 {
                6
            } else {
                7
            }
        } else if n < 100000000 {
            8
        } else if n < 1000000000 {
            9
        } else {
            10
        }
    }

    pub fn digits_long(n: i64) -> i32 {
        if n == 0 {
            1
        } else {
            ((n as f64).log10() + 1.0) as i32
        }
    }

    pub fn sqrt(x: f32) -> f32 {
        (x as f64).sqrt() as f32
    }

    pub fn sqr(x: f32) -> f32 {
        x * x
    }

    pub fn map(value: f32, froma: f32, toa: f32, fromb: f32, tob: f32) -> f32 {
        fromb + (value - froma) * (tob - fromb) / (toa - froma)
    }

    /// Map value from `[0, 1]`.
    pub fn map01(value: f32, from: f32, to: f32) -> f32 {
        Mathf::map(value, 0.0, 1.0, from, to)
    }

    /// Returns -1 if f<0, 1 otherwise.
    pub fn sign(f: f32) -> i32 {
        if f < 0.0 {
            -1
        } else {
            1
        }
    }

    /// Returns 1 if true, -1 if false.
    pub fn sign_bool(b: bool) -> i32 {
        if b {
            1
        } else {
            -1
        }
    }

    /// Converts a boolean to an integer: 1 if true, 0 if false.
    pub fn num(b: bool) -> i32 {
        if b {
            1
        } else {
            0
        }
    }

    pub fn pow(a: f32, b: f32) -> f32 {
        (a as f64).powf(b as f64) as f32
    }

    pub fn pow_i(a: i32, b: i32) -> i32 {
        (a as f64).powf(b as f64).ceil() as i32
    }

    pub fn range_f(range: f32) -> f32 {
        Mathf::random_range(-range, range)
    }

    pub fn range_i(range: i32) -> i32 {
        Mathf::random_i_range(-range, range)
    }

    pub fn range_sym(min: f32, max: f32) -> f32 {
        if Mathf::chance(0.5) {
            Mathf::random_range(min, max)
        } else {
            -Mathf::random_range(min, max)
        }
    }

    pub fn chance_delta(d: f64) -> bool {
        Mathf::rand_do(|r| r.next_float() as f64) < d * Time::delta() as f64
    }

    pub fn chance(d: f64) -> bool {
        d >= 1.0 || Mathf::rand_do(|r| r.next_float() as f64) < d
    }

    /// Returns a random number between 0 (inclusive) and the specified value (inclusive).
    pub fn random_i(range: i32) -> i32 {
        Mathf::rand_do(|r| r.next_int_bound(range + 1))
    }

    /// Returns a random number between start (inclusive) and end (inclusive).
    pub fn random_i_range(start: i32, end: i32) -> i32 {
        start + Mathf::rand_do(|r| r.next_int_bound(end - start + 1))
    }

    pub fn random_l(range: i64) -> i64 {
        (Mathf::rand_do(|r| r.next_double()) * range as f64) as i64
    }

    pub fn random_l_range(start: i64, end: i64) -> i64 {
        start + (Mathf::rand_do(|r| r.next_double()) * (end - start) as f64) as i64
    }

    pub fn random_boolean() -> bool {
        Mathf::rand_do(|r| r.next_bool())
    }

    pub fn random_boolean_chance(chance: f32) -> bool {
        Mathf::random() < chance
    }

    /// Returns random number between 0.0 (inclusive) and 1.0 (exclusive).
    pub fn random() -> f32 {
        Mathf::rand_do(|r| r.next_float())
    }

    /// Returns a random number between 0 (inclusive) and the specified value (exclusive).
    pub fn random_f(range: f32) -> f32 {
        Mathf::rand_do(|r| r.next_float()) * range
    }

    /// Returns a random number between start (inclusive) and end (exclusive).
    pub fn random_range(start: f32, end: f32) -> f32 {
        start + Mathf::rand_do(|r| r.next_float()) * (end - start)
    }

    /// Returns -1 or 1, randomly.
    pub fn random_sign() -> i32 {
        1 | (Mathf::rand_do(|r| r.next_int()) >> 31)
    }

    /// Inclusive.
    pub fn random_seed_i(seed: i64, min: i32, max: i32) -> i32 {
        SEEDR.with(|s| {
            let mut s = s.borrow_mut();
            s.set_seed(seed);
            if Mathf::is_power_of_two(max) {
                s.next_int();
            }
            s.next_int_bound(max - min + 1) + min
        })
    }

    /// Inclusive.
    pub fn random_seed_f(seed: i64, min: f32, max: f32) -> f32 {
        SEEDR.with(|s| {
            let mut s = s.borrow_mut();
            s.set_seed(seed);
            min + s.next_float() * (max - min)
        })
    }

    pub fn random_seed(seed: i64) -> f32 {
        SEEDR.with(|s| {
            let mut s = s.borrow_mut();
            s.set_seed(seed * 99999);
            s.next_float()
        })
    }

    pub fn random_seed_max(seed: i64, max: f32) -> f32 {
        SEEDR.with(|s| {
            let mut s = s.borrow_mut();
            s.set_seed(seed * 99999);
            s.next_float() * max
        })
    }

    pub fn random_seed_range(seed: i64, range: f32) -> f32 {
        SEEDR.with(|s| {
            let mut s = s.borrow_mut();
            s.set_seed(seed * 99999);
            range * (s.next_float() - 0.5) * 2.0
        })
    }

    pub fn random_triangular() -> f32 {
        Mathf::rand_do(|r| r.next_float()) - Mathf::rand_do(|r| r.next_float())
    }

    pub fn random_triangular_max(max: f32) -> f32 {
        (Mathf::rand_do(|r| r.next_float()) - Mathf::rand_do(|r| r.next_float())) * max
    }

    pub fn random_triangular_min_max(min: f32, max: f32) -> f32 {
        Mathf::random_triangular3(min, max, (min + max) * 0.5)
    }

    pub fn random_triangular3(min: f32, max: f32, mode: f32) -> f32 {
        let u = Mathf::rand_do(|r| r.next_float());
        let d = max - min;
        if u <= (mode - min) / d {
            min + (u * d * (mode - min)).sqrt()
        } else {
            max - ((1.0 - u) * d * (max - mode)).sqrt()
        }
    }

    /// Returns the next power of two (or the value itself if already a power of two).
    pub fn next_power_of_two(value: i32) -> i32 {
        if value == 0 {
            return 1;
        }
        let mut value = value - 1;
        value |= value >> 1;
        value |= value >> 2;
        value |= value >> 4;
        value |= value >> 8;
        value |= value >> 16;
        value + 1
    }

    pub fn is_power_of_two(value: i32) -> bool {
        value != 0 && (value & (value - 1)) == 0
    }

    pub fn clamp(value: i32, min: i32, max: i32) -> i32 {
        value.min(max).max(min)
    }

    pub fn clamp_l(value: i64, min: i64, max: i64) -> i64 {
        value.min(max).max(min)
    }

    pub fn clamp_f(value: f32, min: f32, max: f32) -> f32 {
        value.min(max).max(min)
    }

    /// Clamps to `[0, 1]`.
    pub fn clamp01(value: f32) -> f32 {
        value.min(1.0).max(0.0)
    }

    pub fn clamp_d(value: f64, min: f64, max: f64) -> f64 {
        value.min(max).max(min)
    }

    pub fn max_zero(val: f32) -> f32 {
        val.max(0.0)
    }

    /// Approaches a value at linear speed.
    pub fn approach(from: f32, to: f32, speed: f32) -> f32 {
        from + Mathf::clamp_f(to - from, -speed, speed)
    }

    /// Approaches a value at linear speed, multiplied by the delta.
    pub fn approach_delta(from: f32, to: f32, speed: f32) -> f32 {
        Mathf::approach(from, to, Time::delta() * speed)
    }

    /// Linearly interpolates between fromValue to toValue on progress position.
    pub fn lerp(from_value: f32, to_value: f32, progress: f32) -> f32 {
        from_value + (to_value - from_value) * progress
    }

    /// Linearly interpolates, multiplied by `Time.delta`.
    pub fn lerp_delta(from_value: f32, to_value: f32, progress: f32) -> f32 {
        Mathf::lerp(from_value, to_value, Mathf::clamp01(progress * Time::delta()))
    }

    /// Slerp between two angles in radians.
    pub fn slerp_rad(from_radians: f32, to_radians: f32, progress: f32) -> f32 {
        let delta = ((to_radians - from_radians + Mathf::PI2 + Mathf::PI) % Mathf::PI2) - Mathf::PI;
        (from_radians + delta * progress + Mathf::PI2) % Mathf::PI2
    }

    /// Slerp between two angles in degrees.
    pub fn slerp(from_degrees: f32, to_degrees: f32, progress: f32) -> f32 {
        let delta = ((to_degrees - from_degrees + 360.0 + 180.0) % 360.0) - 180.0;
        (from_degrees + delta * progress + 360.0) % 360.0
    }

    pub fn slerp_delta(from_degrees: f32, to_degrees: f32, progress: f32) -> f32 {
        Mathf::slerp(from_degrees, to_degrees, Mathf::clamp01(progress * Time::delta()))
    }

    pub fn floor(value: f32) -> i32 {
        (value as f64 + BIG_ENOUGH_FLOOR) as i32 - BIG_ENOUGH_INT
    }

    pub fn floor_positive(value: f32) -> i32 {
        value as i32
    }

    pub fn ceil(value: f32) -> i32 {
        BIG_ENOUGH_INT - (BIG_ENOUGH_FLOOR - value as f64) as i32
    }

    pub fn ceil_positive(value: f32) -> i32 {
        (value as f64 + CEIL) as i32
    }

    pub fn round(value: f32) -> i32 {
        (value as f64 + BIG_ENOUGH_ROUND) as i32 - BIG_ENOUGH_INT
    }

    pub fn round_step(value: i32, step: i32) -> i32 {
        (value / step) * step
    }

    pub fn round_fstep(value: f32, step: f32) -> f32 {
        ((value / step) as i32 * step as i32) as f32
    }

    pub fn round_fistep(value: f32, step: i32) -> i32 {
        (value / step as f32) as i32 * step
    }

    pub fn round_positive(value: f32) -> i32 {
        (value + 0.5) as i32
    }

    pub fn zero(value: f32) -> bool {
        value.abs() <= Mathf::FLOAT_ROUNDING_ERROR
    }

    pub fn zero_d(value: f64) -> bool {
        value.abs() <= Mathf::FLOAT_ROUNDING_ERROR as f64
    }

    pub fn zero_tol(value: f32, tolerance: f32) -> bool {
        value.abs() <= tolerance
    }

    pub fn equal(a: f32, b: f32) -> bool {
        (a - b).abs() <= Mathf::FLOAT_ROUNDING_ERROR
    }

    pub fn equal_tol(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    pub fn log(a: f32, value: f32) -> f32 {
        ((value as f64).ln() / (a as f64).ln()) as f32
    }

    pub fn log_f(value: f32) -> f32 {
        Mathf::log(2.0, value)
    }

    pub fn log2_i(value: i32) -> i32 {
        if value == 0 {
            0
        } else {
            31 - value.leading_zeros() as i32
        }
    }

    /// Mod function that works properly for negative numbers.
    pub fn mod_f(f: f32, n: f32) -> f32 {
        ((f % n) + n) % n
    }

    /// Mod function that works properly for negative numbers.
    pub fn mod_i(x: i32, n: i32) -> i32 {
        ((x % n) + n) % n
    }

    /// Returns a sampled value based on position in an array of float values.
    pub fn sample(values: &[f32], time: f32) -> f32 {
        let time = Mathf::clamp01(time);
        let len = values.len();
        let pos = time * (len - 1) as f32;
        let cur = ((time * (len - 1) as f32) as i32).min(len as i32 - 1) as usize;
        let next = ((cur + 1).min(len - 1)) as usize;
        let m = pos - cur as f32;
        Mathf::lerp(values[cur], values[next], m)
    }

    /// Returns the input 0-1 value scaled to 0-1-0.
    pub fn slope(fin: f32) -> f32 {
        1.0 - (fin - 0.5).abs() * 2.0
    }

    pub fn curve(f: f32, offset: f32) -> f32 {
        if f < offset {
            0.0
        } else {
            (f - offset) / (1.0 - offset)
        }
    }

    pub fn curve_range(f: f32, from: f32, to: f32) -> f32 {
        if f < from {
            0.0
        } else if f > to {
            1.0
        } else {
            (f - from) / (to - from)
        }
    }

    pub fn curve_margin(f: f32, margin: f32) -> f32 {
        Mathf::curve_margin2(f, margin, margin)
    }

    pub fn curve_margin2(f: f32, margin_left: f32, margin_right: f32) -> f32 {
        if f < margin_left {
            f / margin_left * 0.5
        } else if f > 1.0 - margin_right {
            (f - 1.0 + margin_right) / margin_right * 0.5 + 0.5
        } else {
            0.5
        }
    }

    pub fn len(x: f32, y: f32) -> f32 {
        ((x as f64 * x as f64 + y as f64 * y as f64).sqrt()) as f32
    }

    pub fn len2(x: f32, y: f32) -> f32 {
        x * x + y * y
    }

    pub fn dot(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        x1 * x2 + y1 * y2
    }

    pub fn dst(x1: f32, y1: f32) -> f32 {
        ((x1 as f64 * x1 as f64 + y1 as f64 * y1 as f64).sqrt()) as f32
    }

    pub fn dst2(x1: f32, y1: f32) -> f32 {
        x1 * x1 + y1 * y1
    }

    pub fn dst_xy(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let xd = x2 - x1;
        let yd = y2 - y1;
        ((xd as f64 * xd as f64 + yd as f64 * yd as f64).sqrt()) as f32
    }

    pub fn dst2_xy(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let xd = x2 - x1;
        let yd = y2 - y1;
        xd * xd + yd * yd
    }

    /// Manhattan distance.
    pub fn dstm(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        (x1 - x2).abs() + (y1 - y2).abs()
    }

    pub fn arrive(
        x: f32,
        y: f32,
        dest_x: f32,
        dest_y: f32,
        cur_vel: Vec2,
        radius: f32,
        tolerance: f32,
        speed: f32,
        accel: f32,
    ) -> Vec2 {
        let mut to_target = Vec2::new(dest_x, dest_y);
        to_target.sub_xy(x, y);
        let distance = to_target.len();

        if distance <= tolerance {
            return Vec2::new(0.0, 0.0);
        }
        let mut target_speed = speed;
        if distance <= radius {
            target_speed *= distance / radius;
        }

        to_target.sub_xy(cur_vel.x / accel, cur_vel.y / accel);
        to_target.limit(target_speed);
        to_target
    }

    /// Whether `dst(x1, y1, x2, y2) < dst`.
    pub fn within(x1: f32, y1: f32, x2: f32, y2: f32, dst: f32) -> bool {
        Mathf::dst2_xy(x1, y1, x2, y2) < dst * dst
    }

    /// Whether `dst(x, y, 0, 0) < dst`.
    pub fn within_origin(x: f32, y: f32, dst: f32) -> bool {
        (x * x + y * y) < dst * dst
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_cos_known_values() {
        assert!((Mathf::sin(0.0)).abs() < 1e-4);
        assert!((Mathf::sin(Mathf::HALF_PI) - 1.0).abs() < 1e-3);
        assert!((Mathf::cos(0.0) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn clamp_and_map() {
        assert_eq!(Mathf::clamp_f(5.0, 0.0, 3.0), 3.0);
        assert_eq!(Mathf::clamp01(-1.0), 0.0);
        assert_eq!(Mathf::map01(0.5, 0.0, 10.0), 5.0);
    }

    #[test]
    fn floor_ceil_round() {
        assert_eq!(Mathf::floor(2.9), 2);
        assert_eq!(Mathf::ceil(2.1), 3);
        assert_eq!(Mathf::round(2.5), 3);
        assert_eq!(Mathf::floor(-2.1), -3);
    }

    #[test]
    fn atan2_quadrants() {
        let a = Mathf::atan2(1.0, 1.0); // x=1,y=1
        assert!((a - 0.7853982).abs() < 1e-3);
    }

    #[test]
    fn mod_negative() {
        assert_eq!(Mathf::mod_i(-1, 5), 4);
        assert!((Mathf::mod_f(-1.0, 5.0) - 4.0).abs() < 1e-6);
    }
}
