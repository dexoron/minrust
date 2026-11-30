//! Mirrors `arc.math`.

pub mod angles;
pub mod geom;
pub mod interp;
pub mod mathf;
pub mod rand;
mod scaled;
mod windowed_mean;

pub use angles::Angles;
pub use interp::Interp;
pub use mathf::Mathf;
pub use rand::Rand;
pub use scaled::Scaled;
pub use windowed_mean::WindowedMean;
