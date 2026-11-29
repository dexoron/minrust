//! Mirrors `mindustry.entities.comp.PosComp`; generated interface `Posc`.

use arc::math::Mathf;

use crate::VARS_TILESIZE;

/// Position interface (generated `Posc`).
pub trait Posc {
    fn get_x(&self) -> f32;
    fn get_y(&self) -> f32;
    fn set_xy(&mut self, x: f32, y: f32);

    fn trns_xy(&mut self, x: f32, y: f32) {
        let nx = self.get_x() + x;
        let ny = self.get_y() + y;
        self.set_xy(nx, ny);
    }

    fn tile_x(&self) -> i32 {
        Mathf::round(self.get_x() / VARS_TILESIZE)
    }

    fn tile_y(&self) -> i32 {
        Mathf::round(self.get_y() / VARS_TILESIZE)
    }
}

/// The fields owned by `PosComp`.
#[derive(Debug, Default, Clone, Copy)]
pub struct PosComp {
    pub x: f32,
    pub y: f32,
}

impl PosComp {
    pub fn new() -> Self {
        PosComp::default()
    }

    pub fn set(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub fn trns(&mut self, x: f32, y: f32) {
        self.x += x;
        self.y += y;
    }

    pub fn tile_x(&self) -> i32 {
        Mathf::round(self.x / VARS_TILESIZE)
    }

    pub fn tile_y(&self) -> i32 {
        Mathf::round(self.y / VARS_TILESIZE)
    }
}

impl Posc for PosComp {
    fn get_x(&self) -> f32 {
        self.x
    }
    fn get_y(&self) -> f32 {
        self.y
    }
    fn set_xy(&mut self, x: f32, y: f32) {
        self.set(x, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_use_tilesize() {
        let mut p = PosComp::new();
        p.set(20.0, -20.0);
        assert_eq!(p.tile_x(), 3); // round(20/8)
        assert_eq!(p.tile_y(), -2); // Java Math.round(-2.5) == -2
        p.trns(4.0, 4.0);
        assert_eq!((p.x, p.y), (24.0, -16.0));
    }
}
