//! Mirrors `mindustry.type.CellLiquid` — **partial**.
//!
//! Java extends `Liquid`; Rust has no inheritance, so the cell-specific data and
//! behaviour live here and a `Liquid` optionally carries a `CellLiquid` (see
//! [`Liquid::cell`]). Content stays `Arc<Liquid>` like every other liquid.
//!
//! Ported: fields and `react`. `update(Puddle)` and `drawPuddle` need
//! `Puddle`/`Tile`/`Building` and the render layer (TODO).

use arc::graphics::Color;

/// Cell-specific data for a liquid that draws cells in its puddle.
#[derive(Debug, Clone)]
pub struct CellLiquid {
    pub color_from: Color,
    pub color_to: Color,
    /// Number of drawn cells.
    pub cells: i32,
    /// Liquid this spreads into (`None` == Java `null`).
    pub spread_target: Option<i16>,
    pub max_spread: f32,
    pub spread_conversion: f32,
    pub spread_damage: f32,
    pub remove_scaling: f32,
}

impl Default for CellLiquid {
    fn default() -> Self {
        CellLiquid {
            color_from: Color::WHITE,
            color_to: Color::WHITE,
            cells: 6,
            spread_target: None,
            max_spread: 0.75,
            spread_conversion: 1.2,
            spread_damage: 0.11,
            remove_scaling: 0.25,
        }
    }
}

impl CellLiquid {
    pub fn new() -> Self {
        CellLiquid::default()
    }

    /// Mirrors `CellLiquid.react`: only the spread target is absorbed.
    pub fn react(&self, other_id: i16, amount: f32) -> f32 {
        if Some(other_id) == self.spread_target {
            amount
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_java() {
        let c = CellLiquid::new();
        assert_eq!(c.cells, 6);
        assert_eq!(c.max_spread, 0.75);
        assert_eq!(c.spread_conversion, 1.2);
        assert_eq!(c.spread_damage, 0.11);
        assert_eq!(c.remove_scaling, 0.25);
        assert_eq!(c.spread_target, None);
    }

    #[test]
    fn react_only_absorbs_target() {
        let mut c = CellLiquid::new();
        c.spread_target = Some(0);
        assert_eq!(c.react(0, 5.0), 5.0);
        assert_eq!(c.react(1, 5.0), 0.0);
    }
}
