//! Rust port of the [Arc](https://github.com/Anuken/Arc) game framework core.
//!
//! This crate mirrors the Java package layout of `arc-core` as closely as
//! possible so that Mindustry sources can be translated 1:1. Original package
//! names that collide with Rust keywords are renamed:
//!
//! * `arc.struct` -> [`structs`]
//!
//! Everything else keeps its original name (`arc.math`, `arc.util`, ...).

pub mod graphics;
pub mod math;
pub mod structs;
pub mod util;
