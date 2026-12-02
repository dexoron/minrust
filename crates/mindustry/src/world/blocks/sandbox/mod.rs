//! Mirrors `mindustry.world.blocks.sandbox` (sources/voids).

use std::sync::Arc;

use crate::r#type::{Item, Liquid};
use crate::world::blocks::data::BuildData;
use crate::world::blocks::liquid::LiquidSourceData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `ItemSourceBuild` fields.
#[derive(Debug, Default)]
pub struct ItemSourceData {
    pub counter: f32,
    pub output_item: Option<Arc<Item>>,
}

/// Creates an `ItemSource` (`ItemSource(String)`).
pub fn item_source(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.has_items = true;
    b.update = true;
    b.solid = true;
    b.no_update_disabled = true;
    b.data_factory = |_| BuildData::ItemSource(ItemSourceData::default());
    b
}

/// Creates an `ItemVoid` (`ItemVoid(String)`).
pub fn item_void(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.accepts_items = true;
    b.data_factory = |_| BuildData::ItemVoid;
    b
}

/// Creates a `LiquidSource` (`LiquidSource(String)`).
pub fn liquid_source(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_liquids = true;
    b.liquid_capacity = 10000.0;
    b.outputs_liquid = true;
    b.no_update_disabled = true;
    b.data_factory = |_| BuildData::LiquidSource(LiquidSourceData::default());
    b
}

/// Creates a `LiquidVoid` (`LiquidVoid(String)`).
pub fn liquid_void(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.has_liquids = true;
    b.solid = true;
    b.update = true;
    b.liquid_capacity = 10000.0;
    b.data_factory = |_| BuildData::LiquidVoid;
    b
}

impl World {
    /// `ItemSourceBuild.updateTile()`.
    pub fn update_item_source(&mut self, id: BuildId) {
        let (output, edelta, per_second) = match self.building(id) {
            Some(b) => {
                let output = match &b.data {
                    BuildData::ItemSource(d) => d.output_item.clone(),
                    _ => None,
                };
                (output, b.edelta(), b.block.items_per_second)
            }
            None => return,
        };
        let Some(output) = output else {
            return;
        };
        if per_second <= 0 {
            return;
        }
        let limit = 60.0 / per_second as f32;

        let mut counter = self
            .building(id)
            .and_then(|b| match &b.data {
                BuildData::ItemSource(d) => Some(d.counter),
                _ => None,
            })
            .unwrap_or(0.0);
        counter += edelta;

        while counter >= limit {
            if let Some(b) = self.building_mut(id) {
                if let Some(items) = &mut b.items {
                    items.set(&output, 1);
                }
            }
            self.dump(id, Some(&output));
            if let Some(b) = self.building_mut(id) {
                if let Some(items) = &mut b.items {
                    items.set(&output, 0);
                }
            }
            counter -= limit;
        }

        if let Some(b) = self.building_mut(id) {
            if let BuildData::ItemSource(d) = &mut b.data {
                d.counter = counter;
            }
        }
    }

    /// Configures an item source's output (`config(Item.class)`).
    pub fn set_item_source_item(&mut self, id: BuildId, item: Option<Arc<Item>>) {
        if let Some(b) = self.building_mut(id) {
            if let BuildData::ItemSource(d) = &mut b.data {
                d.output_item = item;
            }
        }
    }

    /// `LiquidSourceBuild.updateTile()`.
    pub fn update_liquid_source(&mut self, id: BuildId) {
        let (source, capacity) = match self.building(id) {
            Some(b) => {
                let source = match &b.data {
                    BuildData::LiquidSource(d) => d.source.clone(),
                    _ => None,
                };
                (source, b.block.liquid_capacity)
            }
            None => return,
        };

        match source {
            None => {
                if let Some(liquids) = self.building_mut(id).and_then(|b| b.liquids.as_mut()) {
                    liquids.clear();
                }
            }
            Some(liquid) => {
                if let Some(liquids) = self.building_mut(id).and_then(|b| b.liquids.as_mut()) {
                    liquids.set(&liquid, capacity);
                }
                self.dump_liquid(id, &liquid, 2.0, -1);
            }
        }
    }

    /// Configures a liquid source's output (`config(Liquid.class)`).
    pub fn set_liquid_source_liquid(&mut self, id: BuildId, liquid: Option<Arc<Liquid>>) {
        if let Some(b) = self.building_mut(id) {
            if let BuildData::LiquidSource(d) = &mut b.data {
                d.source = liquid;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc::util::Time;

    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::world::blocks::storage::storage_block;
    use crate::world::blocks::liquid::liquid_router;
    use crate::world::{Block, Floor, World};

    fn world() -> (World, Arc<Item>, Arc<Liquid>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let air = Arc::new(Floor::new("air"));
        let mut w = World::new(8, 8, air);
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        (w, items.copper.clone(), liquids.water.clone())
    }

    fn container(name: &str) -> Block {
        let mut b = storage_block(name);
        b.item_capacity = 10;
        b
    }

    #[test]
    fn item_source_outputs_into_a_container() {
        Time::set_delta(1.0);
        let (mut w, copper, _) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(item_source("source")), team.clone(), 0);
        w.set_block(2, 1, Arc::new(container("sink")), team, 0);
        let src = w.build_id(1, 1).unwrap();
        let sink = w.build_id(2, 1).unwrap();

        w.set_item_source_item(src, Some(copper.clone()));
        w.update_buildings();
        assert_eq!(w.building(sink).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }

    #[test]
    fn item_void_accepts_everything() {
        let (mut w, copper, _) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(item_void("void")), team.clone(), 0);
        w.set_block(2, 1, Arc::new(container("src")), team, 0);
        let v = w.build_id(1, 1).unwrap();
        let src = w.build_id(2, 1).unwrap();
        assert!(w.building_accept_item(v, src, &copper));
        // Discarding does not create storage.
        w.building_handle_item(v, src, &copper);
        assert!(w.building(v).unwrap().items.is_none());
    }

    #[test]
    fn liquid_source_fills_a_tank() {
        Time::set_delta(1.0);
        let (mut w, _, water) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(liquid_source("source")), team.clone(), 0);
        let mut sink = liquid_router("tank");
        sink.liquid_capacity = 100.0;
        w.set_block(2, 1, Arc::new(sink), team, 0);
        let src = w.build_id(1, 1).unwrap();
        let tank = w.build_id(2, 1).unwrap();

        w.set_liquid_source_liquid(src, Some(water.clone()));
        w.update_liquid_source(src);
        assert!(w.building(tank).unwrap().liquids.as_ref().unwrap().get(&water) > 0.0);
    }

    #[test]
    fn liquid_void_accepts_and_discards() {
        let (mut w, _, water) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(liquid_void("void")), team.clone(), 0);
        let v = w.build_id(1, 1).unwrap();
        assert!(w.building_accept_liquid(v, v, &water));
        w.building_handle_liquid(v, v, &water, 5.0);
        // The void tracks flow but stores nothing.
        assert_eq!(
            w.building(v).unwrap().liquids.as_ref().unwrap().get(&water),
            0.0
        );
    }
}