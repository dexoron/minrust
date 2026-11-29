//! Mirrors `arc.math.Interp`.
//!
//! In Java `Interp` is a functional interface with a set of predefined
//! instances and nested classes. Here an `Interp` wraps a boxed closure, and
//! the predefined instances/constructors live as associated functions.

use std::sync::Arc;

use crate::math::mathf::Mathf;

/// Takes a linear value in the range 0-1 and outputs a (usually) non-linear value.
#[derive(Clone)]
pub struct Interp(Arc<dyn Fn(f32) -> f32 + Send + Sync>);

impl Interp {
    pub fn new<F: Fn(f32) -> f32 + Send + Sync + 'static>(f: F) -> Self {
        Interp(Arc::new(f))
    }

    /// @param a Alpha value between 0 and 1.
    pub fn apply(&self, a: f32) -> f32 {
        (self.0)(a)
    }

    /// @param a Alpha value between 0 and 1.
    pub fn apply_range(&self, start: f32, end: f32, a: f32) -> f32 {
        start + (end - start) * self.apply(a)
    }

    pub fn linear() -> Interp {
        Interp::new(|a| a)
    }
    pub fn reverse() -> Interp {
        Interp::new(|a| 1.0 - a)
    }
    /// Aka "smoothstep".
    pub fn smooth() -> Interp {
        Interp::new(|a| a * a * (3.0 - 2.0 * a))
    }
    pub fn smooth2() -> Interp {
        Interp::new(|a| {
            let a = a * a * (3.0 - 2.0 * a);
            a * a * (3.0 - 2.0 * a)
        })
    }
    pub fn one() -> Interp {
        Interp::new(|_| 1.0)
    }
    pub fn zero() -> Interp {
        Interp::new(|_| 0.0)
    }
    pub fn slope() -> Interp {
        Interp::new(Mathf::slope)
    }
    /// By Ken Perlin.
    pub fn smoother() -> Interp {
        Interp::new(|a| a * a * a * (a * (a * 6.0 - 15.0) + 10.0))
    }
    pub fn fade() -> Interp {
        Interp::smoother()
    }
    pub fn pow(power: f32) -> Interp {
        Interp::new(move |a| {
            if a <= 0.5 {
                Mathf::pow(a * 2.0, power) / 2.0
            } else {
                Mathf::pow((a - 1.0) * 2.0, power) / (if power % 2.0 == 0.0 { -2.0 } else { 2.0 }) + 1.0
            }
        })
    }
    pub fn pow2() -> Interp {
        Interp::pow(2.0)
    }
    pub fn pow2_in() -> Interp {
        Interp::new(|a| Mathf::pow(a, 2.0))
    }
    pub fn slow_fast() -> Interp {
        Interp::pow2_in()
    }
    pub fn pow2_out() -> Interp {
        Interp::new(|a| Mathf::pow(a - 1.0, 2.0) * -1.0 + 1.0)
    }
    pub fn fast_slow() -> Interp {
        Interp::pow2_out()
    }
    pub fn pow2_in_inverse() -> Interp {
        Interp::new(|a| Mathf::sqrt(a))
    }
    pub fn pow2_out_inverse() -> Interp {
        Interp::new(|a| 1.0 - Mathf::sqrt(-(a - 1.0)))
    }
    pub fn pow3() -> Interp {
        Interp::pow(3.0)
    }
    pub fn pow3_in() -> Interp {
        Interp::new(|a| Mathf::pow(a, 3.0))
    }
    pub fn pow3_out() -> Interp {
        Interp::new(|a| Mathf::pow(a - 1.0, 3.0) + 1.0)
    }
    pub fn pow3_in_inverse() -> Interp {
        Interp::new(|a| (a as f64).cbrt() as f32)
    }
    pub fn pow3_out_inverse() -> Interp {
        Interp::new(|a| 1.0 - (-(a - 1.0) as f64).cbrt() as f32)
    }
    pub fn pow4() -> Interp {
        Interp::pow(4.0)
    }
    pub fn pow4_in() -> Interp {
        Interp::new(|a| Mathf::pow(a, 4.0))
    }
    pub fn pow4_out() -> Interp {
        Interp::new(|a| Mathf::pow(a - 1.0, 4.0) * -1.0 + 1.0)
    }
    pub fn pow5() -> Interp {
        Interp::pow(5.0)
    }
    pub fn pow5_in() -> Interp {
        Interp::new(|a| Mathf::pow(a, 5.0))
    }
    pub fn pow5_out() -> Interp {
        Interp::new(|a| Mathf::pow(a - 1.0, 5.0) + 1.0)
    }
    pub fn pow10_in() -> Interp {
        Interp::new(|a| Mathf::pow(a, 10.0))
    }
    pub fn pow10_out() -> Interp {
        Interp::new(|a| Mathf::pow(a - 1.0, 10.0) * -1.0 + 1.0)
    }
    pub fn sine() -> Interp {
        Interp::new(|a| (1.0 - Mathf::cos(a * Mathf::PI)) / 2.0)
    }
    pub fn sine_in() -> Interp {
        Interp::new(|a| 1.0 - Mathf::cos(a * Mathf::PI / 2.0))
    }
    pub fn sine_out() -> Interp {
        Interp::new(|a| Mathf::sin(a * Mathf::PI / 2.0))
    }

    fn exp(value: f32, power: f32) -> (f32, f32) {
        let min = Mathf::pow(value, -power);
        (min, 1.0 / (1.0 - min))
    }

    pub fn exp_interp(value: f32, power: f32) -> Interp {
        Interp::new(move |a| {
            let (min, scale) = Interp::exp(value, power);
            if a <= 0.5 {
                (Mathf::pow(value, power * (a * 2.0 - 1.0)) - min) * scale / 2.0
            } else {
                (2.0 - (Mathf::pow(value, -power * (a * 2.0 - 1.0)) - min) * scale) / 2.0
            }
        })
    }
    pub fn exp_in(value: f32, power: f32) -> Interp {
        Interp::new(move |a| {
            let (min, scale) = Interp::exp(value, power);
            (Mathf::pow(value, power * (a - 1.0)) - min) * scale
        })
    }
    pub fn exp_out(value: f32, power: f32) -> Interp {
        Interp::new(move |a| {
            let (min, scale) = Interp::exp(value, power);
            1.0 - (Mathf::pow(value, -power * a) - min) * scale
        })
    }
    pub fn exp10() -> Interp {
        Interp::exp_interp(2.0, 10.0)
    }
    pub fn exp10_in() -> Interp {
        Interp::exp_in(2.0, 10.0)
    }
    pub fn exp10_out() -> Interp {
        Interp::exp_out(2.0, 10.0)
    }
    pub fn exp5() -> Interp {
        Interp::exp_interp(2.0, 5.0)
    }
    pub fn exp5_in() -> Interp {
        Interp::exp_in(2.0, 5.0)
    }
    pub fn exp5_out() -> Interp {
        Interp::exp_out(2.0, 5.0)
    }

    pub fn circle() -> Interp {
        Interp::new(|a| {
            if a <= 0.5 {
                let a = a * 2.0;
                (1.0 - (1.0 - a * a).max(0.0).sqrt()) / 2.0
            } else {
                let a = a - 1.0;
                let a = a * 2.0;
                ((1.0 - a * a).max(0.0).sqrt() + 1.0) / 2.0
            }
        })
    }
    pub fn circle_in() -> Interp {
        Interp::new(|a| 1.0 - (1.0 - a * a).max(0.0).sqrt())
    }
    pub fn circle_out() -> Interp {
        Interp::new(|a| {
            let a = a - 1.0;
            (1.0 - a * a).max(0.0).sqrt()
        })
    }

    fn elastic_bounces(bounces: i32) -> f32 {
        bounces as f32 * Mathf::PI * if bounces % 2 == 0 { 1.0 } else { -1.0 }
    }

    pub fn elastic(value: f32, power: f32, bounces: i32, scale: f32) -> Interp {
        let bounces = Interp::elastic_bounces(bounces);
        Interp::new(move |a| {
            if a <= 0.5 {
                let a = a * 2.0;
                Mathf::pow(value, power * (a - 1.0)) * Mathf::sin(a * bounces) * scale / 2.0
            } else {
                let a = 1.0 - a;
                let a = a * 2.0;
                1.0 - Mathf::pow(value, power * (a - 1.0)) * Mathf::sin(a * bounces) * scale / 2.0
            }
        })
    }
    pub fn elastic_in(value: f32, power: f32, bounces: i32, scale: f32) -> Interp {
        let bounces = Interp::elastic_bounces(bounces);
        Interp::new(move |a| {
            if a >= 0.99 {
                return 1.0;
            }
            Mathf::pow(value, power * (a - 1.0)) * Mathf::sin(a * bounces) * scale
        })
    }
    pub fn elastic_out(value: f32, power: f32, bounces: i32, scale: f32) -> Interp {
        let bounces = Interp::elastic_bounces(bounces);
        Interp::new(move |a| {
            if a == 0.0 {
                return 0.0;
            }
            let a = 1.0 - a;
            1.0 - (Mathf::pow(value, power * (a - 1.0)) * Mathf::sin(a * bounces) * scale)
        })
    }
    pub fn elastic_default() -> Interp {
        Interp::elastic(2.0, 10.0, 7, 1.0)
    }
    pub fn elastic_in_default() -> Interp {
        Interp::elastic_in(2.0, 10.0, 6, 1.0)
    }
    pub fn elastic_out_default() -> Interp {
        Interp::elastic_out(2.0, 10.0, 7, 1.0)
    }

    pub fn swing_default() -> Interp {
        Interp::swing(1.5)
    }
    pub fn swing_in_default() -> Interp {
        Interp::swing_in(2.0)
    }
    pub fn swing_out_default() -> Interp {
        Interp::swing_out(2.0)
    }

    pub fn bounce_default() -> Interp {
        Interp::bounce_n(4)
    }
    pub fn bounce_in_default() -> Interp {
        Interp::bounce_in_n(4)
    }
    pub fn bounce_out_default() -> Interp {
        Interp::bounce_out_n(4)
    }

    fn bounce_tables(bounces: i32) -> (Vec<f32>, Vec<f32>) {
        assert!((2..=5).contains(&bounces), "bounces cannot be < 2 or > 5: {bounces}");
        let n = bounces as usize;
        let mut widths = vec![0f32; n];
        let mut heights = vec![0f32; n];
        heights[0] = 1.0;
        match bounces {
            2 => {
                widths[0] = 0.6;
                widths[1] = 0.4;
                heights[1] = 0.33;
            }
            3 => {
                widths[0] = 0.4;
                widths[1] = 0.4;
                widths[2] = 0.2;
                heights[1] = 0.33;
                heights[2] = 0.1;
            }
            4 => {
                widths[0] = 0.34;
                widths[1] = 0.34;
                widths[2] = 0.2;
                widths[3] = 0.15;
                heights[1] = 0.26;
                heights[2] = 0.11;
                heights[3] = 0.03;
            }
            5 => {
                widths[0] = 0.3;
                widths[1] = 0.3;
                widths[2] = 0.2;
                widths[3] = 0.1;
                widths[4] = 0.1;
                heights[1] = 0.45;
                heights[2] = 0.3;
                heights[3] = 0.15;
                heights[4] = 0.06;
            }
            _ => unreachable!(),
        }
        widths[0] *= 2.0;
        (widths, heights)
    }

    fn bounce_out_apply(widths: &[f32], heights: &[f32], a_in: f32) -> f32 {
        let mut a = a_in;
        if a == 1.0 {
            return 1.0;
        }
        a += widths[0] / 2.0;
        let mut width = 0.0;
        let mut height = 0.0;
        let n = widths.len();
        for i in 0..n {
            width = widths[i];
            if a <= width {
                height = heights[i];
                break;
            }
            a -= width;
        }
        a /= width;
        let z = 4.0 / width * height * a;
        1.0 - (z - z * a) * width
    }

    pub fn bounce(widths: Vec<f32>, heights: Vec<f32>) -> Interp {
        assert_eq!(widths.len(), heights.len(), "Must be the same number of widths and heights.");
        Interp::new(move |a| {
            let out = |a: f32| {
                let test = a + widths[0] / 2.0;
                if test < widths[0] {
                    test / (widths[0] / 2.0) - 1.0
                } else {
                    Interp::bounce_out_apply(&widths, &heights, a)
                }
            };
            if a <= 0.5 {
                (1.0 - out(1.0 - a * 2.0)) / 2.0
            } else {
                out(a * 2.0 - 1.0) / 2.0 + 0.5
            }
        })
    }

    pub fn bounce_n(bounces: i32) -> Interp {
        let (widths, heights) = Interp::bounce_tables(bounces);
        Interp::bounce(widths, heights)
    }

    pub fn bounce_out(widths: Vec<f32>, heights: Vec<f32>) -> Interp {
        assert_eq!(widths.len(), heights.len(), "Must be the same number of widths and heights.");
        Interp::new(move |a| Interp::bounce_out_apply(&widths, &heights, a))
    }

    pub fn bounce_out_n(bounces: i32) -> Interp {
        let (widths, heights) = Interp::bounce_tables(bounces);
        Interp::bounce_out(widths, heights)
    }

    pub fn bounce_in_n(bounces: i32) -> Interp {
        let (widths, heights) = Interp::bounce_tables(bounces);
        Interp::new(move |a| 1.0 - Interp::bounce_out_apply(&widths, &heights, 1.0 - a))
    }

    pub fn swing(scale: f32) -> Interp {
        let scale = scale * 2.0;
        Interp::new(move |a| {
            if a <= 0.5 {
                let a = a * 2.0;
                a * a * ((scale + 1.0) * a - scale) / 2.0
            } else {
                let a = a - 1.0;
                let a = a * 2.0;
                a * a * ((scale + 1.0) * a + scale) / 2.0 + 1.0
            }
        })
    }
    pub fn swing_out(scale: f32) -> Interp {
        Interp::new(move |a| {
            let a = a - 1.0;
            a * a * ((scale + 1.0) * a + scale) + 1.0
        })
    }
    pub fn swing_in(scale: f32) -> Interp {
        Interp::new(move |a| a * a * ((scale + 1.0) * a - scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints() {
        for it in [
            Interp::linear(),
            Interp::smooth(),
            Interp::pow2(),
            Interp::sine(),
            Interp::circle(),
            Interp::elastic_default(),
            Interp::bounce_default(),
            Interp::swing_default(),
        ] {
            assert!((it.apply(0.0)).abs() < 1e-3, "start");
            assert!((it.apply(1.0) - 1.0).abs() < 1e-3, "end");
        }
    }

    #[test]
    fn smooth_is_half_at_half() {
        assert!((Interp::smooth().apply(0.5) - 0.5).abs() < 1e-6);
    }
}
