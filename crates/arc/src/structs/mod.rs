//! Mirrors `arc.struct` (renamed to `structs` because `struct` is a Rust keyword).
//!
//! Note: Java `Seq` stores `null` and returns it from methods like `find`/`pop`.
//! Here such methods return `Option` instead, which is the Rust mapping.
//!
//! Maps/sets wrap the standard library containers; Java's `ObjectMap`/`IntMap`
//! are unordered, so this preserves their (unspecified) ordering guarantees.

mod bits;
mod int_map;
mod int_set;
mod object_map;
mod object_set;
mod seq;

pub use bits::Bits;
pub use int_map::IntMap;
pub use int_set::IntSet;
pub use object_map::ObjectMap;
pub use object_set::ObjectSet;
pub use seq::Seq;
