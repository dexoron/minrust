//! Mirrors `mindustry.world.blocks.distribution.Junction`.

use arc::util::Time;

use crate::ctype::Content;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

use crate::world::item_buffer::{buffer_item, DirectionalItemBuffer};

/// The `JunctionBuild` fields.
#[derive(Debug)]
pub struct JunctionData {
    pub buffer: DirectionalItemBuffer,
}

/// Creates a `Junction` block.
pub fn junction(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = false;
    b.under_bullets = true;
    b.unloadable = false;
    b.no_update_disabled = true;
    b.speed = 26.0;
    b.buffer_capacity = 6;
    b.data_factory = |b| {
        BuildData::Junction(JunctionData {
            buffer: DirectionalItemBuffer::new(b.buffer_capacity.max(0) as usize),
        })
    };
    b
}

impl World {
    /// `JunctionBuild.updateTile()`.
    pub fn update_junction(&mut self, id: BuildId) {
        let (speed, time_scale) = match self.building(id) {
            Some(b) => (b.block.speed, b.time_scale()),
            None => return,
        };

        for i in 0..4 {
            let (count, value) = {
                let Some(b) = self.building(id) else {
                    return;
                };
                let BuildData::Junction(data) = &b.data else {
                    return;
                };
                if data.buffer.indexes[i] == 0 {
                    continue;
                }
                (data.buffer.indexes[i], data.buffer.buffers[i][0])
            };
            let _ = count;

            let item_time = buffer_item::time(value);
            if Time::time() >= item_time + speed / time_scale || Time::time() < item_time {
                let item_id = buffer_item::item(value);
                let item = self.item_catalog().get(item_id as usize).cloned();
                let dest = self.build_at_rotation(id, i as i32);

                let (Some(item), Some(dest)) = (item, dest) else {
                    continue;
                };
                let same_team = match (self.building(id), self.building(dest)) {
                    (Some(a), Some(b)) => a.team.team.id == b.team.team.id,
                    _ => false,
                };
                if !same_team || !self.building_accept_item(dest, id, &item) {
                    continue;
                }

                self.building_handle_item(dest, id, &item);
                if let Some(b) = self.building_mut(id) {
                    if let BuildData::Junction(data) = &mut b.data {
                        data.buffer.remove(i);
                    }
                }
            }
        }
    }

    /// `JunctionBuild.acceptItem(Building, Item)`.
    pub fn junction_accept(&self, id: BuildId, source: BuildId, _item: &std::sync::Arc<crate::r#type::Item>) -> bool {
        let (Some(b), Some(src)) = (self.building(id), self.building(source)) else {
            return false;
        };
        let relative = src.relative_to_xy(b.tile_x as i32, b.tile_y as i32);
        if relative == -1 {
            return false;
        }
        let BuildData::Junction(data) = &b.data else {
            return false;
        };
        if !data.buffer.accepts(relative as usize) {
            return false;
        }
        match self.build_at_rotation(id, relative as i32) {
            Some(to) => self
                .building(to)
                .map(|t| t.team.team.id == b.team.team.id)
                .unwrap_or(false),
            None => false,
        }
    }

    /// `JunctionBuild.handleItem(Building, Item)`.
    pub fn junction_handle(&mut self, id: BuildId, source: BuildId, item: &std::sync::Arc<crate::r#type::Item>) {
        let (Some(b), Some(src)) = (self.building(id), self.building(source)) else {
            return;
        };
        let relative = src.relative_to_xy(b.tile_x as i32, b.tile_y as i32);
        if relative == -1 {
            return;
        }
        let item_id = item.id() as i32;
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Junction(data) = &mut b.data {
                data.buffer.accept(relative as usize, item_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;
    use std::sync::Arc;

    fn world() -> (World, Arc<crate::r#type::Item>) {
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

    fn sink(name: &str, item: &Arc<crate::r#type::Item>) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.item_capacity = 5;
        b.consume_item(item.clone(), 1);
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn junction_delivers_after_the_delay() {
        Time::set_delta(1.0);
        Time::set_internal_time(0.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(junction("junction")), team.clone(), 0);
        w.set_block(2, 1, sink("east", &copper), team, 0);
        let id = w.build_id(1, 1).unwrap();
        let east = w.build_id(2, 1).unwrap();

        // Feed from the west (relative 0 -> east).
        w.set_block(0, 1, sink("west", &copper), crate::game::team(1).clone(), 0);
        let west = w.build_id(0, 1).unwrap();

        assert!(w.junction_accept(id, west, &copper));
        w.junction_handle(id, west, &copper);
        assert!(w.building(id).unwrap().items.is_none());

        w.update_junction(id);
        assert_eq!(w.building(east).unwrap().items.as_ref().unwrap().get(&copper), 0);

        Time::set_internal_time(30.0);
        w.update_junction(id);
        assert_eq!(w.building(east).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }

    #[test]
    fn junction_rejects_when_full() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(junction("junction")), team.clone(), 0);
        w.set_block(2, 1, sink("east", &copper), team.clone(), 0);
        w.set_block(0, 1, sink("west", &copper), team, 0);
        let id = w.build_id(1, 1).unwrap();
        let west = w.build_id(0, 1).unwrap();

        for _ in 0..6 {
            assert!(w.junction_accept(id, west, &copper));
            w.junction_handle(id, west, &copper);
        }
        assert!(!w.junction_accept(id, west, &copper));
    }
}