//! Mirrors `mindustry.io` (headless TypeIO and save container).

pub mod save;
pub mod type_io;

pub use save::{SaveData, SaveIO, SaveVersion, SAVE_MAGIC};
pub use type_io::{ObjectValue, TypeIO};
