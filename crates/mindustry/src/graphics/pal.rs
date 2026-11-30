//! Mirrors `mindustry.graphics.Pal`.
//!
//! Partial port: only the constants referenced so far are present. Hex constants
//! become `const` via [`Color::from_rgba8888`]; constants defined through
//! operations (e.g. `.cpy().mul(...)`) will become functions when needed.

use arc::graphics::Color;

/// Shared palette colors.
pub struct Pal;

impl Pal {
    pub const DARK_OUTLINE: Color = Color::from_rgba8888(0x2d2f39ff);
    pub const SAP: Color = Color::from_rgba8888(0x665c9fff);
    pub const SPORE: Color = Color::from_rgba8888(0x7457ceff);
    pub const LIGHTISH_GRAY: Color = Color::from_rgba8888(0xa2a2a2ff);
    pub const BOOST_TO: Color = Color::from_rgba8888(0xffad4dff);
    pub const LANCER_LASER: Color = Color::from_rgba8888(0xa9d8ffff);
    pub const HEAL: Color = Color::from_rgba8888(0x98ffa9ff);
    pub const ACCENT: Color = Color::from_rgba8888(0xffd37fff);
    pub const GRAY: Color = Color::from_rgba8888(0x454545ff);
    pub const POWER_LIGHT: Color = Color::from_rgba8888(0xfbd367ff);
}
