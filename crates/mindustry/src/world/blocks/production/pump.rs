//! Mirrors `mindustry.world.blocks.production.Pump` and `SolidPump`.

use std::sync::Arc;

use arc::math::Mathf;
use arc::util::Time;

use crate::r#type::Liquid;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `PumpBuild` fields.
#[derive(Debug, Default)]
pub struct PumpData {
    pub warmup: f32,
    pub total_progress: f32,
    pub cons_timer: f32,
    pub amount: f32,
    pub liquid_drop: Option<Arc<Liquid>>,
}

/// Creates a `Pump` (`Pump(String)`).
pub fn pump(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_liquids = true;
    b.outputs_liquid = true;
    b.data_factory = |_| BuildData::Pump(PumpData::default());
    b
}

/// The `SolidPumpBuild` fields.
#[derive(Debug, Default)]
pub struct SolidPumpData {
    pub warmup: f32,
    pub pump_time: f32,
    pub boost: f32,
    pub valid_tiles: f32,
    pub last_pump: f32,
}

/// Creates a `SolidPump` (`SolidPump(String)`). `result` is the produced liquid.
pub fn solid_pump(name: impl Into<String>, result: Arc<Liquid>) -> Block {
    let mut b = pump(name);
    b.has_power = true;
    b.pump_result = Some(result);
    b.data_factory = |_| BuildData::SolidPump(SolidPumpData::default());
    b
}

impl Block {
    /// `Pump.canPump(Tile)`.
    pub fn can_pump(&self, tile: &crate::world::Tile) -> bool {
        if self.pump_result.is_some() {
            // SolidPump: everything that is not a liquid floor.
            !tile.floor().is_liquid
        } else {
            tile.floor().liquid_drop.is_some()
        }
    }
}

impl World {
    /// `PumpBuild.onProximityUpdate()`.
    pub fn pump_on_proximity_update(&mut self, id: BuildId) {
        let Some(b) = self.building(id) else {
            return;
        };
        let block = b.block.clone();
        let tiles = self.linked_tiles(b.tile_x as i32, b.tile_y as i32, &block);

        if block.pump_result.is_some() {
            // SolidPump: count solid linked tiles.
            let base = block.base_efficiency;
            let size = block.size;
            let mut valid = 0.0;
            for tile in tiles {
                if block.can_pump(tile) {
                    valid += base / (size * size) as f32;
                }
            }
            if let Some(b) = self.building_mut(id) {
                if let BuildData::SolidPump(data) = &mut b.data {
                    data.valid_tiles = valid;
                    data.boost = 0.0; // TODO(attribute): heat/other attributes not ported.
                }
            }
            return;
        }

        let mut amount = 0.0;
        let mut liquid_drop = None;
        for tile in tiles {
            if block.can_pump(tile) {
                liquid_drop = tile.floor().liquid_drop.clone();
                amount += tile.floor().liquid_multiplier;
            }
        }
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Pump(data) = &mut b.data {
                data.amount = amount;
                data.liquid_drop = liquid_drop;
            }
        }
    }

    /// `PumpBuild.updateTile()`.
    pub fn update_pump(&mut self, id: BuildId) {
        let (efficiency, delta, liquid_capacity, pump_amount, consume_time, warmup_speed, drop) =
            match self.building(id) {
                Some(b) => {
                    let drop = match &b.data {
                        BuildData::Pump(data) => data.liquid_drop.clone(),
                        _ => None,
                    };
                    (
                        b.efficiency,
                        b.delta(),
                        b.block.liquid_capacity,
                        b.block.pump_amount,
                        b.block.consume_time,
                        b.block.warmup_speed,
                        drop,
                    )
                }
                None => return,
            };

        let mut warmup = 0.0;
        if efficiency > 0.0 {
            if let Some(liquid) = &drop {
                let current = self
                    .building(id)
                    .and_then(|b| b.liquids.as_ref().map(|l| l.get(liquid)))
                    .unwrap_or(0.0);
                let amount = self
                    .building(id)
                    .and_then(|b| match &b.data {
                        BuildData::Pump(d) => Some(d.amount),
                        _ => None,
                    })
                    .unwrap_or(0.0);
                let max_pump =
                    (liquid_capacity - current).min(amount * pump_amount * efficiency * delta);
                let mut do_consume = false;
                if let Some(b) = self.building_mut(id) {
                    if let Some(liquids) = &mut b.liquids {
                        liquids.add(liquid, max_pump);
                    }
                    if let BuildData::Pump(data) = &mut b.data {
                        data.cons_timer += delta;
                        if data.cons_timer >= consume_time {
                            do_consume = true;
                            data.cons_timer %= 1.0;
                        }
                        data.warmup = Mathf::approach_delta(
                            data.warmup,
                            if max_pump > 0.001 { 1.0 } else { 0.0 },
                            warmup_speed,
                        );
                        warmup = data.warmup;
                    }
                }
                if do_consume {
                    if let Some(b) = self.building_mut(id) {
                        b.consume();
                    }
                }
            }
        }
        if warmup == 0.0 {
            if let Some(b) = self.building_mut(id) {
                if let BuildData::Pump(data) = &mut b.data {
                    data.warmup = Mathf::approach_delta(data.warmup, 0.0, warmup_speed);
                }
            }
        }

        let warmup = self
            .building(id)
            .and_then(|b| match &b.data {
                BuildData::Pump(d) => Some(d.warmup),
                _ => None,
            })
            .unwrap_or(0.0);
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Pump(data) = &mut b.data {
                data.total_progress += warmup * Time::delta();
            }
        }

        if let Some(liquid) = drop {
            self.dump_liquid(id, &liquid, 2.0, -1);
        }
    }

    /// `SolidPumpBuild.onProximityUpdate()` extension (`validTiles`).
    pub fn solid_pump_on_proximity_update(&mut self, id: BuildId) {
        self.pump_on_proximity_update(id);
    }

    /// `SolidPumpBuild.updateTile()`.
    pub fn update_solid_pump(&mut self, id: BuildId) {
        let (efficiency, delta, liquid_capacity, pump_amount, result) = match self.building(id) {
            Some(b) => (
                b.efficiency,
                b.delta(),
                b.block.liquid_capacity,
                b.block.pump_amount,
                b.block.pump_result.clone(),
            ),
            None => return,
        };
        let Some(result) = result else {
            return;
        };

        let (fraction, current) = match self.building(id) {
            Some(b) => {
                let fraction = match &b.data {
                    BuildData::SolidPump(d) => (d.valid_tiles + d.boost).max(0.0),
                    _ => 0.0,
                };
                let current = b.liquids.as_ref().map(|l| l.get(&result)).unwrap_or(0.0);
                (fraction, current)
            }
            None => return,
        };

        if efficiency > 0.0 && current < liquid_capacity - 0.001 {
            let max_pump = (liquid_capacity - current)
                .min(pump_amount * delta * fraction * efficiency);
            if let Some(b) = self.building_mut(id) {
                if let Some(liquids) = &mut b.liquids {
                    liquids.add(&result, max_pump);
                }
                if let BuildData::SolidPump(data) = &mut b.data {
                    data.last_pump = if delta > 0.0 { max_pump / delta } else { 0.0 };
                    data.warmup = Mathf::lerp_delta(data.warmup, 1.0, 0.02);
                    data.pump_time += data.warmup * (efficiency * Time::delta());
                }
            }
        } else if let Some(b) = self.building_mut(id) {
            if let BuildData::SolidPump(data) = &mut b.data {
                data.warmup = Mathf::lerp_delta(data.warmup, 0.0, 0.02);
                data.last_pump = 0.0;
            }
        }

        self.dump_liquid(id, &result, 2.0, -1);
    }
}