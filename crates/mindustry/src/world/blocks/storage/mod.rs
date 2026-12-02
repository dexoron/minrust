//! Mirrors `mindustry.world.blocks.storage`:
//! `StorageBlock`, `CoreBlock` (minimal) and `Unloader`.

use std::sync::Arc;

use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `UnloaderBuild` fields.
#[derive(Debug, Default)]
pub struct UnloaderData {
    pub unload_timer: f32,
    pub sort_item: Option<Arc<Item>>,
}

/// Creates a `StorageBlock` (`StorageBlock(String)`).
pub fn storage_block(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.has_items = true;
    b.solid = true;
    b.update = false;
    b.destructible = true;
    b.data_factory = |_| BuildData::StorageBlock;
    b
}

/// Creates a `CoreBlock` (`CoreBlock(String)`). The linked-core/campaign
/// behaviour is not ported; cores act as large storage blocks.
pub fn core_block(name: impl Into<String>) -> Block {
    let mut b = storage_block(name);
    b.has_items = true;
    b
}

/// Creates an `Unloader` (`Unloader(String)`).
pub fn unloader(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.health = 70;
    b.has_items = true;
    b.item_capacity = 0;
    b.no_update_disabled = true;
    b.unloadable = false;
    b.speed = 60.0 / 11.0;
    b.data_factory = |_| BuildData::Unloader(UnloaderData::default());
    b
}

impl World {
    /// `UnloaderBuild.updateTile()` — moves one item between two adjacent
    /// containers per `speed` ticks. The Java container-priority sorting is
    /// simplified to a deterministic scan.
    pub fn update_unloader(&mut self, id: BuildId) {
        let (speed, delta, proximity, sort_item, catalog) = match self.building(id) {
            Some(b) => {
                let sort_item = match &b.data {
                    BuildData::Unloader(d) => d.sort_item.clone(),
                    _ => None,
                };
                (
                    b.block.speed,
                    b.delta(),
                    b.proximity.clone(),
                    sort_item,
                    self.item_catalog.clone(),
                )
            }
            None => return,
        };

        let timer = {
            let Some(b) = self.building_mut(id) else {
                return;
            };
            let BuildData::Unloader(data) = &mut b.data else {
                return;
            };
            data.unload_timer += delta;
            data.unload_timer
        };
        if timer < speed || proximity.len() < 2 {
            return;
        }

        let candidates: Vec<Arc<Item>> = match sort_item {
            Some(item) => vec![item],
            None => catalog.iter().cloned().collect(),
        };

        for item in candidates {
            let from = proximity.iter().copied().find(|&p| {
                p != id
                    && self
                        .building(p)
                        .map(|b| {
                            b.can_unload()
                                && b.items.as_ref().map(|i| i.has(&item)).unwrap_or(false)
                        })
                        .unwrap_or(false)
            });
            let to = proximity.iter().copied().find(|&p| {
                p != id
                    && Some(p) != from
                    && self.building_accept_item(p, id, &item)
            });

            if let (Some(from), Some(to)) = (from, to) {
                self.building_handle_item(to, id, &item);
                self.building_remove_stack(from, &item, 1);
                if let Some(b) = self.building_mut(id) {
                    if let BuildData::Unloader(data) = &mut b.data {
                        data.unload_timer -= speed;
                    }
                }
                return;
            }
        }

        // Nothing moved: clamp the timer like Java does.
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Unloader(data) = &mut b.data {
                data.unload_timer = data.unload_timer.min(speed);
            }
        }
    }

    /// Sets an unloader's configured item (`config(Item.class)`).
    pub fn set_unloader_item(&mut self, id: BuildId, item: Option<Arc<Item>>) {
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Unloader(data) = &mut b.data {
                data.sort_item = item;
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
    use crate::world::{Floor, World};

    fn world() -> (World, Arc<crate::r#type::Item>) {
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
        (w, items.copper.clone())
    }

    fn container(name: &str) -> Block {
        let mut b = storage_block(name);
        b.item_capacity = 10;
        b
    }

    #[test]
    fn storage_accepts_until_capacity() {
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(container("a")), team.clone(), 0);
        w.set_block(2, 1, Arc::new(container("b")), team, 0);
        let a = w.build_id(1, 1).unwrap();
        let b = w.build_id(2, 1).unwrap();

        for _ in 0..10 {
            assert!(w.building_accept_item(b, a, &copper));
            w.building_handle_item(b, a, &copper);
        }
        assert_eq!(w.building(b).unwrap().items.as_ref().unwrap().get(&copper), 10);
        assert!(!w.building_accept_item(b, a, &copper));
    }

    #[test]
    fn unloader_moves_items_between_containers() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();

        let mut u = unloader("unloader");
        u.speed = 1.0;
        w.set_block(1, 1, Arc::new(container("a")), team.clone(), 0);
        w.set_block(2, 1, Arc::new(u), team.clone(), 0);
        w.set_block(3, 1, Arc::new(container("b")), team, 0);
        let a = w.build_id(1, 1).unwrap();
        let ui = w.build_id(2, 1).unwrap();
        let b = w.build_id(3, 1).unwrap();

        w.building_mut(a).unwrap().items.as_mut().unwrap().add(&copper, 3);
        w.update_unloader(ui);
        assert_eq!(w.building(a).unwrap().items.as_ref().unwrap().get(&copper), 2);
        assert_eq!(w.building(b).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }
}