//! Mirrors `mindustry.world.blocks.distribution.OverflowGate`.

use std::sync::Arc;

use arc::math::Mathf;

use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::edges;
use crate::world::{Block, World};

/// The `OverflowGateBuild` has no extra fields; this variant only marks the
/// block family for dispatch.
#[derive(Debug, Default)]
pub struct OverflowGateData;

/// Creates an `OverflowGate` block.
pub fn overflow_gate(name: impl Into<String>, invert: bool) -> Block {
    let mut b = Block::new(name);
    b.has_items = false;
    b.under_bullets = true;
    b.update = false;
    b.destructible = true;
    b.instant_transfer = true;
    b.unloadable = false;
    b.can_overdrive = false;
    b.item_capacity = 0;
    b.overflow_gate = true;
    b.invert = invert;
    b.data_factory = |_| BuildData::OverflowGate(OverflowGateData);
    b
}

impl World {
    /// `Building.relativeToEdge(Tile other)` — direction from `id` to `other`'s
    /// facing edge.
    pub fn facing_dir(&self, id: BuildId, other: BuildId) -> i8 {
        let (Some(t), Some(o)) = (self.building(id), self.building(other)) else {
            return -1;
        };
        let (fx, fy) = edges::facing_edge_xy(
            o.block.size,
            o.block.is_multiblock(),
            o.tile_x as i32,
            o.tile_y as i32,
            t.tile_x as i32,
            t.tile_y as i32,
        );
        t.relative_to_xy(fx, fy)
    }

    fn overflow_target(
        &self,
        id: BuildId,
        item: &Arc<Item>,
        src: BuildId,
        flip: bool,
    ) -> (Option<BuildId>, Option<i32>) {
        let from = self.facing_dir(id, src) as i32;
        if from == -1 {
            return (None, None);
        }

        let (team, invert, enabled, rotation) = match self.building(id) {
            Some(b) => (b.team.team.id, b.block.invert, b.enabled, b.rotation),
            None => return (None, None),
        };

        let mut to = self.build_at_rotation(id, Mathf::mod_i(from + 2, 4));
        let from_inst = self.building(src).map(|s| s.block.instant_transfer).unwrap_or(false);
        let can_forward = to
            .map(|t| {
                self.building(t)
                    .map(|b| {
                        b.team.team.id == team
                            && !(from_inst && b.block.instant_transfer)
                            && self.building_accept_item(t, id, item)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        let inv = invert == enabled;

        if !can_forward || inv {
            let a = self.build_at_rotation(id, Mathf::mod_i(from - 1, 4));
            let b = self.build_at_rotation(id, Mathf::mod_i(from + 1, 4));
            let accept = |other: Option<BuildId>| -> bool {
                match other {
                    Some(o) => self
                        .building(o)
                        .map(|ob| {
                            ob.team.team.id == team
                                && !(from_inst && ob.block.instant_transfer)
                                && self.building_accept_item(o, id, item)
                        })
                        .unwrap_or(false),
                    None => false,
                }
            };
            let ac = accept(a);
            let bc = accept(b);

            if !ac && !bc {
                return (if inv && can_forward { to } else { None }, None);
            }
            if ac && !bc {
                to = a;
            } else if bc && !ac {
                to = b;
            } else {
                to = if rotation & (1 << from) == 0 { a } else { b };
                let toggle = if flip { Some(from) } else { None };
                return (to, toggle);
            }
            return (to, None);
        }

        (to, None)
    }

    /// `OverflowGateBuild.acceptItem(Building, Item)`.
    pub fn overflow_accept(&self, id: BuildId, source: BuildId, item: &Arc<Item>) -> bool {
        let (to, _) = self.overflow_target(id, item, source, false);
        let Some(to) = to else {
            return false;
        };
        let team = self.building(id).map(|b| b.team.team.id);
        self.building_accept_item(to, id, item)
            && match (team, self.building(to)) {
                (Some(t), Some(o)) => o.team.team.id == t,
                _ => false,
            }
    }

    /// `OverflowGateBuild.handleItem(Building, Item)`.
    pub fn overflow_handle(&mut self, id: BuildId, source: BuildId, item: &Arc<Item>) {
        let (to, toggle) = self.overflow_target(id, item, source, true);
        if let Some(dir) = toggle {
            if let Some(b) = self.building_mut(id) {
                b.rotation ^= 1 << dir;
            }
        }
        if let Some(to) = to {
            self.building_handle_item(to, id, item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;

    fn world() -> (World, Arc<Item>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = crate::content::status_effects::StatusEffects::load(&mut loader);
        let liquids = crate::content::liquids::Liquids::load(&mut loader, &status);
        let blocks =
            crate::content::blocks::Blocks::load(&mut loader, &items, &liquids);
        let mut w = World::new(6, 6, blocks.air_floor());
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(Vec::new()),
        );
        (w, items.copper.clone())
    }

    fn sink(name: &str, item: &Arc<Item>) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.item_capacity = 5;
        b.consume_item(item.clone(), 1);
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn gate_forwards_straight_through_when_possible() {
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(overflow_gate("gate", false)), team.clone(), 0);
        w.set_block(0, 1, sink("west", &copper), team.clone(), 0);
        w.set_block(2, 1, sink("east", &copper), team, 0);
        let id = w.build_id(1, 1).unwrap();
        let west = w.build_id(0, 1).unwrap();
        let east = w.build_id(2, 1).unwrap();

        assert!(w.overflow_accept(id, west, &copper));
        w.overflow_handle(id, west, &copper);
        assert_eq!(w.building(east).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }

    #[test]
    fn gate_inverted_prefers_sides() {
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(overflow_gate("gate", true)), team.clone(), 0);
        w.set_block(0, 1, sink("west", &copper), team.clone(), 0);
        w.set_block(2, 1, sink("east", &copper), team.clone(), 0);
        w.set_block(1, 2, sink("south", &copper), team, 0);
        let _ = (w.build_id(0, 1).unwrap(), w.build_id(2, 1).unwrap());
        let id = w.build_id(1, 1).unwrap();
        let west = w.build_id(0, 1).unwrap();
        let south = w.build_id(1, 2).unwrap();

        // With an inverted gate the straight target is avoided when a side is
        // available (south is one of the sides for a west source).
        assert!(w.overflow_accept(id, west, &copper));
        w.overflow_handle(id, west, &copper);
        assert_eq!(w.building(south).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }
}