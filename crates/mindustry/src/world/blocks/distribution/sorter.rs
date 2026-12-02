//! Mirrors `mindustry.world.blocks.distribution.Sorter`.

use std::sync::Arc;

use arc::math::Mathf;

use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `SorterBuild` fields.
#[derive(Debug, Default)]
pub struct SorterData {
    pub sort_item: Option<Arc<Item>>,
}

/// Creates a `Sorter` block (`Sorter(String)`).
pub fn sorter(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = false;
    b.destructible = true;
    b.under_bullets = true;
    b.instant_transfer = true;
    b.unloadable = false;
    b.data_factory = |_| BuildData::Sorter(SorterData::default());
    b
}

/// Creates an inverted sorter (`inverted-sorter`).
pub fn inverted_sorter(name: impl Into<String>) -> Block {
    let mut b = sorter(name);
    b.invert = true;
    b
}

impl World {
    fn is_instant(&self, id: BuildId) -> bool {
        self.building(id).map(|b| b.block.instant_transfer).unwrap_or(false)
    }

    /// `SorterBuild.getTileTarget(Item, Building, boolean)`.
    ///
    /// Returns the target and, when `flip` is set and the ambiguous side was
    /// chosen, the direction bit to toggle.
    fn sorter_target(
        &self,
        id: BuildId,
        item: &Arc<Item>,
        source: BuildId,
        flip: bool,
    ) -> (Option<BuildId>, Option<i32>) {
        let dir = self.relative_between(source, id) as i32;
        if dir == -1 {
            return (None, None);
        }

        let (sort_item, invert, enabled, rotation) = match self.building(id) {
            Some(b) => {
                let BuildData::Sorter(data) = &b.data else {
                    return (None, None);
                };
                (data.sort_item.clone(), b.block.invert, b.enabled, b.rotation)
            }
            None => return (None, None),
        };

        let matches = sort_item
            .as_ref()
            .map(|s| Arc::ptr_eq(s, item))
            .unwrap_or(false);
        if (matches != invert) == enabled {
            if self.is_instant(source) && self.is_instant(self.build_at_rotation(id, dir).unwrap_or(id)) {
                return (None, None);
            }
            return (self.build_at_rotation(id, dir), None);
        }

        let a = self.build_at_rotation(id, Mathf::mod_i(dir - 1, 4));
        let b = self.build_at_rotation(id, Mathf::mod_i(dir + 1, 4));
        let source_instant = self.is_instant(source);

        let accepted = |other: Option<BuildId>| -> bool {
            match other {
                Some(o) => !(self.is_instant(o) && source_instant) && self.building_accept_item(o, id, item),
                None => false,
            }
        };
        let ac = accepted(a);
        let bc = accepted(b);

        if ac && !bc {
            return (a, None);
        }
        if bc && !ac {
            return (b, None);
        }
        if !bc {
            return (None, None);
        }

        let to = if rotation & (1 << dir) == 0 { a } else { b };
        let toggle = if flip { Some(dir) } else { None };
        (to, toggle)
    }

    /// `SorterBuild.acceptItem(Building, Item)`.
    pub fn sorter_accept(&self, id: BuildId, source: BuildId, item: &Arc<Item>) -> bool {
        let (to, _) = self.sorter_target(id, item, source, false);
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

    /// `SorterBuild.handleItem(Building, Item)`.
    pub fn sorter_handle(&mut self, id: BuildId, source: BuildId, item: &Arc<Item>) {
        let (to, toggle) = self.sorter_target(id, item, source, true);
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

    fn world() -> (World, Arc<Item>, Arc<Item>) {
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
        (w, items.copper.clone(), items.lead.clone())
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
    fn sorter_routes_the_selected_item_forward() {
        let (mut w, copper, lead) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(sorter("sorter")), team.clone(), 0);
        w.set_block(0, 1, sink("west", &copper), team.clone(), 0);
        w.set_block(2, 1, sink("east", &copper), team, 0);
        let id = w.build_id(1, 1).unwrap();
        let west = w.build_id(0, 1).unwrap();
        let east = w.build_id(2, 1).unwrap();

        // No sort item configured: everything goes backwards to the source?
        // Java sends non-matching items to the sides; with only one side
        // available it goes there. Configure copper to go straight.
        if let Some(b) = w.building_mut(id) {
            if let BuildData::Sorter(data) = &mut b.data {
                data.sort_item = Some(copper.clone());
            }
        }

        assert!(w.sorter_accept(id, west, &copper));
        w.sorter_handle(id, west, &copper);
        assert_eq!(w.building(east).unwrap().items.as_ref().unwrap().get(&copper), 1);

        // Non-matching items are routed to the sides; only `west` exists as a
        // side for a west source, so it is not a valid target for the reverse.
        let _ = lead;
    }
}