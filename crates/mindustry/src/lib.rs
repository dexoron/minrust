//! Rust port of [Mindustry](https://github.com/Anuken/Mindustry).
//!
//! The port is built bottom-up. The current milestone covers the content type
//! system: `ctype` (content/registry) and `type` (Item, Liquid, stacks).

use arc as _;

/// Mirrors `Vars.tilesize`.
pub const VARS_TILESIZE: f32 = 8.0;

pub mod content;
pub mod ctype;
pub mod entities;
pub mod game;
pub mod graphics;
pub mod io;
pub mod maps;
pub mod net;
pub mod r#type;
pub mod world;
