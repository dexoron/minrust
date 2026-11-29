//! Rust port of [Mindustry](https://github.com/Anuken/Mindustry).
//!
//! The port is built bottom-up. The current milestone covers the content type
//! system: `ctype` (content/registry) and `type` (Item, Liquid, stacks).

use arc as _;

pub mod content;
pub mod ctype;
pub mod graphics;
pub mod r#type;
