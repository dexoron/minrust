//! Mirrors `mindustry.world.blocks.production.GenericCrafter`.

use arc::math::Mathf;
use arc::util::Time;

use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `GenericCrafterBuild` fields.
#[derive(Debug, Default)]
pub struct GenericCrafterData {
    pub progress: f32,
    pub total_progress: f32,
    pub warmup: f32,
    /// Fractional output accumulator, one slot per `outputItems` entry.
    pub output_accumulator: Vec<f32>,
}

/// Creates a `GenericCrafter` (`GenericCrafter(String)`).
pub fn generic_crafter(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_items = true;
    b.data_factory = |_| BuildData::GenericCrafter(GenericCrafterData::default());
    b
}

impl World {
    /// `GenericCrafterBuild.getProgressIncrease(float)`.
    pub fn crafter_get_progress_increase(&self, id: BuildId, base_time: f32) -> f32 {
        let Some(b) = self.building(id) else {
            return 0.0;
        };
        let base = b.get_progress_increase(base_time);
        if b.block.ignore_liquid_fullness {
            return base;
        }
        let Some(output_liquids) = &b.block.output_liquids else {
            return base;
        };
        let Some(liquids) = &b.liquids else {
            return base;
        };

        let mut scaling = 1.0f32;
        let mut max = 0.0f32;
        for output in output_liquids {
            let value =
                (b.block.liquid_capacity - liquids.get(&output.liquid)) / (output.amount as f32 * b.edelta());
            scaling = scaling.min(value);
            max = max.max(value);
        }
        base * if b.block.dump_extra_liquid { max.min(1.0) } else { scaling }
    }

    /// `GenericCrafterBuild.craft()`.
    fn crafter_craft(&mut self, id: BuildId) {
        let Some(outputs) = self.building(id).and_then(|b| b.block.output_items.clone()) else {
            if let Some(b) = self.building_mut(id) {
                if let BuildData::GenericCrafter(data) = &mut b.data {
                    data.progress %= 1.0;
                }
            }
            return;
        };

        if let Some(b) = self.building_mut(id) {
            b.consume();
        }

        // Compute the whole-number outputs first, updating the accumulators, so
        // the `offload` calls can borrow the world mutably afterwards.
        let mut amounts = vec![0i32; outputs.len()];
        if let Some(b) = self.building_mut(id) {
            if let BuildData::GenericCrafter(data) = &mut b.data {
                if data.output_accumulator.len() != outputs.len() {
                    data.output_accumulator = vec![0.0; outputs.len()];
                }
                for (i, output) in outputs.iter().enumerate() {
                    data.output_accumulator[i] += output.amount as f32;
                    let floored = Mathf::floor(data.output_accumulator[i]);
                    data.output_accumulator[i] -= floored as f32;
                    amounts[i] = floored;
                }
            }
        }

        for (i, output) in outputs.iter().enumerate() {
            for _ in 0..amounts[i] {
                self.offload(id, &output.item);
            }
        }

        if let Some(b) = self.building_mut(id) {
            if let BuildData::GenericCrafter(data) = &mut b.data {
                data.progress %= 1.0;
            }
        }
    }

    /// `GenericCrafterBuild.dumpOutputs()`.
    fn crafter_dump_outputs(&mut self, id: BuildId) {
        let (output_items, output_liquids, has_items, dump_time, time_scale, timer_dump, dirs) =
            match self.building(id) {
                Some(b) => (
                    b.block.output_items.clone(),
                    b.block.output_liquids.clone(),
                    b.block.has_items,
                    b.block.dump_time,
                    b.time_scale,
                    b.block.timer_dump,
                    b.block.liquid_output_directions.clone(),
                ),
                None => return,
            };

        if let (Some(outputs), true) = (output_items, has_items) {
            let ready = self
                .building_mut(id)
                .map(|b| b.timer.timer.get_at(timer_dump as usize, dump_time / time_scale))
                .unwrap_or(false);
            if ready {
                for output in outputs {
                    let amount = 1i32.max(Mathf::round(output.amount as f32));
                    for _ in 0..amount {
                        if !self.dump(id, Some(&output.item)) {
                            break;
                        }
                    }
                }
            }
        }

        if let Some(output_liquids) = output_liquids {
            for (i, output) in output_liquids.iter().enumerate() {
                let dir = dirs.get(i).copied().unwrap_or(-1);
                let liquid = output.liquid.clone();
                self.dump_liquid(id, &liquid, 2.0, dir);
            }
        }
    }

    /// `GenericCrafterBuild.updateTile()`.
    pub fn update_generic_crafter(&mut self, id: BuildId) {
        let (efficiency, craft_time, has_output_liquids, warmup_speed, liquid_capacity) =
            match self.building(id) {
                Some(b) => (
                    b.efficiency,
                    b.block.craft_time,
                    b.block.output_liquids.is_some(),
                    b.block.warmup_speed,
                    b.block.liquid_capacity,
                ),
                None => return,
            };

        let mut warmup = 0.0;
        if efficiency > 0.0 {
            let increase = self.crafter_get_progress_increase(id, craft_time);
            if let Some(b) = self.building_mut(id) {
                if let BuildData::GenericCrafter(data) = &mut b.data {
                    data.progress += increase;
                    data.warmup = Mathf::approach_delta(data.warmup, 1.0, warmup_speed);
                    warmup = data.warmup;
                }
            }

            if has_output_liquids {
                let inc = self.crafter_get_progress_increase(id, 1.0);
                let outputs = self
                    .building(id)
                    .and_then(|b| b.block.output_liquids.clone())
                    .unwrap_or_default();
                for output in outputs {
                    let current = self
                        .building(id)
                        .and_then(|b| b.liquids.as_ref().map(|l| l.get(&output.liquid)))
                        .unwrap_or(0.0);
                    let amount = (output.amount as f32 * inc).min(liquid_capacity - current);
                    if amount > 0.0 {
                        self.building_handle_liquid(id, id, &output.liquid, amount);
                    }
                }
            }
        } else if let Some(b) = self.building_mut(id) {
            if let BuildData::GenericCrafter(data) = &mut b.data {
                data.warmup = Mathf::approach_delta(data.warmup, 0.0, warmup_speed);
                warmup = data.warmup;
            }
        }

        let progress = if let Some(b) = self.building_mut(id) {
            if let BuildData::GenericCrafter(data) = &mut b.data {
                data.total_progress += warmup * Time::delta();
                data.progress
            } else {
                0.0
            }
        } else {
            0.0
        };

        if progress >= 1.0 {
            self.crafter_craft(id);
        }

        self.crafter_dump_outputs(id);
    }
}
