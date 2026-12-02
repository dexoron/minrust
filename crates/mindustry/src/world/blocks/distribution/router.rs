//! Mirrors `mindustry.world.blocks.distribution.Router`.

use std::sync::Arc;

use arc::math::Mathf;

use crate::ctype::Content;
use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `RouterBuild` fields.
#[derive(Debug, Default)]
pub struct RouterData {
    /// Cyclic target offset per item id.
    pub cycles: Vec<u8>,
    pub last_item: Option<Arc<Item>>,
    pub last_input: Option<BuildId>,
    pub time: f32,
}

/// Creates a `Router` block (`Router(String)`).
pub fn router(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.solid = false;
    b.under_bullets = true;
    b.update = true;
    b.has_items = true;
    b.item_capacity = 1;
    b.unloadable = false;
    b.no_update_disabled = true;
    b.speed = 8.0;
    b.data_factory = |_| BuildData::Router(RouterData::default());
    b
}

impl World {
    /// `RouterBuild.updateTile()`.
    pub fn update_router(&mut self, id: BuildId) {
        let last_item = {
            let Some(b) = self.building_mut(id) else {
                return;
            };
            let BuildData::Router(data) = &mut b.data else {
                return;
            };

            if data.last_item.is_none() {
                if let Some(first) = b.items.as_ref().and_then(|items| items.first()) {
                    data.last_item = Some(first.clone());
                }
            }
            data.last_item.clone()
        };

        let Some(item) = last_item else {
            return;
        };

        let (delta, speed) = match self.building(id) {
            Some(b) => (b.delta(), b.block.speed),
            None => return,
        };

        let time = {
            let Some(b) = self.building_mut(id) else {
                return;
            };
            let BuildData::Router(data) = &mut b.data else {
                return;
            };
            data.time += 1.0 / speed * delta;
            data.time
        };

        let target = self.router_target(id, &item, false);
        let Some(target) = target else {
            return;
        };

        let instant = self
            .building(target)
            .map(|t| t.block.instant_transfer || matches!(t.data, BuildData::Router(_)))
            .unwrap_or(false);

        if time >= 1.0 || !instant {
            self.router_target(id, &item, true);
            self.building_handle_item(target, id, &item);
            if let Some(b) = self.building_mut(id) {
                if let Some(items) = &mut b.items {
                    items.remove(&item, 1);
                }
                if let BuildData::Router(data) = &mut b.data {
                    data.last_item = None;
                }
            }
        }
    }

    /// `RouterBuild.getTileTarget(Item, Tile, boolean)`.
    pub fn router_target(&mut self, id: BuildId, item: &Arc<Item>, set: bool) -> Option<BuildId> {
        let (proximity, from) = match self.building(id) {
            Some(b) => (
                b.proximity.clone(),
                match &b.data {
                    BuildData::Router(d) => d.last_input,
                    _ => None,
                },
            ),
            None => return None,
        };
        if proximity.is_empty() {
            return None;
        }

        let item_id = item.id() as usize;
        let mut counter = match self.building(id).map(|b| &b.data) {
            Some(BuildData::Router(d)) => d.cycles.get(item_id).copied().unwrap_or(0) as usize,
            _ => 0,
        };

        for i in 0..proximity.len() {
            let other = proximity[(i + counter) % proximity.len()];

            if set {
                counter = (counter + 1) % proximity.len();
                if let Some(b) = self.building_mut(id) {
                    if let BuildData::Router(d) = &mut b.data {
                        if d.cycles.len() <= item_id {
                            d.cycles.resize(item_id + 1, 0);
                        }
                        d.cycles[item_id] = counter as u8;
                    }
                }
            }

            // Skip the block the item came from when it is an overflow gate.
            if from == Some(other)
                && self
                    .building(other)
                    .map(|b| b.block.overflow_gate)
                    .unwrap_or(false)
            {
                continue;
            }

            if self.building_accept_item(other, id, item) {
                return Some(other);
            }
        }
        None
    }

    /// `RouterBuild.acceptItem(Building, Item)` override.
    pub fn router_accept(&self, id: BuildId, source: BuildId, _item: &Arc<Item>) -> bool {
        let (Some(t), Some(s)) = (self.building(id), self.building(source)) else {
            return false;
        };
        let BuildData::Router(data) = &t.data else {
            return false;
        };
        t.team.team.id == s.team.team.id
            && data.last_item.is_none()
            && t.items.as_ref().map(|i| i.total() == 0).unwrap_or(true)
    }

    /// `RouterBuild.handleItem(Building, Item)` override.
    pub fn router_handle(&mut self, id: BuildId, source: BuildId, item: &Arc<Item>) {
        if let Some(b) = self.building_mut(id) {
            if let Some(items) = &mut b.items {
                items.add(item, 1);
            }
            if let BuildData::Router(data) = &mut b.data {
                data.last_item = Some(item.clone());
                data.time = 0.0;
                data.last_input = Some(source);
            }
        }
    }

    /// `RouterBuild.removeStack(Item, int)` override.
    pub fn router_remove_stack(&mut self, id: BuildId, item: &Arc<Item>, amount: i32) -> i32 {
        let removed = match self.building_mut(id) {
            Some(b) => b.remove_stack(item, amount),
            None => 0,
        };
        if removed != 0 {
            if let Some(b) = self.building_mut(id) {
                if let BuildData::Router(d) = &mut b.data {
                    if d.last_item.as_ref().map(|i| Arc::ptr_eq(i, item)).unwrap_or(false) {
                        d.last_item = None;
                    }
                }
            }
        }
        removed
    }
}

/// `Mathf.mod` for the item-id rotation bookkeeping (kept for parity).
pub fn cycle_mod(value: u8, len: usize) -> u8 {
    Mathf::mod_i(value as i32, len as i32) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;
    use arc::util::Time;

    fn world() -> (World, Arc<Item>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = crate::content::status_effects::StatusEffects::load(&mut loader);
        let liquids = crate::content::liquids::Liquids::load(&mut loader, &status);
        let blocks =
            crate::content::blocks::Blocks::load(&mut loader, &items, &liquids);
        let mut w = World::new(5, 5, blocks.air_floor());
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(Vec::new()),
        );
        (w, items.copper.clone())
    }

    #[test]
    fn router_forwards_after_its_delay() {
        Time::set_delta(1.0);
        Time::set_internal_time(0.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(router("router-a")), team.clone(), 0);
        w.set_block(2, 1, Arc::new(router("router-b")), team, 0);
        let id = w.build_id(1, 1).unwrap();
        let dst = w.build_id(2, 1).unwrap();

        w.building_handle_item(id, id, &copper);
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&copper), 1);

        // Target is another router, so the 1/speed delay applies.
        for _ in 0..7 {
            w.update_router(id);
        }
        assert_eq!(w.building(dst).unwrap().items.as_ref().unwrap().total(), 0);
        w.update_router(id);
        assert_eq!(w.building(dst).unwrap().items.as_ref().unwrap().get(&copper), 1);
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().total(), 0);
    }

    #[test]
    fn router_rejects_items_while_busy() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(router("router")), team, 0);
        let id = w.build_id(1, 1).unwrap();

        w.building_handle_item(id, id, &copper);
        // A second item is rejected while `lastItem` is set.
        assert!(!w.building_accept_item(id, id, &copper));
    }
}