//! Mirrors `mindustry.world.blocks.production.Drill`.

use std::collections::HashMap;
use std::sync::Arc;

use arc::math::Mathf;
use arc::util::Time;

use crate::ctype::Content;
use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `DrillBuild` fields.
#[derive(Debug, Default)]
pub struct DrillData {
    pub progress: f32,
    pub warmup: f32,
    pub time_drilled: f32,
    pub last_drill_speed: f32,
    pub dominant_items: i32,
    pub dominant_item: Option<Arc<Item>>,
}

/// Creates a `Drill` (`Drill(String)`).
pub fn drill(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_liquids = true;
    b.has_items = true;
    b.item_capacity = 10;
    b.data_factory = |_| BuildData::Drill(DrillData::default());
    b
}

impl Block {
    /// `Drill.getDrillTime(Item)`.
    pub fn get_drill_time(&self, item: &Arc<Item>) -> f32 {
        let mult = self
            .drill_multipliers
            .iter()
            .find(|(i, _)| Arc::ptr_eq(i, item))
            .map(|(_, m)| *m)
            .unwrap_or(1.0);
        if mult == 0.0 {
            return f32::INFINITY;
        }
        (self.drill_time + self.hardness_drill_multiplier * item.hardness as f32) / mult
    }

    /// `Drill.canMine(Tile)`.
    pub fn can_mine(&self, tile: &crate::world::Tile) -> bool {
        if tile.block().is_static() {
            return false;
        }
        match tile.drop() {
            Some(drops) => {
                drops.hardness <= self.tier
                    && self
                        .blocked_item
                        .as_ref()
                        .map(|b| !Arc::ptr_eq(b, &drops))
                        .unwrap_or(true)
            }
            None => false,
        }
    }
}

impl World {
    /// `DrillBuild.countOre(Tile)` — returns the dominant item and its count.
    pub fn drill_count_ore(&self, id: BuildId) -> (Option<Arc<Item>>, i32) {
        let Some(b) = self.building(id) else {
            return (None, 0);
        };
        let block = b.block.clone();
        let tiles = self.linked_tiles(b.tile_x as i32, b.tile_y as i32, &block);

        let mut counts: HashMap<i32, (Arc<Item>, i32)> = HashMap::new();
        for tile in tiles {
            if !block.can_mine(tile) {
                continue;
            }
            if let Some(item) = tile.drop() {
                counts
                    .entry(item.id() as i32)
                    .and_modify(|e| e.1 += 1)
                    .or_insert((item, 1));
            }
        }

        // Java sorts ascending by (lowPriority, amount, id) and takes `peek()`
        // (the last element), so the dominant item has the largest amount,
        // then the largest id, preferring non-low-priority items.
        let mut items: Vec<(Arc<Item>, i32)> = counts.into_values().collect();
        items.sort_by(|(a, ac), (b, bc)| {
            let by_priority = (a.low_priority as i32).cmp(&(b.low_priority as i32));
            by_priority
                .then_with(|| ac.cmp(bc))
                .then_with(|| a.id().cmp(&b.id()))
        });
        match items.last() {
            Some((item, count)) => (Some(item.clone()), *count),
            None => (None, 0),
        }
    }

    /// `DrillBuild.onProximityUpdate()`.
    pub fn drill_on_proximity_update(&mut self, id: BuildId) {
        let (item, count) = self.drill_count_ore(id);
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Drill(data) = &mut b.data {
                data.dominant_item = item;
                data.dominant_items = count;
            }
        }
    }

    /// `DrillBuild.updateTile()`.
    pub fn update_drill(&mut self, id: BuildId) {
        let (dump_time, time_scale, timer_dump) = match self.building(id) {
            Some(b) => (b.block.dump_time, b.time_scale, b.block.timer_dump),
            None => return,
        };
        let ready = self
            .building_mut(id)
            .map(|b| b.timer.timer.get_at(timer_dump as usize, dump_time / time_scale))
            .unwrap_or(false);
        if ready {
            let dump_item = self.building(id).and_then(|b| match &b.data {
                BuildData::Drill(d) => d.dominant_item.clone(),
                _ => None,
            });
            let dump_item = dump_item.filter(|item| {
                self.building(id)
                    .and_then(|b| b.items.as_ref().map(|i| i.has(item)))
                    .unwrap_or(false)
            });
            self.dump(id, dump_item.as_ref());
        }

        let (dominant_item, dominant_items, item_capacity) = match self.building(id) {
            Some(b) => match &b.data {
                BuildData::Drill(d) => (
                    d.dominant_item.clone(),
                    d.dominant_items,
                    b.block.item_capacity,
                ),
                _ => return,
            },
            None => return,
        };
        let Some(dominant_item) = dominant_item else {
            return;
        };

        let delay = match self.building(id) {
            Some(b) => b.block.get_drill_time(&dominant_item),
            None => return,
        };

        let (total, efficiency, optional_efficiency, liquid_boost, warmup_speed) =
            match self.building(id) {
                Some(b) => (
                    b.items.as_ref().map(|i| i.total()).unwrap_or(0),
                    b.efficiency,
                    b.optional_efficiency,
                    b.block.liquid_boost_intensity,
                    b.block.warmup_speed,
                ),
                None => return,
            };

        if total < item_capacity && dominant_items > 0 && efficiency > 0.0 {
            let speed = Mathf::lerp(1.0, liquid_boost, optional_efficiency) * efficiency;
            if let Some(b) = self.building_mut(id) {
                if let BuildData::Drill(data) = &mut b.data {
                    data.last_drill_speed = (speed * dominant_items as f32 * data.warmup) / delay;
                    data.warmup = Mathf::approach_delta(data.warmup, speed, warmup_speed);
                    data.progress +=
                        Time::delta() * dominant_items as f32 * speed * data.warmup;
                    data.time_drilled += data.warmup * Time::delta();
                }
            }
        } else {
            if let Some(b) = self.building_mut(id) {
                if let BuildData::Drill(data) = &mut b.data {
                    data.last_drill_speed = 0.0;
                    data.warmup = Mathf::approach_delta(data.warmup, 0.0, warmup_speed);
                }
            }
            return;
        }

        let progress = self
            .building(id)
            .and_then(|b| match &b.data {
                BuildData::Drill(d) => Some(d.progress),
                _ => None,
            })
            .unwrap_or(0.0);
        let total = self
            .building(id)
            .and_then(|b| b.items.as_ref().map(|i| i.total()))
            .unwrap_or(0);

        if dominant_items > 0 && progress >= delay && total < item_capacity {
            let amount = (progress / delay) as i32;
            for _ in 0..amount {
                self.offload(id, &dominant_item);
            }
            if let Some(b) = self.building_mut(id) {
                if let BuildData::Drill(data) = &mut b.data {
                    data.progress %= delay;
                }
            }
        }
    }
}