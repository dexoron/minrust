//! Mirrors `arc.graphics.Color`.
//!
//! Java overloads that differ only by arity/type are renamed in Rust
//! (e.g. static `rgba8888(r,g,b,a)` -> [`Color::pack_rgba8888`], instance
//! `rgba8888()` -> [`Color::rgba8888`], the `rgba8888(int)` setter ->
//! [`Color::set_rgba8888`]).

use std::fmt;

use crate::math::mathf::Mathf;

const fn clamp01(v: f32) -> f32 {
    if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

/// A color, holding r, g, b and alpha as floats in `[0, 1]`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
    pub const LIGHT_GRAY: Color = Color::from_rgba8888(0xbfbfbfff);
    pub const GRAY: Color = Color::from_rgba8888(0x7f7f7fff);
    pub const DARK_GRAY: Color = Color::from_rgba8888(0x3f3f3fff);
    pub const BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
    pub const CLEAR: Color = Color::new(0.0, 0.0, 0.0, 0.0);

    pub const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
    pub const NAVY: Color = Color::new(0.0, 0.0, 0.5, 1.0);
    pub const ROYAL: Color = Color::from_rgba8888(0x4169e1ff);
    pub const SLATE: Color = Color::from_rgba8888(0x708090ff);
    pub const SKY: Color = Color::from_rgba8888(0x87ceebff);
    pub const CYAN: Color = Color::new(0.0, 1.0, 1.0, 1.0);
    pub const TEAL: Color = Color::new(0.0, 0.5, 0.5, 1.0);

    pub const GREEN: Color = Color::from_rgba8888(0x00ff00ff);
    pub const ACID: Color = Color::from_rgba8888(0x7fff00ff);
    pub const LIME: Color = Color::from_rgba8888(0x32cd32ff);
    pub const FOREST: Color = Color::from_rgba8888(0x228b22ff);
    pub const OLIVE: Color = Color::from_rgba8888(0x6b8e23ff);

    pub const YELLOW: Color = Color::from_rgba8888(0xffff00ff);
    pub const GOLD: Color = Color::from_rgba8888(0xffd700ff);
    pub const GOLDENROD: Color = Color::from_rgba8888(0xdaa520ff);
    pub const ORANGE: Color = Color::from_rgba8888(0xffa500ff);

    pub const BROWN: Color = Color::from_rgba8888(0x8b4513ff);
    pub const TAN: Color = Color::from_rgba8888(0xd2b48cff);
    pub const BRICK: Color = Color::from_rgba8888(0xb22222ff);

    pub const RED: Color = Color::from_rgba8888(0xff0000ff);
    pub const SCARLET: Color = Color::from_rgba8888(0xff341cff);
    pub const CRIMSON: Color = Color::from_rgba8888(0xdc143cff);
    pub const CORAL: Color = Color::from_rgba8888(0xff7f50ff);
    pub const SALMON: Color = Color::from_rgba8888(0xfa8072ff);
    pub const PINK: Color = Color::from_rgba8888(0xff69b4ff);
    pub const MAGENTA: Color = Color::new(1.0, 0.0, 1.0, 1.0);

    pub const PURPLE: Color = Color::from_rgba8888(0xa020f0ff);
    pub const VIOLET: Color = Color::from_rgba8888(0xee82eeff);
    pub const MAROON: Color = Color::from_rgba8888(0xb03060ff);

    /// Const constructor with clamping (mirrors `new Color(r,g,b,a)`).
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Color { r: clamp01(r), g: clamp01(g), b: clamp01(b), a: clamp01(a) }
    }

    /// Const constructor from an RGBA8888 integer.
    pub const fn from_rgba8888(value: u32) -> Self {
        Color {
            r: ((value & 0xff00_0000) >> 24) as f32 / 255.0,
            g: ((value & 0x00ff_0000) >> 16) as f32 / 255.0,
            b: ((value & 0x0000_ff00) >> 8) as f32 / 255.0,
            a: (value & 0x0000_00ff) as f32 / 255.0,
        }
    }

    pub fn from_ints(rgba8888: i32) -> Self {
        Color::from_rgba8888(rgba8888 as u32)
    }

    pub fn value_of(hex: &str) -> Self {
        Color::value_of_into(&mut Color::default(), hex)
    }

    /// Returns a new color from a hex string with the format RRGGBBAA.
    pub fn value_of_into(color: &mut Color, hex: &str) -> Color {
        let bytes = hex.as_bytes();
        let offset = if !bytes.is_empty() && bytes[0] == b'#' { 1 } else { 0 };
        let r = parse_hex(hex, offset, offset + 2);
        let g = parse_hex(hex, offset + 2, offset + 4);
        let b = parse_hex(hex, offset + 4, offset + 6);
        let a = if hex.len() - offset != 8 { 255 } else { parse_hex(hex, offset + 6, offset + 8) };
        color.set(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0);
        *color
    }

    /// Packs the color components into an ABGR int and converts it to a float.
    pub fn to_float_bits4(r: i32, g: i32, b: i32, a: i32) -> f32 {
        let color = (a << 24) | (b << 16) | (g << 8) | r;
        Color::int_to_float_color(color)
    }

    pub fn to_float_bits_f4(r: f32, g: f32, b: f32, a: f32) -> f32 {
        let color = ((255.0 * a) as i32) << 24
            | ((255.0 * b) as i32) << 16
            | ((255.0 * g) as i32) << 8
            | (255.0 * r) as i32;
        Color::int_to_float_color(color)
    }

    pub fn to_double_bits_f(r: f32, g: f32, b: f32, a: f32) -> f64 {
        f64::from_bits((Color::pack_rgba8888(r, g, b, a) as u32) as u64)
    }

    pub fn to_double_bits_i(r: i32, g: i32, b: i32, a: i32) -> f64 {
        Color::to_double_bits_f(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0)
    }

    pub fn from_double(&mut self, value: f64) -> &mut Self {
        self.set_rgba8888(value.to_bits() as i32)
    }

    pub fn pack_abgr(r: i32, g: i32, b: i32, a: i32) -> i32 {
        (a << 24) | (b << 16) | (g << 8) | r
    }

    pub fn alpha(alpha: f32) -> i32 {
        (alpha * 255.0) as i32
    }

    pub fn luminance_alpha(luminance: f32, alpha: f32) -> i32 {
        (((luminance * 255.0) as i32) << 8) | (alpha * 255.0) as i32
    }

    pub fn pack_rgb565(r: f32, g: f32, b: f32) -> i32 {
        ((r * 31.0) as i32) << 11 | ((g * 63.0) as i32) << 5 | (b * 31.0) as i32
    }

    pub fn pack_rgba4444(r: f32, g: f32, b: f32, a: f32) -> i32 {
        ((r * 15.0) as i32) << 12 | ((g * 15.0) as i32) << 8 | ((b * 15.0) as i32) << 4 | (a * 15.0) as i32
    }

    pub fn pack_rgb888(r: f32, g: f32, b: f32) -> i32 {
        ((r * 255.0) as i32) << 16 | ((g * 255.0) as i32) << 8 | (b * 255.0) as i32
    }

    pub fn pack_rgba8888(r: f32, g: f32, b: f32, a: f32) -> i32 {
        ((r * 255.0) as i32) << 24
            | ((g * 255.0) as i32) << 16
            | ((b * 255.0) as i32) << 8
            | (a * 255.0) as i32
    }

    pub fn pack_argb8888(a: f32, r: f32, g: f32, b: f32) -> i32 {
        ((a * 255.0) as i32) << 24
            | ((r * 255.0) as i32) << 16
            | ((g * 255.0) as i32) << 8
            | (b * 255.0) as i32
    }

    /// 4 0-255 RGBA components packed into an int.
    pub fn pack_rgba(r: i32, g: i32, b: i32, a: i32) -> i32 {
        (r << 24) | (g << 16) | (b << 8) | a
    }

    pub fn rgb565(&self) -> i32 {
        ((self.r * 31.0) as i32) << 11 | ((self.g * 63.0) as i32) << 5 | (self.b * 31.0) as i32
    }

    pub fn rgba4444(&self) -> i32 {
        ((self.r * 15.0) as i32) << 12
            | ((self.g * 15.0) as i32) << 8
            | ((self.b * 15.0) as i32) << 4
            | (self.a * 15.0) as i32
    }

    pub fn rgb888(&self) -> i32 {
        ((self.r * 255.0) as i32) << 16 | ((self.g * 255.0) as i32) << 8 | (self.b * 255.0) as i32
    }

    pub fn rgba8888(&self) -> i32 {
        ((self.r * 255.0) as i32) << 24
            | ((self.g * 255.0) as i32) << 16
            | ((self.b * 255.0) as i32) << 8
            | (self.a * 255.0) as i32
    }

    pub fn argb8888(&self) -> i32 {
        ((self.a * 255.0) as i32) << 24
            | ((self.r * 255.0) as i32) << 16
            | ((self.g * 255.0) as i32) << 8
            | (self.b * 255.0) as i32
    }

    pub fn set_rgb565(&mut self, value: i32) -> &mut Self {
        let value = value as u32;
        self.r = ((value & 0x0000_F800) >> 11) as f32 / 31.0;
        self.g = ((value & 0x0000_07E0) >> 5) as f32 / 63.0;
        self.b = (value & 0x0000_001F) as f32 / 31.0;
        self
    }

    pub fn set_rgba4444(&mut self, value: i32) -> &mut Self {
        let value = value as u32;
        self.r = ((value & 0x0000_f000) >> 12) as f32 / 15.0;
        self.g = ((value & 0x0000_0f00) >> 8) as f32 / 15.0;
        self.b = ((value & 0x0000_00f0) >> 4) as f32 / 15.0;
        self.a = (value & 0x0000_000f) as f32 / 15.0;
        self
    }

    pub fn set_rgb888(&mut self, value: i32) -> &mut Self {
        let value = value as u32;
        self.r = ((value & 0x00ff_0000) >> 16) as f32 / 255.0;
        self.g = ((value & 0x0000_ff00) >> 8) as f32 / 255.0;
        self.b = (value & 0x0000_00ff) as f32 / 255.0;
        self
    }

    pub fn set_rgba8888(&mut self, value: i32) -> &mut Self {
        let value = value as u32;
        self.r = ((value & 0xff00_0000) >> 24) as f32 / 255.0;
        self.g = ((value & 0x00ff_0000) >> 16) as f32 / 255.0;
        self.b = ((value & 0x0000_ff00) >> 8) as f32 / 255.0;
        self.a = (value & 0x0000_00ff) as f32 / 255.0;
        self
    }

    pub fn set_argb8888(&mut self, value: i32) -> &mut Self {
        let value = value as u32;
        self.a = ((value & 0xff00_0000) >> 24) as f32 / 255.0;
        self.r = ((value & 0x00ff_0000) >> 16) as f32 / 255.0;
        self.g = ((value & 0x0000_ff00) >> 8) as f32 / 255.0;
        self.b = (value & 0x0000_00ff) as f32 / 255.0;
        self
    }

    pub fn set_abgr8888(&mut self, value: f32) -> &mut Self {
        let c = Color::float_to_int_color(value) as u32;
        self.a = ((c & 0xff00_0000) >> 24) as f32 / 255.0;
        self.b = ((c & 0x00ff_0000) >> 16) as f32 / 255.0;
        self.g = ((c & 0x0000_ff00) >> 8) as f32 / 255.0;
        self.r = (c & 0x0000_00ff) as f32 / 255.0;
        self
    }

    pub fn grays(value: f32) -> Self {
        Color::new(value, value, value, 1.0)
    }

    /// Creates a color from 0-255 scaled RGB values.
    pub fn rgb(r: i32, g: i32, b: i32) -> Self {
        Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
    }

    pub fn float_to_int_color(value: f32) -> i32 {
        let mut int_bits = value.to_bits() as i32;
        int_bits |= (((int_bits as u32 >> 24) as f32 * (255.0 / 254.0)) as i32) << 24;
        int_bits
    }

    pub fn int_to_float_color(value: i32) -> f32 {
        f32::from_bits((value as u32) & 0xfeff_ffff)
    }

    pub fn rand(&mut self) -> &mut Self {
        self.set(Mathf::random(), Mathf::random(), Mathf::random(), 1.0)
    }

    pub fn rand_hue(&mut self) -> &mut Self {
        self.from_hsv(Mathf::random_f(360.0), 1.0, 1.0);
        self.a = 1.0;
        self
    }

    /// Returns the difference of all the HSV components combined.
    pub fn diff(&self, other: &Color) -> f32 {
        (self.hue() - other.hue()).abs() / 360.0
            + (self.value() - other.value()).abs()
            + (self.saturation() - other.saturation()).abs()
    }

    /// Shorthand for [`Color::rgba8888`].
    pub fn rgba(&self) -> i32 {
        self.rgba8888()
    }

    pub fn set_color(&mut self, color: &Color) -> &mut Self {
        self.r = color.r;
        self.g = color.g;
        self.b = color.b;
        self.a = color.a;
        self
    }

    pub fn mul_color(&mut self, color: &Color) -> &mut Self {
        self.r *= color.r;
        self.g *= color.g;
        self.b *= color.b;
        self.a *= color.a;
        self.clamp()
    }

    pub fn mul_f(&mut self, value: f32) -> &mut Self {
        self.r *= value;
        self.g *= value;
        self.b *= value;
        self.clamp()
    }

    pub fn mula(&mut self, value: f32) -> &mut Self {
        self.r *= value;
        self.g *= value;
        self.b *= value;
        self.a *= value;
        self.clamp()
    }

    pub fn add_color(&mut self, color: &Color) -> &mut Self {
        self.r += color.r;
        self.g += color.g;
        self.b += color.b;
        self.clamp()
    }

    pub fn sub_color(&mut self, color: &Color) -> &mut Self {
        self.r -= color.r;
        self.g -= color.g;
        self.b -= color.b;
        self.clamp()
    }

    pub fn clamp(&mut self) -> &mut Self {
        self.r = clamp01(self.r);
        self.g = clamp01(self.g);
        self.b = clamp01(self.b);
        self.a = clamp01(self.a);
        self
    }

    pub fn set(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r = r;
        self.g = g;
        self.b = b;
        self.a = a;
        self.clamp()
    }

    pub fn set_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r = r;
        self.g = g;
        self.b = b;
        self.clamp()
    }

    pub fn set_int(&mut self, rgba: i32) -> &mut Self {
        self.set_rgba8888(rgba)
    }

    pub fn sum(&self) -> f32 {
        self.r + self.g + self.b
    }

    pub fn add_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r += r;
        self.g += g;
        self.b += b;
        self.a += a;
        self.clamp()
    }

    pub fn add_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r += r;
        self.g += g;
        self.b += b;
        self.clamp()
    }

    pub fn sub_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r -= r;
        self.g -= g;
        self.b -= b;
        self.a -= a;
        self.clamp()
    }

    pub fn sub_rgb(&mut self, r: f32, g: f32, b: f32) -> &mut Self {
        self.r -= r;
        self.g -= g;
        self.b -= b;
        self.clamp()
    }

    pub fn inv(&mut self) -> &mut Self {
        self.r = 1.0 - self.r;
        self.g = 1.0 - self.g;
        self.b = 1.0 - self.b;
        self
    }

    pub fn r(&mut self, r: f32) -> &mut Self {
        self.r = r;
        self
    }

    pub fn g(&mut self, g: f32) -> &mut Self {
        self.g = g;
        self
    }

    pub fn b(&mut self, b: f32) -> &mut Self {
        self.b = b;
        self
    }

    pub fn a(&mut self, a: f32) -> &mut Self {
        self.a = a;
        self
    }

    pub fn mul_a(&mut self, a: f32) -> &mut Self {
        self.a *= a;
        self
    }

    pub fn mul_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) -> &mut Self {
        self.r *= r;
        self.g *= g;
        self.b *= b;
        self.a *= a;
        self.clamp()
    }

    pub fn lerp_color(&mut self, target: &Color, t: f32) -> &mut Self {
        self.r += t * (target.r - self.r);
        self.g += t * (target.g - self.g);
        self.b += t * (target.b - self.b);
        self.a += t * (target.a - self.a);
        self.clamp()
    }

    pub fn lerp_rgba(&mut self, r: f32, g: f32, b: f32, a: f32, t: f32) -> &mut Self {
        self.r += t * (r - self.r);
        self.g += t * (g - self.g);
        self.b += t * (b - self.b);
        self.a += t * (a - self.a);
        self.clamp()
    }

    pub fn premultiply_alpha(&mut self) -> &mut Self {
        self.r *= self.a;
        self.g *= self.a;
        self.b *= self.a;
        self
    }

    pub fn dst(&self, other: &Color) -> f32 {
        let dr = self.r - other.r;
        let dg = self.g - other.g;
        let db = self.b - other.b;
        ((dr as f64 * dr as f64 + dg as f64 * dg as f64 + db as f64 * db as f64).sqrt()) as f32
    }

    pub fn write<'a>(&self, to: &'a mut Color) -> &'a mut Color {
        to.set_color(self)
    }

    pub fn hue(&self) -> f32 {
        self.to_hsv()[0]
    }

    pub fn saturation(&self) -> f32 {
        self.to_hsv()[1]
    }

    pub fn value(&self) -> f32 {
        self.to_hsv()[2]
    }

    pub fn set_hue(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[0] = amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn set_saturation(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[1] = amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn set_value(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[2] = amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn shift_hue(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[0] += amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn shift_saturation(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[1] += amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn shift_value(&mut self, amount: f32) -> &mut Self {
        let mut hsv = self.to_hsv();
        hsv[2] += amount;
        self.from_hsv(hsv[0], hsv[1], hsv[2])
    }

    pub fn to_float_bits(&self) -> f32 {
        let color = ((255.0 * self.a) as i32) << 24
            | ((255.0 * self.b) as i32) << 16
            | ((255.0 * self.g) as i32) << 8
            | (255.0 * self.r) as i32;
        Color::int_to_float_color(color)
    }

    pub fn to_double_bits(&self) -> f64 {
        Color::to_double_bits_f(self.r, self.g, self.b, self.a)
    }

    pub fn abgr(&self) -> i32 {
        ((255.0 * self.a) as i32) << 24
            | ((255.0 * self.b) as i32) << 16
            | ((255.0 * self.g) as i32) << 8
            | (255.0 * self.r) as i32
    }

    pub fn from_hsv(&mut self, h: f32, s: f32, v: f32) -> &mut Self {
        let x = (h / 60.0 + 6.0) % 6.0;
        let i = x as i32;
        let f = x - i as f32;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        match i {
            0 => {
                self.r = v;
                self.g = t;
                self.b = p;
            }
            1 => {
                self.r = q;
                self.g = v;
                self.b = p;
            }
            2 => {
                self.r = p;
                self.g = v;
                self.b = t;
            }
            3 => {
                self.r = p;
                self.g = q;
                self.b = v;
            }
            4 => {
                self.r = t;
                self.g = p;
                self.b = v;
            }
            _ => {
                self.r = v;
                self.g = p;
                self.b = q;
            }
        }
        self.clamp()
    }

    pub fn to_hsv(&self) -> [f32; 3] {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let range = max - min;
        let mut hsv = [0f32; 3];
        if range == 0.0 {
            hsv[0] = 0.0;
        } else if max == self.r {
            hsv[0] = (60.0 * (self.g - self.b) / range + 360.0) % 360.0;
        } else if max == self.g {
            hsv[0] = 60.0 * (self.b - self.r) / range + 120.0;
        } else {
            hsv[0] = 60.0 * (self.r - self.g) / range + 240.0;
        }

        if max > 0.0 {
            hsv[1] = 1.0 - min / max;
        } else {
            hsv[1] = 0.0;
        }
        hsv[2] = max;
        hsv
    }

    pub fn hsv_to_rgb(h: f32, s: f32, v: f32, alpha: f32) -> Color {
        let mut c = Color::hsv_to_rgb3(h, s, v);
        c.a = alpha;
        c
    }

    pub fn hsv_to_rgb3(h: f32, s: f32, v: f32) -> Color {
        let mut c = Color::new(1.0, 1.0, 1.0, 1.0);
        Color::hsv_to_rgb_into(h, s, v, &mut c);
        c
    }

    pub fn hsv_to_rgb_into(mut h: f32, mut s: f32, mut v: f32, target: &mut Color) -> &mut Color {
        if h == 360.0 {
            h = 359.0;
        }
        h = (h as f64).max(0.0).min(360.0) as f32;
        s = (s as f64).max(0.0).min(100.0) as f32;
        v = (v as f64).max(0.0).min(100.0) as f32;
        s /= 100.0;
        v /= 100.0;
        h /= 60.0;
        let i = Mathf::floor(h);
        let f = h - i as f32;
        let p = v * (1.0 - s);
        let q = v * (1.0 - s * f);
        let t = v * (1.0 - s * (1.0 - f));
        let (r, g, b) = match i {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        let alpha = target.a;
        target.set(r, g, b, alpha);
        target
    }

    pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [i32; 3] {
        let min = r.min(g).min(b);
        let max = r.max(g).max(b);
        let mut v = max;
        let delta = max - min;
        let mut h;
        let mut s;
        if max != 0.0 {
            s = delta / max;
        } else {
            s = 0.0;
            h = 0.0;
            return [Mathf::round(h), Mathf::round(s), Mathf::round(v)];
        }
        if delta == 0.0 {
            h = 0.0;
        } else if r == max {
            h = (g - b) / delta;
        } else if g == max {
            h = 2.0 + (b - r) / delta;
        } else {
            h = 4.0 + (r - g) / delta;
        }
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
        s *= 100.0;
        v *= 100.0;
        [Mathf::round(h), Mathf::round(s), Mathf::round(v)]
    }

    pub fn cpy(&self) -> Color {
        *self
    }

    pub fn lerp_colors(&mut self, colors: &[Color], s: f32) -> &mut Self {
        let l = colors.len() as i32;
        let a = colors[Mathf::clamp((s * (l - 1) as f32) as i32, 0, l - 1) as usize];
        let b = colors[Mathf::clamp((s * (l - 1) as f32 + 1.0) as i32, 0, l - 1) as usize];
        let n = s * (l - 1) as f32 - (s * (l - 1) as f32) as i32 as f32;
        let i = 1.0 - n;
        self.set(a.r * i + b.r * n, a.g * i + b.g * n, a.b * i + b.b * n, 1.0)
    }

    /// R value of an RGBA packed color.
    pub fn ri(rgba: i32) -> i32 {
        ((rgba as u32 & 0xff00_0000) >> 24) as i32
    }

    pub fn gi(rgba: i32) -> i32 {
        ((rgba as u32 & 0x00ff_0000) >> 16) as i32
    }

    pub fn bi(rgba: i32) -> i32 {
        ((rgba as u32 & 0x0000_ff00) >> 8) as i32
    }

    pub fn ai(rgba: i32) -> i32 {
        (rgba as u32 & 0x0000_00ff) as i32
    }

    fn clampf(value: f32) -> i32 {
        ((value as i32).max(0)).min(255)
    }

    /// Multiplies 2 RGBA colors together.
    pub fn muli(ca: i32, cb: i32) -> i32 {
        let (r, g, b, a) = (Color::ri(ca), Color::gi(ca), Color::bi(ca), Color::ai(ca));
        let (r2, g2, b2, a2) = (Color::ri(cb), Color::gi(cb), Color::bi(cb), Color::ai(cb));
        (Color::clampf(r as f32 * r2 as f32 / 255.0) << 24)
            | (Color::clampf(g as f32 * g2 as f32 / 255.0) << 16)
            | (Color::clampf(b as f32 * b2 as f32 / 255.0) << 8)
            | Color::clampf(a as f32 * a2 as f32 / 255.0)
    }

    /// Multiplies an RGBA color by a float. Alpha is not multiplied.
    pub fn muli_f(rgba: i32, value: f32) -> i32 {
        let (r, g, b, a) = (Color::ri(rgba), Color::gi(rgba), Color::bi(rgba), Color::ai(rgba));
        (Color::clampf(r as f32 * value) << 24)
            | (Color::clampf(g as f32 * value) << 16)
            | (Color::clampf(b as f32 * value) << 8)
            | a
    }
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        self.abgr() == other.abgr()
    }
}

impl std::hash::Hash for Color {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut result = if self.r != 0.0 { self.r.to_bits() as i32 } else { 0 };
        result = 31 * result + if self.g != 0.0 { self.g.to_bits() as i32 } else { 0 };
        result = 31 * result + if self.b != 0.0 { self.b.to_bits() as i32 } else { 0 };
        result = 31 * result + if self.a != 0.0 { self.a.to_bits() as i32 } else { 0 };
        state.write_i32(result);
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let packed = (((255.0 * self.r) as i32) << 24)
            | (((255.0 * self.g) as i32) << 16)
            | (((255.0 * self.b) as i32) << 8)
            | ((255.0 * self.a) as i32);
        write!(f, "{:08x}", packed as u32)
    }
}

fn parse_hex(string: &str, from: usize, to: usize) -> i32 {
    let mut total = 0;
    for i in from..to {
        let c = string.as_bytes()[i] as char;
        total += c.to_digit(16).unwrap_or(0) as i32 * if i == from { 16 } else { 1 };
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_roundtrip() {
        let c = Color::new(0.5, 0.25, 1.0, 0.75);
        let packed = c.rgba8888();
        let d = Color::from_ints(packed);
        assert!((d.r - c.r).abs() < 0.01);
        assert!((d.g - c.g).abs() < 0.01);
        assert!((d.b - c.b).abs() < 0.01);
        assert!((d.a - c.a).abs() < 0.01);
    }

    #[test]
    fn named_constants() {
        assert_eq!(Color::WHITE.rgba8888(), 0xffffffffu32 as i32);
        assert_eq!(Color::BLACK.rgba8888(), 0x000000ff);
        assert_eq!(Color::CLEAR.rgba8888(), 0x00000000);
    }

    #[test]
    fn hex_roundtrip() {
        let c = Color::value_of("ff8000ff");
        assert_eq!(c.to_string(), "ff8000ff");
        let c2 = Color::value_of("#00ff0080");
        assert_eq!(c2.r, 0.0);
        assert_eq!(c2.g, 1.0);
    }

    #[test]
    fn hsv_roundtrip() {
        let mut c = Color::new(1.0, 0.0, 0.0, 1.0);
        let hsv = c.to_hsv();
        assert!((hsv[0] - 0.0).abs() < 1.0);
        c.from_hsv(120.0, 1.0, 1.0);
        assert!((c.g - 1.0).abs() < 0.01);
        assert!(c.r.abs() < 0.01);
    }
}
