//! Per-building state for blocks that add fields in Java inner classes.
//!
//! Arc's annotation processor never merges these (they are plain Java
//! subclasses), so the Rust port keeps them in one tagged enum stored on
//! [`Building`](crate::world::Building). New block families add a variant here.

use super::distribution::{
    ConveyorData, JunctionData, OverflowGateData, RouterData, SorterData,
};
use super::liquid::ConduitData;
use super::power::{
    ConsumeGeneratorData, ImpactReactorData, NuclearReactorData, ThermalGeneratorData,
};
use super::production::{DrillData, GenericCrafterData, PumpData, SolidPumpData};
use super::sandbox::ItemSourceData;
use super::storage::UnloaderData;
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

    // --- production ---
    GenericCrafter(GenericCrafterData),
    Drill(DrillData),
    Pump(PumpData),
    SolidPump(SolidPumpData),

    // --- power ---
    /// `SolarGeneratorBuild` (`SolarGenerator` keeps no extra state).
    SolarGenerator,
    ThermalGenerator(ThermalGeneratorData),
    ConsumeGenerator(ConsumeGeneratorData),
    NuclearReactor(NuclearReactorData),
    ImpactReactor(ImpactReactorData),

    // --- storage ---
    /// `StorageBlock`/`CoreBlock` (no extra state; only acceptItem differs).
    StorageBlock,
    Unloader(UnloaderData),

    // --- liquid ---
    Conduit(ConduitData),
    /// `LiquidRouterBuild` (no extra state).
    LiquidRouter,
    /// `LiquidJunctionBuild` (no extra state).
    LiquidJunction,

    // --- sandbox ---
    ItemSource(ItemSourceData),
    /// `ItemVoidBuild` (no extra state).
    ItemVoid,
    LiquidSource(super::liquid::LiquidSourceData),
    /// `LiquidVoidBuild` (no extra state).
    LiquidVoid,
}

/// The default [`Block::data_factory`](crate::world::Block) value.
pub fn empty_build_data(_block: &Block) -> BuildData {
    BuildData::None
}