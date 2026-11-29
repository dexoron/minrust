//! Mirrors `arc.math.Scaled`.

use crate::math::interp::Interp;

/// Something with a 0-to-1 progress value.
pub trait Scaled {
    /// 0 to 1.
    fn fin(&self) -> f32;

    /// 1 to 0.
    fn fout(&self) -> f32 {
        1.0 - self.fin()
    }

    /// 1 to 0 (interpolated).
    fn fout_interp(&self, i: &Interp) -> f32 {
        i.apply(self.fout())
    }

    /// 1 to 0, ending at the specified margin.
    fn fout_margin(&self, margin: f32) -> f32 {
        let f = self.fin();
        if f >= 1.0 - margin {
            1.0 - (f - (1.0 - margin)) / margin
        } else {
            1.0
        }
    }

    /// 0 to 1 (interpolated).
    fn fin_interp(&self, i: &Interp) -> f32 {
        i.apply(self.fin())
    }

    /// 0 to 1.
    fn finpow(&self) -> f32 {
        Interp::pow3_out().apply(self.fin())
    }

    /// 1 to 0.
    fn foutpow(&self) -> f32 {
        1.0 - Interp::pow3_out().apply(self.fin())
    }

    /// 0 to 1.
    fn finpowdown(&self) -> f32 {
        Interp::pow3_in().apply(self.fin())
    }

    /// 1 to 0.
    fn foutpowdown(&self) -> f32 {
        1.0 - Interp::pow3_in().apply(self.fin())
    }

    /// 0 to 1 to 0.
    fn fslope(&self) -> f32 {
        (0.5 - (self.fin() - 0.5).abs()) * 2.0
    }
}
