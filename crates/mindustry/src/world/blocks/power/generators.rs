//! Mirrors the power generator blocks:
//! `PowerGenerator`, `SolarGenerator`, `ThermalGenerator`, `ConsumeGenerator`,
//! `NuclearReactor` and `ImpactReactor`.

use arc::math::Mathf;
use arc::util::Time;

use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// Creates a `PowerGenerator` (`PowerGenerator(String)`).
pub fn power_generator(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_power = true;
    b.outputs_power = true;
    b.consumes_power = false;
    b.base_explosiveness = 5.0;
    b
}

/// Creates a `SolarGenerator` (`SolarGenerator(String)`).
pub fn solar_generator(name: impl Into<String>) -> Block {
    let mut b = power_generator(name);
    b.data_factory = |_| BuildData::SolarGenerator;
    b
}

/// The `ThermalGeneratorBuild` fields.
#[derive(Debug, Default)]
pub struct ThermalGeneratorData {
    /// Sum of the heat attribute over the linked tiles.
    pub sum: f32,
}

/// Creates a `ThermalGenerator` (`ThermalGenerator(String)`).
pub fn thermal_generator(name: impl Into<String>) -> Block {
    let mut b = power_generator(name);
    b.no_update_disabled = true;
    b.data_factory = |_| BuildData::ThermalGenerator(ThermalGeneratorData::default());
    b
}

/// The `ConsumeGeneratorBuild` fields.
#[derive(Debug, Default)]
pub struct ConsumeGeneratorData {
    pub warmup: f32,
    pub total_time: f32,
    pub efficiency_multiplier: f32,
    pub item_duration_multiplier: f32,
    pub generate_time: f32,
}

/// Creates a `ConsumeGenerator` (`ConsumeGenerator(String)`).
pub fn consume_generator(name: impl Into<String>) -> Block {
    let mut b = power_generator(name);
    b.data_factory = |_| BuildData::ConsumeGenerator(ConsumeGeneratorData {
        efficiency_multiplier: 1.0,
        item_duration_multiplier: 1.0,
        ..Default::default()
    });
    b
}

/// The `NuclearReactorBuild` fields.
#[derive(Debug, Default)]
pub struct NuclearReactorData {
    pub heat: f32,
    pub heat_progress: f32,
}

/// Creates a `NuclearReactor` (`NuclearReactor(String)`).
pub fn nuclear_reactor(name: impl Into<String>) -> Block {
    let mut b = power_generator(name);
    b.item_capacity = 30;
    b.liquid_capacity = 30.0;
    b.has_items = true;
    b.has_liquids = true;
    // Slot 0 is the fuel timer; `init_block` assigns `timer_dump` slot 1.
    b.timers = 1;
    b.data_factory = |_| BuildData::NuclearReactor(NuclearReactorData::default());
    b
}

/// The `ImpactReactorBuild` fields.
#[derive(Debug, Default)]
pub struct ImpactReactorData {
    pub warmup: f32,
    pub total_progress: f32,
}

/// Creates an `ImpactReactor` (`ImpactReactor(String)`).
pub fn impact_reactor(name: impl Into<String>) -> Block {
    let mut b = power_generator(name);
    b.has_liquids = true;
    b.liquid_capacity = 30.0;
    b.has_items = true;
    b.outputs_power = true;
    b.consumes_power = true;
    b.power_production = 0.0;
    b.timers = 1;
    b.data_factory = |_| BuildData::ImpactReactor(ImpactReactorData::default());
    b
}

impl World {
    /// `ThermalGeneratorBuild.onProximityAdded()` — sums the heat attribute.
    pub fn thermal_generator_on_proximity_update(&mut self, id: BuildId) {
        let Some(b) = self.building(id) else {
            return;
        };
        let block = b.block.clone();
        let sum: f32 = self
            .linked_tiles(b.tile_x as i32, b.tile_y as i32, &block)
            .iter()
            .map(|t| t.floor().heat)
            .sum();
        if let Some(b) = self.building_mut(id) {
            if let BuildData::ThermalGenerator(data) = &mut b.data {
                data.sum = sum;
            }
        }
    }

    /// `SolarGeneratorBuild.updateTile()`.
    ///
    /// TODO(rules): `state.rules.solarMultiplier`/lighting are not ported, so
    /// daylight is always full.
    pub fn update_solar_generator(&mut self, id: BuildId) {
        if let Some(b) = self.building_mut(id) {
            b.production_efficiency = if b.enabled { 1.0 } else { 0.0 };
        }
    }

    /// `ThermalGeneratorBuild.updateTile()`.
    pub fn update_thermal_generator(&mut self, id: BuildId) {
        let (sum, delta, output_liquid, has_liquids, liquid_capacity) = match self.building(id) {
            Some(b) => {
                let sum = match &b.data {
                    BuildData::ThermalGenerator(d) => d.sum,
                    _ => 0.0,
                };
                (
                    sum,
                    b.delta(),
                    b.block.output_liquid.clone(),
                    b.block.has_liquids,
                    b.block.liquid_capacity,
                )
            }
            None => return,
        };

        // `attribute.env()` is zero for heat.
        let efficiency = sum;
        if let Some(b) = self.building_mut(id) {
            b.production_efficiency = efficiency;
        }

        if let Some(output) = output_liquid {
            if has_liquids {
                let current = self
                    .building(id)
                    .and_then(|b| b.liquids.as_ref().map(|l| l.get(&output.liquid)))
                    .unwrap_or(0.0);
                let added = (efficiency * delta * output.amount as f32).min(liquid_capacity - current);
                if added > 0.0 {
                    self.building_handle_liquid(id, id, &output.liquid, added);
                }
                self.dump_liquid(id, &output.liquid, 2.0, -1);
            }
        }
    }

    /// `ConsumeGeneratorBuild.updateEfficiencyMultiplier()` is a no-op here:
    /// item/liquid filter consumers are not used by the ported blocks.
    pub fn update_consume_generator(&mut self, id: BuildId) {
        let (efficiency, delta, has_items, output_liquid, liquid_capacity, item_duration) =
            match self.building(id) {
                Some(b) => (
                    b.efficiency,
                    b.delta(),
                    b.block.has_items,
                    b.block.output_liquid.clone(),
                    b.block.liquid_capacity,
                    b.block.item_duration,
                ),
                None => return,
            };

        let valid = efficiency > 0.0;
        let (warmup, multiplier, item_mult) = {
            let Some(b) = self.building_mut(id) else {
                return;
            };
            let BuildData::ConsumeGenerator(data) = &mut b.data else {
                return;
            };
            data.warmup = Mathf::lerp_delta(data.warmup, if valid { 1.0 } else { 0.0 }, 0.05);
            b.production_efficiency = efficiency * data.efficiency_multiplier;
            data.total_time += data.warmup * Time::delta();
            (data.warmup, data.efficiency_multiplier, data.item_duration_multiplier)
        };
        let _ = warmup;

        let production_efficiency = self
            .building(id)
            .map(|b| b.production_efficiency)
            .unwrap_or(0.0);

        if has_items && valid && self.consume_trigger_valid_for(id) <= 0.0 {
            if let Some(b) = self.building_mut(id) {
                b.consume();
                if let BuildData::ConsumeGenerator(data) = &mut b.data {
                    data.generate_time = 1.0;
                }
            }
        }

        if let Some(output) = output_liquid {
            let current = self
                .building(id)
                .and_then(|b| b.liquids.as_ref().map(|l| l.get(&output.liquid)))
                .unwrap_or(0.0);
            let added = (production_efficiency * delta * output.amount as f32).min(liquid_capacity - current);
            if added > 0.0 {
                self.building_handle_liquid(id, id, &output.liquid, added);
            }
            self.dump_liquid(id, &output.liquid, 2.0, -1);

            let explode = self
                .building(id)
                .map(|b| {
                    b.block.explode_on_full
                        && b.liquids
                            .as_ref()
                            .map(|l| l.get(&output.liquid) >= b.block.liquid_capacity - 0.01)
                            .unwrap_or(false)
                })
                .unwrap_or(false);
            if explode {
                if let Some(b) = self.building_mut(id) {
                    b.killed();
                }
            }
        }

        // Total time tracks the multiplier the same way Java does.
        let _ = multiplier;
        let duration = item_duration * if item_mult == 0.0 { 1.0 } else { item_mult };
        if let Some(b) = self.building_mut(id) {
            if let BuildData::ConsumeGenerator(data) = &mut b.data {
                data.generate_time -= delta / duration;
            }
        }
    }

    /// `NuclearReactorBuild.updateTile()`.
    pub fn update_nuclear_reactor(&mut self, id: BuildId) {
        let (fuel_item, item_capacity, delta, time_scale) = match self.building(id) {
            Some(b) => (
                b.block.fuel_item.clone(),
                b.block.item_capacity,
                b.delta(),
                b.time_scale,
            ),
            None => return,
        };

        let (fuel, heat, enabled) = match self.building(id) {
            Some(b) => {
                let fuel = fuel_item
                    .as_ref()
                    .and_then(|item| b.items.as_ref().map(|i| i.get(item)))
                    .unwrap_or(0);
                let heat = match &b.data {
                    BuildData::NuclearReactor(d) => d.heat,
                    _ => 0.0,
                };
                (fuel, heat, b.enabled)
            }
            None => return,
        };
        let fullness = fuel as f32 / item_capacity as f32;

        if let Some(b) = self.building_mut(id) {
            b.production_efficiency = fullness;
        }

        let mut new_heat = heat;
        if fuel > 0 && enabled {
            new_heat += fullness * 0.01 * delta.min(4.0);
            let heat_consume_rate = 10.0;
            let duration = 120.0
                / (time_scale + if new_heat > heat { heat * heat_consume_rate } else { 0.0 });
            let ready = self
                .building_mut(id)
                .map(|b| b.timer.timer.get_at(0, duration))
                .unwrap_or(false);
            if ready {
                if let Some(b) = self.building_mut(id) {
                    b.consume();
                }
            }
        } else {
            if let Some(b) = self.building_mut(id) {
                b.production_efficiency = 0.0;
            }
            new_heat = (new_heat - Time::delta() / (60.0 * 20.0)).max(0.0);
        }

        // Coolant.
        if new_heat > 0.0 {
            if let Some((current_liquid, current_amount)) = self.building(id).and_then(|b| {
                b.liquids
                    .as_ref()
                    .map(|l| (l.current().clone(), l.current_amount()))
            }) {
                let max_used = current_amount.min(new_heat / 0.5);
                new_heat -= max_used * 0.5;
                if let Some(b) = self.building_mut(id) {
                    if let Some(liquids) = &mut b.liquids {
                        liquids.remove(&current_liquid, max_used);
                    }
                }
            }
        }

        new_heat = Mathf::clamp_f(new_heat, 0.0, 1.0);
        if let Some(b) = self.building_mut(id) {
            if let BuildData::NuclearReactor(data) = &mut b.data {
                data.heat = new_heat;
                data.heat_progress =
                    Mathf::approach_delta(data.heat_progress, new_heat * 8.0, delta);
            }
        }

        if new_heat >= 0.999 {
            if let Some(b) = self.building_mut(id) {
                b.killed();
            }
        }
    }

    /// `ImpactReactorBuild.updateTile()`.
    pub fn update_impact_reactor(&mut self, id: BuildId) {
        let (efficiency, power_status, delta, item_duration, time_scale) = match self.building(id) {
            Some(b) => (
                b.efficiency,
                b.power.as_ref().map(|p| p.status).unwrap_or(0.0),
                b.delta(),
                b.block.item_duration,
                b.time_scale,
            ),
            None => return,
        };

        let mut warmup = 0.0;
        if efficiency >= 0.9999 && power_status >= 0.99 {
            if let Some(b) = self.building_mut(id) {
                if let BuildData::ImpactReactor(data) = &mut b.data {
                    data.warmup = Mathf::lerp_delta(data.warmup, 1.0, 0.001 * time_scale);
                    if Mathf::equal_tol(data.warmup, 1.0, 0.001) {
                        data.warmup = 1.0;
                    }
                    warmup = data.warmup;
                }
            }
            let ready = self
                .building_mut(id)
                .map(|b| b.timer.timer.get_at(0, item_duration / time_scale))
                .unwrap_or(false);
            if ready {
                if let Some(b) = self.building_mut(id) {
                    b.consume();
                }
            }
        } else if let Some(b) = self.building_mut(id) {
            if let BuildData::ImpactReactor(data) = &mut b.data {
                data.warmup = Mathf::lerp_delta(data.warmup, 0.0, 0.01);
                warmup = data.warmup;
            }
        }

        if let Some(b) = self.building_mut(id) {
            if let BuildData::ImpactReactor(data) = &mut b.data {
                data.total_progress += warmup * Time::delta();
            }
            b.production_efficiency = Mathf::pow(warmup, 5.0);
        }

        let _ = delta;
    }

    fn consume_trigger_valid_for(&self, id: BuildId) -> f32 {
        self.building(id)
            .and_then(|b| match &b.data {
                BuildData::ConsumeGenerator(d) => Some(d.generate_time),
                _ => None,
            })
            .unwrap_or(0.0)
    }
}