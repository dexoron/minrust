//! Mirrors `arc.util.io` — the parts needed so far.
//!
//! Java wraps `DataInput`/`DataOutput`; here [`Reads`] borrows a byte slice and
//! [`Writes`] grows a `Vec<u8>`. Both keep Java's big-endian order.

mod reads;
mod writes;

pub use reads::Reads;
pub use writes::Writes;
