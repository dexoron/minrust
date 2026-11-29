//! Rust port of [Mindustry](https://github.com/Anuken/Mindustry).
//!
//! The port is built bottom-up. The current milestone covers the `ctype`
//! layer (content type registry), which the rest of the content system builds
//! on.

// The Arc port is the foundation for every game layer; wired in as it is ported.
use arc as _;

pub mod ctype;
