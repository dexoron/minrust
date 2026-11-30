//! Mirrors `mindustry.world.modules.BlockModule`.
//!
//! Java's `BlockModule` is an abstract class with `write`/`read`; here it is a
//! trait. `legacy` read semantics are preserved where the Java code branches on
//! them.

use arc::util::io::{Reads, Writes};

/// Compartmentalized tile-entity state.
pub trait BlockModule {
    /// Serializes this module's state.
    fn write(&self, write: &mut Writes);

    /// Reads state written by [`BlockModule::write`].
    fn read(&mut self, read: &mut Reads<'_>, legacy: bool) {
        self.read_current(read);
        let _ = legacy;
    }

    /// Reads current-format state (`read(read, false)`).
    fn read_current(&mut self, read: &mut Reads<'_>);
}
