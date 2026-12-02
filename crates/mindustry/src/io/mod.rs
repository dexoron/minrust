//! Mirrors `mindustry.io` (headless TypeIO and save container).

pub mod json;
pub mod map;
pub mod save;
pub mod type_io;

pub use json::{JsonIO, JsonValue};
pub use map::MapIO;
pub use save::{SaveData, SaveIO, SaveVersion, SAVE_MAGIC};
pub use type_io::{ObjectValue, TypeIO};
