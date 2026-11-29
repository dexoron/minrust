//! Mirrors `arc.struct` (renamed to `structs` because `struct` is a Rust keyword).
//!
//! Note: Java `Seq` stores `null` and returns it from methods like `find`/`pop`.
//! Here such methods return `Option` instead, which is the Rust mapping.

mod seq;

pub use seq::Seq;
