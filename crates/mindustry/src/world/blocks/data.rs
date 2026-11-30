//! Per-building state for blocks that add fields in Java inner classes.
//!
//! Arc's annotation processor never merges these (they are plain Java
//! subclasses), so the Rust port keeps them in one tagged enum stored on
//! [`Building`](crate::world::Building). New block families add a variant here.

use super::distribution::{
    ConveyorData, JunctionData, OverflowGateData, RouterData, SorterData,
};
use crate::world::Block;

/// Block-specific building state (`Building` subclass fields).
#[derive(Debug, Default)]
pub enum BuildData {
    /// A plain `Building`.
    #[default]
    None,
    Router(RouterData),
    Conveyor(ConveyorData),
    Sorter(SorterData),
    OverflowGate(OverflowGateData),
    Junction(JunctionData),
}

/// The default [`Block::data_factory`](crate::world::Block) value.
pub fn empty_build_data(_block: &Block) -> BuildData {
    BuildData::None
}