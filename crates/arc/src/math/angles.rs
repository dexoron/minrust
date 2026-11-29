//! Mirrors `arc.math.Angles`.

use crate::math::geom::Vec2;
use crate::math::mathf::Mathf;
use crate::math::rand::Rand;

thread_local! {
    static RAND: std::cell::RefCell<Rand> = std::cell::RefCell::new(Rand::new());
    static RV: std::cell::RefCell<Vec2> = std::cell::RefCell::new(Vec2::new(0.0, 0.0));
}

/// Mirrors `arc.math.Angles`.
pub struct Angles;

impl Angles {
    pub fn forward_distance(angle1: f32, angle2: f32) -> f32 {
        (angle1 - angle2).abs()
    }

    pub fn backward_distance(angle1: f32, angle2: f32) -> f32 {
        360.0 - (angle1 - angle2).abs()
    }

    pub fn within(a: f32, b: f32, margin: f32) -> bool {
        Angles::angle_dist(a, b) <= margin
    }

    pub fn angle_dist(a: f32, b: f32) -> f32 {
        let a = Mathf::mod_f(a, 360.0);
        let b = Mathf::mod_f(b, 360.0);
        let ab = if (a - b) < 0.0 { a - b + 360.0 } else { a - b };
        let ba = if (b - a) < 0.0 { b - a + 360.0 } else { b - a };
        ab.min(ba)
    }

    pub fn near(a: f32, b: f32, range: f32) -> bool {
        Angles::angle_dist(a, b) < range
    }

    pub fn clamp_range(angle: f32, dest: f32, range: f32) -> f32 {
        let dst = Angles::angle_dist(angle, dest);
        if dst <= range {
            angle
        } else {
            Angles::move_toward(angle, dest, dst - range)
        }
    }

    pub fn move_toward(angle: f32, to: f32, speed: f32) -> f32 {
        if Angles::angle_dist(angle, to).abs() < speed {
            return to;
        }
        let angle = Mathf::mod_f(angle, 360.0);
        let to = Mathf::mod_f(to, 360.0);

        if (angle > to) == (Angles::backward_distance(angle, to) > Angles::forward_distance(angle, to)) {
            angle - speed
        } else {
            angle + speed
        }
    }

    pub fn angle(x: f32, y: f32) -> f32 {
        Angles::angle_xy(x, y, 0.0, 0.0)
    }

    pub fn angle_xy(x: f32, y: f32, x2: f32, y2: f32) -> f32 {
        let mut ang = Mathf::atan2(x2 - x, y2 - y) * Mathf::RAD_DEG;
        if ang < 0.0 {
            ang += 360.0;
        }
        ang
    }

    pub fn angle_rad(x: f32, y: f32, x2: f32, y2: f32) -> f32 {
        Mathf::atan2(x2 - x, y2 - y)
    }

    pub fn trnsx(angle: f32, len: f32) -> f32 {
        len * Mathf::cos_deg(angle)
    }

    pub fn trnsy(angle: f32, len: f32) -> f32 {
        len * Mathf::sin_deg(angle)
    }

    pub fn trnsx_xy(angle: f32, x: f32, y: f32) -> f32 {
        RV.with(|rv| {
            let mut v = rv.borrow_mut();
            v.set_xy(x, y).rotate(angle);
            v.x
        })
    }

    pub fn trnsy_xy(angle: f32, x: f32, y: f32) -> f32 {
        RV.with(|rv| {
            let mut v = rv.borrow_mut();
            v.set_xy(x, y).rotate(angle);
            v.y
        })
    }

    pub fn circle_vectors(points: i32, length: f32, mut pos: impl FnMut(f32, f32)) {
        for i in 0..points {
            let f = i as f32 * 360.0 / points as f32;
            pos(Angles::trnsx(f, length), Angles::trnsy(f, length));
        }
    }

    pub fn circle_vectors_offset(points: i32, length: f32, offset: f32, mut pos: impl FnMut(f32, f32)) {
        for i in 0..points {
            let f = i as f32 * 360.0 / points as f32 + offset;
            pos(Angles::trnsx(f, length), Angles::trnsy(f, length));
        }
    }

    pub fn rand_vectors(seed: i64, amount: i32, length: f32, mut cons: impl FnMut(f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(rand.random(360.0), length);
                    cons(v.x, v.y);
                });
            }
        });
    }

    pub fn rand_len_vectors(seed: i64, amount: i32, length: f32, mut cons: impl FnMut(f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(rand.random(360.0), rand.random(length));
                    cons(v.x, v.y);
                });
            }
        });
    }

    pub fn rand_len_vectors_min(seed: i64, amount: i32, min_length: f32, length: f32, mut cons: impl FnMut(f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(rand.random(360.0), min_length + rand.random(length));
                    cons(v.x, v.y);
                });
            }
        });
    }

    pub fn rand_len_vectors_angle(seed: i64, amount: i32, length: f32, angle: f32, range: f32, mut cons: impl FnMut(f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(angle + rand.range_float(range), rand.random(length));
                    cons(v.x, v.y);
                });
            }
        });
    }

    pub fn rand_len_vectors_spread(seed: i64, amount: i32, length: f32, angle: f32, range: f32, spread: f32, mut cons: impl FnMut(f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(angle + rand.range_float(range), rand.random(length));
                    cons(v.x + rand.range_float(spread), v.y + rand.range_float(spread));
                });
            }
        });
    }

    pub fn rand_len_vectors_particles(seed: i64, fin: f32, amount: i32, length: f32, mut cons: impl FnMut(f32, f32, f32, f32)) {
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed(seed);
            for _ in 0..amount {
                let l = rand.next_float();
                RV.with(|rv| {
                    let mut v = rv.borrow_mut();
                    v.trns(rand.random(360.0), length * l * fin);
                    cons(v.x, v.y, fin * l, (1.0 - fin) * l);
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_dist_wraps() {
        assert!((Angles::angle_dist(350.0, 10.0) - 20.0).abs() < 1e-3);
    }

    #[test]
    fn move_toward_reaches() {
        assert_eq!(Angles::move_toward(0.0, 10.0, 100.0), 10.0);
    }
}
