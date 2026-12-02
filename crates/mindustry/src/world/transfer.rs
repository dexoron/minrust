//! Item/liquid movement helpers from `BuildingComp` that need the world
//! (`dump`, `offload`, `moveLiquid`, ...).
//!
//! Java reaches `Vars.world` and its neighbors directly; here the operations
//! live on [`World`] and take a [`BuildId`]. Neighbor interaction goes through
//! the [`World::building_accept_item`]/[`World::building_handle_item`]
//! dispatch so block overrides are honoured.

use std::sync::Arc;

use crate::r#type::{Item, Liquid};

use super::building::BuildId;
use super::world::World;

impl World {
    /// `BuildingComp.dump(Item)`; `None` dumps any item.
    pub fn dump(&mut self, id: BuildId, todump: Option<&Arc<Item>>) -> bool {
        let (has_items, total, proximity) = match self.building(id) {
            Some(b) => (
                b.block.has_items,
                b.items.as_ref().map(|i| i.total()).unwrap_or(0),
                b.proximity.clone(),
            ),
            None => return false,
        };
        if !has_items || total == 0 || proximity.is_empty() {
            return false;
        }
        if let Some(item) = todump {
            if !self
                .building(id)
                .and_then(|b| b.items.as_ref().map(|i| i.has(item)))
                .unwrap_or(false)
            {
                return false;
            }
        }

        let catalog = self.item_catalog.clone();
        let dump = self.building(id).map(|b| b.cdump).unwrap_or(0);
        let prox = proximity.len();

        for i in 0..prox {
            let other_id = proximity[(i + dump) % prox];
            if other_id == id {
                if let Some(b) = self.building_mut(id) {
                    b.increment_dump(prox);
                }
                continue;
            }

            let candidates: Vec<Arc<Item>> = match todump {
                Some(item) => vec![item.clone()],
                None => catalog
                    .iter()
                    .filter(|item| {
                        self.building(id)
                            .and_then(|b| b.items.as_ref().map(|i| i.has(item)))
                            .unwrap_or(false)
                    })
                    .cloned()
                    .collect(),
            };

            for item in candidates {
                if self.building_accept_item(other_id, id, &item) {
                    self.building_handle_item(other_id, id, &item);
                    if let Some(b) = self.building_mut(id) {
                        if let Some(items) = &mut b.items {
                            items.remove(&item, 1);
                        }
                        b.increment_dump(prox);
                    }
                    return true;
                }
            }

            if let Some(b) = self.building_mut(id) {
                b.increment_dump(prox);
            }
        }
        false
    }

    /// `BuildingComp.dump()`.
    pub fn dump_any(&mut self, id: BuildId) -> bool {
        self.dump(id, None)
    }

    /// `BuildingComp.dumpAccumulate(Item)`.
    pub fn dump_accumulate(&mut self, id: BuildId, item: Option<&Arc<Item>>) -> bool {
        let mut result = false;
        let delta = self.building(id).map(|b| b.delta()).unwrap_or(0.0);
        let mut accum = self.building(id).map(|b| b.dump_accum).unwrap_or(0.0) + delta;
        while accum >= 1.0 {
            result |= self.dump(id, item);
            accum -= 1.0;
        }
        if let Some(b) = self.building_mut(id) {
            b.dump_accum = accum;
        }
        result
    }

    /// `BuildingComp.offload(Item)`.
    pub fn offload(&mut self, id: BuildId, item: &Arc<Item>) {
        // `produced(item, 1)` — campaign/production tracking is not ported.
        let proximity = match self.building(id) {
            Some(b) => b.proximity.clone(),
            None => return,
        };
        let dump = self.building(id).map(|b| b.cdump).unwrap_or(0);
        let prox = proximity.len();

        for i in 0..prox {
            let other_id = proximity[(i + dump) % prox];
            if other_id == id {
                if let Some(b) = self.building_mut(id) {
                    b.increment_dump(prox);
                }
                continue;
            }
            if self.building_accept_item(other_id, id, item) {
                self.building_handle_item(other_id, id, item);
                return;
            }
            if let Some(b) = self.building_mut(id) {
                b.increment_dump(prox);
            }
        }

        // Fall back to storing the item locally (`handleItem(self(), item)`).
        if let Some(b) = self.building_mut(id) {
            if let Some(items) = &mut b.items {
                items.add(item, 1);
            }
        }
    }

    /// `BuildingComp.moveForward(Item)`.
    pub fn move_forward(&mut self, id: BuildId, item: &Arc<Item>) -> bool {
        let Some(other_id) = self.build_side(id, 0) else {
            return false;
        };
        let same_team = match (self.building(id), self.building(other_id)) {
            (Some(a), Some(b)) => a.team.team.id == b.team.team.id,
            _ => false,
        };
        if !same_team || !self.building_accept_item(other_id, id, item) {
            return false;
        }
        self.building_handle_item(other_id, id, item);
        true
    }

    /// `BuildingComp.put(Item)` — does not change the source inventory.
    pub fn put(&mut self, id: BuildId, item: &Arc<Item>) -> bool {
        let proximity = match self.building(id) {
            Some(b) => b.proximity.clone(),
            None => return false,
        };
        let dump = self.building(id).map(|b| b.cdump).unwrap_or(0);
        let prox = proximity.len();

        for i in 0..prox {
            let other_id = proximity[(i + dump) % prox];
            if other_id == id {
                if let Some(b) = self.building_mut(id) {
                    b.increment_dump(prox);
                }
                continue;
            }
            if self.building_accept_item(other_id, id, item) {
                self.building_handle_item(other_id, id, item);
                return true;
            }
            if let Some(b) = self.building_mut(id) {
                b.increment_dump(prox);
            }
        }
        false
    }

    /// `BuildingComp.dumpLiquid(Liquid, float, int)`.
    pub fn dump_liquid(
        &mut self,
        id: BuildId,
        liquid: &Arc<Liquid>,
        scaling: f32,
        output_dir: i32,
    ) {
        let (current, proximity, rotation, source_capacity) = match self.building(id) {
            Some(b) => (
                b.liquids.as_ref().map(|l| l.get(liquid)).unwrap_or(0.0),
                b.proximity.clone(),
                b.rotation,
                b.block.liquid_capacity,
            ),
            None => return,
        };
        if current <= 0.0001 {
            return;
        }

        let dump = self.building(id).map(|b| b.cdump).unwrap_or(0);
        let prox = proximity.len();

        for i in 0..prox {
            if let Some(b) = self.building_mut(id) {
                b.increment_dump(prox);
            }
            let other_id = proximity[(i + dump) % prox];

            let relative = match (self.building(id), self.building(other_id)) {
                (Some(a), Some(o)) => a.relative_to_building(o) as i32,
                _ => -1,
            };
            if output_dir != -1 && (output_dir + rotation) % 4 != relative {
                continue;
            }
            let other_id = self.building_liquid_destination(other_id, id, liquid);

            let item_amount = self
                .building(id)
                .and_then(|b| b.liquids.as_ref().map(|l| l.get(liquid)))
                .unwrap_or(0.0);
            let (has_liquids, other_capacity, other_amount) = match self.building(other_id) {
                Some(o) => (
                    o.block.has_liquids,
                    o.block.liquid_capacity,
                    o.liquids.as_ref().map(|l| l.get(liquid)).unwrap_or(0.0),
                ),
                None => continue,
            };
            if !has_liquids {
                continue;
            }

            let ofract = other_amount / other_capacity;
            let fract = item_amount / source_capacity;
            if ofract < fract {
                self.transfer_liquid(
                    id,
                    other_id,
                    (fract - ofract) * source_capacity / scaling,
                    liquid,
                );
            }
        }
    }

    /// `BuildingComp.transferLiquid(Building, float, Liquid)`.
    pub fn transfer_liquid(&mut self, id: BuildId, next: BuildId, amount: f32, liquid: &Arc<Liquid>) {
        let (flow, accepted) = {
            let Some(next_b) = self.building(next) else {
                return;
            };
            let flow = (next_b.block.liquid_capacity
                - next_b.liquids.as_ref().map(|l| l.get(liquid)).unwrap_or(0.0))
            .min(amount);
            (flow, self.building_accept_liquid(next, id, liquid))
        };
        if !accepted || flow <= 0.0 {
            return;
        }
        self.building_handle_liquid(next, id, liquid, flow);
        if let Some(b) = self.building_mut(id) {
            if let Some(liquids) = &mut b.liquids {
                liquids.remove(liquid, flow);
            }
        }
    }

    /// `BuildingComp.moveLiquid(Building, Liquid)`.
    pub fn move_liquid(&mut self, id: BuildId, next: BuildId, liquid: &Arc<Liquid>) -> f32 {
        let next = self.building_liquid_destination(next, id, liquid);
        if next == id {
            return 0.0;
        }
        let (same_team, next_has_liquids, own, block_capacity, block_pressure) =
            match (self.building(id), self.building(next)) {
                (Some(a), Some(b)) => (
                    a.team.team.id == b.team.team.id,
                    b.block.has_liquids,
                    a.liquids.as_ref().map(|l| l.get(liquid)).unwrap_or(0.0),
                    a.block.liquid_capacity,
                    a.block.liquid_pressure,
                ),
                _ => return 0.0,
            };
        if !same_team || !next_has_liquids || own <= 0.0 {
            return 0.0;
        }

        let (other_amount, other_capacity) = {
            let o = self.building(next).unwrap();
            (
                o.liquids.as_ref().map(|l| l.get(liquid)).unwrap_or(0.0),
                o.block.liquid_capacity,
            )
        };
        let ofract = other_amount / other_capacity;
        let fract = own / block_capacity * block_pressure;
        let mut flow = arc::math::Mathf::clamp_f(fract - ofract, 0.0, 1.0) * block_capacity;
        flow = flow.min(own);
        flow = flow.min(other_capacity - other_amount);

        if flow > 0.0 && ofract <= fract && self.building_accept_liquid(next, id, liquid) {
            self.building_handle_liquid(next, id, liquid, flow);
            if let Some(b) = self.building_mut(id) {
                if let Some(liquids) = &mut b.liquids {
                    liquids.remove(liquid, flow);
                }
            }
            return flow;
        }
        0.0
    }

    /// `BuildingComp.moveLiquidForward(boolean, Liquid)`.
    pub fn move_liquid_forward(&mut self, id: BuildId, _leaks: bool, liquid: &Arc<Liquid>) -> f32 {
        match self.build_side(id, 0) {
            Some(next) => self.move_liquid(id, next, liquid),
            None => 0.0,
        }
    }

    /// `BuildingComp.getLiquidDestination(Building, Liquid)` across the arena.
    pub fn liquid_destination(&self, id: BuildId, liquid: &Arc<Liquid>) -> BuildId {
        match self.building(id) {
            Some(b) => b.get_liquid_destination(b, liquid),
            None => id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{Content, ContentLoader};
    use crate::world::{Block, World};

    fn world() -> World {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks =
            crate::content::blocks::Blocks::load(&mut loader, &items, &liquids);
        let mut w = World::new(6, 6, blocks.air_floor());
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        w
    }

    fn sink(name: &str, item: &Arc<Item>) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.item_capacity = 5;
        b.consume_item(item.clone(), 1);
        b.init_block();
        Arc::new(b)
    }

    fn source(name: &str) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.item_capacity = 5;
        b.has_items = true;
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn dump_moves_an_item_into_a_neighbor() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        let copper = w.item_catalog()[0].clone();
        w.set_block(1, 1, source("src"), team.clone(), 0);
        w.set_block(2, 1, sink("dst", &copper), team, 0);
        let src = w.build_id(1, 1).unwrap();
        let dst = w.build_id(2, 1).unwrap();

        w.building_mut(src).unwrap().items.as_mut().unwrap().add(&copper, 2);
        assert!(w.dump_any(src));
        assert_eq!(w.building(src).unwrap().items.as_ref().unwrap().get(&copper), 1);
        assert_eq!(w.building(dst).unwrap().items.as_ref().unwrap().get(&copper), 1);

        // With a single neighbor `cdump` wraps back to 0.
        assert_eq!(w.building(src).unwrap().cdump, 0);
    }

    #[test]
    fn dump_respects_item_filters() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        let copper = w.item_catalog()[0].clone();
        let lead = w.item_catalog()[1].clone();
        w.set_block(1, 1, source("src"), team.clone(), 0);
        w.set_block(2, 1, sink("dst", &copper), team, 0);
        let src = w.build_id(1, 1).unwrap();

        w.building_mut(src).unwrap().items.as_mut().unwrap().add(&lead, 1);
        assert!(!w.dump_any(src));
        assert_eq!(w.building(src).unwrap().items.as_ref().unwrap().get(&lead), 1);
    }

    #[test]
    fn offload_falls_back_to_local_storage() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        let copper = w.item_catalog()[0].clone();
        w.set_block(1, 1, source("src"), team, 0);
        let src = w.build_id(1, 1).unwrap();

        w.offload(src, &copper);
        assert_eq!(w.building(src).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }

    #[test]
    fn liquid_transfer_respects_capacity_and_fraction() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        let water = w.liquid_catalog()[0].clone();

        let mut a = Block::new("tank-a");
        a.update = true;
        a.has_liquids = true;
        a.liquid_capacity = 10.0;
        a.set_liquid_filter(water.id() as usize);
        a.init_block();

        let mut b = Block::new("tank-b");
        b.update = true;
        b.has_liquids = true;
        b.liquid_capacity = 10.0;
        b.set_liquid_filter(water.id() as usize);
        b.init_block();

        w.set_block(1, 1, Arc::new(a), team.clone(), 0);
        w.set_block(2, 1, Arc::new(b), team, 0);
        let ta = w.build_id(1, 1).unwrap();
        let tb = w.build_id(2, 1).unwrap();

        w.building_mut(ta).unwrap().liquids.as_mut().unwrap().add(&water, 5.0);
        let moved = w.move_liquid(ta, tb, &water);
        assert!(moved > 0.0);
        assert_eq!(w.building(tb).unwrap().liquids.as_ref().unwrap().get(&water), moved);
        assert!(
            (w.building(ta).unwrap().liquids.as_ref().unwrap().get(&water) - (5.0 - moved)).abs()
                < 1e-6
        );
    }
}