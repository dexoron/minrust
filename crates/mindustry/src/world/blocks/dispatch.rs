//! Virtual-dispatch equivalents for `Building` subclass overrides.
//!
//! Java overrides `acceptItem`/`handleItem`/`updateTile`/... in each block's
//! inner build class. Here the block state lives in [`BuildData`] and these
//! `impl World` methods dispatch on it. Callers (transfer, conveyors, power)
//! must use them instead of [`Building::accept_item`] directly.

use std::sync::Arc;

use crate::r#type::{Item, Liquid};

use super::data::BuildData;
use crate::world::building::BuildId;
use crate::world::World;

/// The dispatched block family.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Base,
    Router,
    Junction,
    Conveyor,
    Sorter,
    OverflowGate,
    GenericCrafter,
    Drill,
    Pump,
    SolidPump,
    SolarGenerator,
    ThermalGenerator,
    ConsumeGenerator,
    NuclearReactor,
    ImpactReactor,
    Diode,
    StorageBlock,
    Unloader,
    Conduit,
    LiquidRouter,
    LiquidJunction,
    ItemSource,
    ItemVoid,
    LiquidSource,
    LiquidVoid,
}

impl World {
    fn data_kind(&self, id: BuildId) -> Option<Kind> {
        self.building(id).map(|b| match &b.data {
            BuildData::Router(_) => Kind::Router,
            BuildData::Junction(_) => Kind::Junction,
            BuildData::Conveyor(_) => Kind::Conveyor,
            BuildData::Sorter(_) => Kind::Sorter,
            BuildData::OverflowGate(_) => Kind::OverflowGate,
            BuildData::GenericCrafter(_) => Kind::GenericCrafter,
            BuildData::Drill(_) => Kind::Drill,
            BuildData::Pump(_) => Kind::Pump,
            BuildData::SolidPump(_) => Kind::SolidPump,
            BuildData::SolarGenerator => Kind::SolarGenerator,
            BuildData::ThermalGenerator(_) => Kind::ThermalGenerator,
            BuildData::ConsumeGenerator(_) => Kind::ConsumeGenerator,
            BuildData::NuclearReactor(_) => Kind::NuclearReactor,
            BuildData::ImpactReactor(_) => Kind::ImpactReactor,
            BuildData::StorageBlock => Kind::StorageBlock,
            BuildData::Unloader(_) => Kind::Unloader,
            BuildData::Conduit(_) => Kind::Conduit,
            BuildData::LiquidRouter => Kind::LiquidRouter,
            BuildData::LiquidJunction => Kind::LiquidJunction,
            BuildData::ItemSource(_) => Kind::ItemSource,
            BuildData::ItemVoid => Kind::ItemVoid,
            BuildData::LiquidSource(_) => Kind::LiquidSource,
            BuildData::LiquidVoid => Kind::LiquidVoid,
            BuildData::None => {
                if b.block.is_diode {
                    Kind::Diode
                } else {
                    Kind::Base
                }
            }
        })
    }

    /// `Building.nearby(int rotation)` — 0: +x, 1: +y, 2: -x, 3: -y.
    pub fn build_at_rotation(&self, id: BuildId, rotation: i32) -> Option<BuildId> {
        let b = self.building(id)?;
        let (dx, dy) = match rotation {
            0 => (1, 0),
            1 => (0, 1),
            2 => (-1, 0),
            3 => (0, -1),
            _ => return None,
        };
        self.build_id(b.tile_x as i32 + dx, b.tile_y as i32 + dy)
    }

    /// `source.relativeTo(target.tile)` — the relative direction of `target`
    /// from `source` (used by junctions/sorters/gates).
    pub fn relative_between(&self, source: BuildId, target: BuildId) -> i8 {
        match (self.building(source), self.building(target)) {
            (Some(s), Some(t)) => s.relative_to_xy(t.tile_x as i32, t.tile_y as i32),
            _ => -1,
        }
    }

    /// Dispatches `Building.acceptItem(Building, Item)`.
    pub fn building_accept_item(&self, target: BuildId, source: BuildId, item: &Arc<Item>) -> bool {
        match self.data_kind(target) {
            Some(Kind::Router) => self.router_accept(target, source, item),
            Some(Kind::Junction) => self.junction_accept(target, source, item),
            Some(Kind::Conveyor) => self.conveyor_accept(target, source, item),
            Some(Kind::Sorter) => self.sorter_accept(target, source, item),
            Some(Kind::OverflowGate) => self.overflow_accept(target, source, item),
            Some(Kind::StorageBlock) => {
                let t = self.building(target).unwrap();
                match &t.items {
                    Some(items) => items.get(item) < t.get_maximum_accepted(item),
                    None => false,
                }
            }
            Some(Kind::ItemVoid) => {
                self.building(target).map(|b| b.enabled).unwrap_or(false)
            }
            Some(Kind::Base) => {
                let t = self.building(target).unwrap();
                match self.building(source) {
                    Some(s) => t.accept_item(s, item),
                    None => t.accept_item(t, item),
                }
            }
            _ => false,
        }
    }

    /// Dispatches `Building.handleItem(Building, Item)`.
    pub fn building_handle_item(&mut self, target: BuildId, source: BuildId, item: &Arc<Item>) {
        match self.data_kind(target) {
            Some(Kind::Router) => self.router_handle(target, source, item),
            Some(Kind::Junction) => self.junction_handle(target, source, item),
            Some(Kind::Conveyor) => self.conveyor_handle(target, source, item),
            Some(Kind::Sorter) => self.sorter_handle(target, source, item),
            Some(Kind::OverflowGate) => self.overflow_handle(target, source, item),
            Some(Kind::Base) | Some(Kind::StorageBlock) => {
                if let Some(b) = self.building_mut(target) {
                    if let Some(items) = &mut b.items {
                        items.add(item, 1);
                    }
                }
            }
            _ => {}
        }
    }

    /// Dispatches `Building.removeStack(Item, int)`.
    pub fn building_remove_stack(&mut self, target: BuildId, item: &Arc<Item>, amount: i32) -> i32 {
        match self.data_kind(target) {
            Some(Kind::Router) => self.router_remove_stack(target, item, amount),
            Some(Kind::Conveyor) => self.conveyor_remove_stack(target, item, amount),
            _ => self
                .building_mut(target)
                .map(|b| b.remove_stack(item, amount))
                .unwrap_or(0),
        }
    }

    /// Dispatches `Building.acceptLiquid(Building, Liquid)`.
    pub fn building_accept_liquid(
        &self,
        target: BuildId,
        source: BuildId,
        liquid: &Arc<Liquid>,
    ) -> bool {
        match self.data_kind(target) {
            Some(Kind::Conduit) => self.conduit_accept_liquid(target, source, liquid),
            Some(Kind::LiquidRouter) => self.router_accept_liquid(target, liquid),
            Some(Kind::LiquidVoid) => {
                self.building(target).map(|b| b.enabled).unwrap_or(false)
            }
            _ => match (self.building(target), self.building(source)) {
                (Some(t), Some(s)) => t.accept_liquid(s, liquid),
                (Some(t), None) => t.accept_liquid(t, liquid),
                _ => false,
            },
        }
    }

    /// Dispatches `Building.handleLiquid(Building, Liquid, float)`.
    pub fn building_handle_liquid(
        &mut self,
        target: BuildId,
        _source: BuildId,
        liquid: &Arc<Liquid>,
        amount: f32,
    ) {
        match self.data_kind(target) {
            Some(Kind::LiquidVoid) => {
                if let Some(b) = self.building_mut(target) {
                    if let Some(liquids) = &mut b.liquids {
                        liquids.handle_flow(liquid, amount);
                    }
                }
            }
            _ => {
                if let Some(b) = self.building_mut(target) {
                    if let Some(liquids) = &mut b.liquids {
                        liquids.add(liquid, amount);
                    }
                }
            }
        }
    }

    /// Dispatches `Building.getLiquidDestination(Building, Liquid)`.
    pub fn building_liquid_destination(
        &self,
        target: BuildId,
        from: BuildId,
        liquid: &Arc<Liquid>,
    ) -> BuildId {
        if matches!(self.data_kind(target), Some(Kind::LiquidJunction)) {
            self.junction_destination(target, from, liquid)
        } else {
            self.building(target)
                .map(|b| b.get_liquid_destination(b, liquid))
                .unwrap_or(target)
        }
    }

    /// `BuildingComp.onProximityUpdate()` dispatch (conveyor `next` links,
    /// drill ore counting, pump tile scanning, thermal heat sums).
    pub fn building_on_proximity_update(&mut self, id: BuildId) {
        match self.data_kind(id) {
            Some(Kind::Conveyor) => self.conveyor_on_proximity_update(id),
            Some(Kind::Drill) => self.drill_on_proximity_update(id),
            Some(Kind::Pump) | Some(Kind::SolidPump) => self.pump_on_proximity_update(id),
            Some(Kind::ThermalGenerator) => self.thermal_generator_on_proximity_update(id),
            _ => {}
        }
    }

    /// `BuildingComp.placed()` dispatch (power-node auto-linking).
    pub fn building_placed(&mut self, id: BuildId) {
        if let Some(b) = self.building(id) {
            if b.block.is_power_node {
                self.node_autolink(id);
            }
        }
    }

    /// Updates every building with `block.update`.
    ///
    /// Java's `Groups.build` iterates updating entities; this is the headless
    /// equivalent, dispatching per-block logic first. Power graphs are updated
    /// afterwards, mirroring the `PowerGraphUpdater` entities.
    pub fn update_buildings(&mut self) {
        let ids: Vec<BuildId> = self
            .each_building()
            .filter(|b| b.block.update)
            .map(|b| b.id)
            .collect();

        for id in ids {
            // Java `BuildingComp.update()` runs consumption first, then calls
            // the virtual `updateTile()` only when allowed.
            let run = match self.building_mut(id) {
                Some(b) => {
                    b.update_building();
                    b.enabled || !b.block.no_update_disabled
                }
                None => false,
            };
            if !run {
                continue;
            }
            match self.data_kind(id) {
                Some(Kind::Router) => self.update_router(id),
                Some(Kind::Junction) => self.update_junction(id),
                Some(Kind::Conveyor) => self.update_conveyor(id),
                Some(Kind::GenericCrafter) => self.update_generic_crafter(id),
                Some(Kind::Drill) => self.update_drill(id),
                Some(Kind::Pump) => self.update_pump(id),
                Some(Kind::SolidPump) => self.update_solid_pump(id),
                Some(Kind::SolarGenerator) => self.update_solar_generator(id),
                Some(Kind::ThermalGenerator) => self.update_thermal_generator(id),
                Some(Kind::ConsumeGenerator) => self.update_consume_generator(id),
                Some(Kind::NuclearReactor) => self.update_nuclear_reactor(id),
                Some(Kind::ImpactReactor) => self.update_impact_reactor(id),
                Some(Kind::Diode) => self.update_diode(id),
                Some(Kind::Unloader) => self.update_unloader(id),
                Some(Kind::Conduit) => self.update_conduit(id),
                Some(Kind::LiquidRouter) => self.update_liquid_router(id),
                Some(Kind::ItemSource) => self.update_item_source(id),
                Some(Kind::LiquidSource) => self.update_liquid_source(id),
                _ => {}
            }
        }

        self.update_power_graphs();
    }
}
