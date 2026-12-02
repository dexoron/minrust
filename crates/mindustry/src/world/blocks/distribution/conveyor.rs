//! Mirrors `mindustry.world.blocks.distribution.Conveyor`.

use std::sync::Arc;

use arc::math::Mathf;

use crate::r#type::Item;
use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::edges;
use crate::world::{Block, Tile, World};

/// `Conveyor.itemSpace`.
pub const ITEM_SPACE: f32 = 0.4;
/// `Conveyor.capacity`.
pub const CAPACITY: usize = 3;

/// The `ConveyorBuild` fields.
#[derive(Debug)]
pub struct ConveyorData {
    pub ids: [Option<Arc<Item>>; CAPACITY],
    pub xs: [f32; CAPACITY],
    pub ys: [f32; CAPACITY],
    /// Number of items on the belt, always `< capacity`.
    pub len: usize,
    /// Next building in the facing direction.
    pub next: Option<BuildId>,
    /// Next building if it is a conveyor of the same team.
    pub nextc: Option<BuildId>,
    /// Whether the next conveyor's rotation matches this one's.
    pub aligned: bool,
    pub last_inserted: usize,
    pub mid: usize,
    pub minitem: f32,
    pub clog_heat: f32,
}

impl Default for ConveyorData {
    fn default() -> Self {
        ConveyorData {
            ids: [None, None, None],
            xs: [0.0; CAPACITY],
            ys: [0.0; CAPACITY],
            len: 0,
            next: None,
            nextc: None,
            aligned: false,
            last_inserted: 0,
            mid: 0,
            minitem: 1.0,
            clog_heat: 0.0,
        }
    }
}

/// Creates a `Conveyor` block (`Conveyor(String)`).
pub fn conveyor(name: impl Into<String>, speed: f32, displayed_speed: f32) -> Block {
    let mut b = Block::new(name);
    b.rotate = true;
    b.update = true;
    b.has_items = true;
    b.item_capacity = CAPACITY as i32;
    b.under_bullets = true;
    b.unloadable = false;
    b.no_update_disabled = false;
    b.speed = speed;
    let _ = displayed_speed;
    b.data_factory = |_| BuildData::Conveyor(ConveyorData::default());
    b
}

impl World {
    fn take_conveyor(&mut self, id: BuildId) -> Option<ConveyorData> {
        let b = self.building_mut(id)?;
        match std::mem::replace(&mut b.data, BuildData::None) {
            BuildData::Conveyor(data) => Some(data),
            other => {
                b.data = other;
                None
            }
        }
    }

    fn put_conveyor(&mut self, id: BuildId, data: ConveyorData) {
        if let Some(b) = self.building_mut(id) {
            b.data = BuildData::Conveyor(data);
        }
    }

    /// `ConveyorBuild.add(int)`.
    fn conveyor_insert(data: &mut ConveyorData, offset: usize) {
        let mut i = data.len.max(offset + 1);
        while i > offset {
            data.ids[i] = data.ids[i - 1].take();
            data.xs[i] = data.xs[i - 1];
            data.ys[i] = data.ys[i - 1];
            i -= 1;
        }
        data.len = (data.len + 1).min(CAPACITY);
    }

    /// `ConveyorBuild.onProximityUpdate()` (blending bits are renderer-only).
    pub fn conveyor_on_proximity_update(&mut self, id: BuildId) {
        let Some(mut data) = self.take_conveyor(id) else {
            return;
        };
        let (rotation, team) = match self.building(id) {
            Some(b) => (b.rotation, b.team.team.id),
            None => {
                self.put_conveyor(id, data);
                return;
            }
        };

        let next = self.build_side(id, 0);
        let nextc = next.filter(|&n| {
            self.building(n)
                .map(|b| {
                    matches!(b.data, BuildData::Conveyor(_)) && b.team.team.id == team
                })
                .unwrap_or(false)
        });
        // TODO(renderer): `buildBlending` bits.
        data.next = next;
        data.nextc = nextc;
        data.aligned = match nextc {
            Some(n) => self.building(n).map(|b| b.rotation == rotation).unwrap_or(false),
            None => false,
        };
        self.put_conveyor(id, data);
    }

    /// `ConveyorBuild.updateTile()`.
    pub fn update_conveyor(&mut self, id: BuildId) {
        let Some(mut data) = self.take_conveyor(id) else {
            return;
        };

        data.minitem = 1.0;
        data.mid = 0;

        let (time_scale, speed, edelta) = match self.building(id) {
            Some(b) => (b.time_scale(), b.block.speed, b.edelta()),
            None => {
                self.put_conveyor(id, data);
                return;
            }
        };

        if data.len == 0 && Mathf::equal(time_scale, 1.0) {
            data.clog_heat = 0.0;
            self.put_conveyor(id, data);
            return;
        }

        let nextc_minitem = data
            .nextc
            .and_then(|n| self.building(n))
            .and_then(|b| match &b.data {
                BuildData::Conveyor(d) => Some(d.minitem),
                _ => None,
            })
            .unwrap_or(1.0);
        let next_max = if data.aligned {
            1.0 - (ITEM_SPACE - nextc_minitem).max(0.0)
        } else {
            1.0
        };
        let moved = speed * edelta;

        let mut i = data.len;
        while i > 0 {
            i -= 1;
            let nextpos = (if i == data.len - 1 { 100.0 } else { data.ys[i + 1] }) - ITEM_SPACE;
            let maxmove = Mathf::clamp_f(nextpos - data.ys[i], 0.0, moved);

            data.ys[i] += maxmove;
            if data.ys[i] > next_max {
                data.ys[i] = next_max;
            }
            if data.ys[i] > 0.5 && i > 0 {
                data.mid = i - 1;
            }
            data.xs[i] = Mathf::approach(data.xs[i], 0.0, moved * 2.0);

            let item = data.ids[i].clone();
            if data.ys[i] >= 1.0 && item.is_some() && self.conveyor_pass(id, &item.clone().unwrap(), &data)
            {
                if data.aligned {
                    if let Some(nextc) = data.nextc {
                        self.conveyor_set_x(nextc, data.last_inserted, data.xs[i]);
                    }
                }
                if let (Some(items), Some(item)) = (self.building_mut(id).and_then(|b| b.items.as_mut()), &item) {
                    items.remove(item, (data.len - i) as i32);
                }
                data.len = data.len.min(i);
            } else if data.ys[i] < data.minitem {
                data.minitem = data.ys[i];
            }
        }

        let clog_threshold = ITEM_SPACE + 0.0; // `blendbits == 1` adds 0.3 (renderer-only)
        if data.minitem < clog_threshold {
            data.clog_heat = Mathf::approach_delta(data.clog_heat, 1.0, 1.0 / 60.0);
        } else {
            data.clog_heat = 0.0;
        }

        self.put_conveyor(id, data);
    }

    /// `ConveyorBuild.pass(Item)`.
    fn conveyor_pass(&mut self, id: BuildId, item: &Arc<Item>, data: &ConveyorData) -> bool {
        let Some(next) = data.next else {
            return false;
        };
        if next == id {
            return false;
        }
        let same_team = match (self.building(id), self.building(next)) {
            (Some(a), Some(b)) => a.team.team.id == b.team.team.id,
            _ => false,
        };
        if !same_team || !self.building_accept_item(next, id, item) {
            return false;
        }
        self.building_handle_item(next, id, item);
        true
    }

    /// `nextc.xs[lastInserted] = x`.
    fn conveyor_set_x(&mut self, id: BuildId, index: usize, x: f32) {
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Conveyor(d) = &mut b.data {
                if index < CAPACITY {
                    d.xs[index] = x;
                }
            }
        }
    }

    /// `ConveyorBuild.acceptItem(Building, Item)`.
    pub fn conveyor_accept(&self, id: BuildId, source: BuildId, _item: &Arc<Item>) -> bool {
        let (Some(b), Some(src)) = (self.building(id), self.building(source)) else {
            return false;
        };
        let BuildData::Conveyor(data) = &b.data else {
            return false;
        };
        if data.len >= CAPACITY {
            return false;
        }
        let (fx, fy) = edges::facing_edge_xy(
            src.block.size,
            src.block.is_multiblock(),
            src.tile_x as i32,
            src.tile_y as i32,
            b.tile_x as i32,
            b.tile_y as i32,
        );
        let direction = (crate::world::Tile::relative_to_xy(fx, fy, b.tile_x as i32, b.tile_y as i32)
            - b.rotation as i8)
            .abs();
        let item_space = if direction == 0 {
            data.minitem >= ITEM_SPACE
        } else {
            direction % 2 == 1 && data.minitem > 0.7
        };
        item_space
            && !(src.block.rotate && data.next == Some(source))
    }

    /// `ConveyorBuild.handleItem(Building, Item)`.
    pub fn conveyor_handle(&mut self, id: BuildId, source: BuildId, item: &Arc<Item>) {
        let Some(mut data) = self.take_conveyor(id) else {
            return;
        };
        if data.len >= CAPACITY {
            self.put_conveyor(id, data);
            return;
        }

        let (tx, ty, rotation) = match self.building(id) {
            Some(b) => (b.tile_x as i32, b.tile_y as i32, b.rotation),
            None => {
                self.put_conveyor(id, data);
                return;
            }
        };
        let (sx, sy, ssize, smb) = match self.building(source) {
            Some(s) => (s.tile_x as i32, s.tile_y as i32, s.block.size, s.block.is_multiblock()),
            None => {
                self.put_conveyor(id, data);
                return;
            }
        };

        let (fx, fy) = edges::facing_edge_xy(ssize, smb, sx, sy, tx, ty);
        let facing_rel = Tile::relative_to_xy(fx, fy, tx, ty) as i32;
        let ang = facing_rel - rotation;
        let x = if ang == -1 || ang == 3 {
            1.0
        } else if ang == 1 || ang == -3 {
            -1.0
        } else {
            0.0
        };

        if let Some(b) = self.building_mut(id) {
            if let Some(items) = &mut b.items {
                items.add(item, 1);
            }
        }

        if (facing_rel - rotation).abs() == 0 {
            Self::conveyor_insert(&mut data, 0);
            data.xs[0] = x;
            data.ys[0] = 0.0;
            data.ids[0] = Some(item.clone());
        } else {
            let mid = data.mid;
            Self::conveyor_insert(&mut data, mid);
            data.xs[mid] = x;
            data.ys[mid] = 0.5;
            data.ids[mid] = Some(item.clone());
        }

        self.put_conveyor(id, data);
    }

    /// `ConveyorBuild.acceptStack(Item, int, Teamc)`.
    pub fn conveyor_accept_stack(&self, id: BuildId, amount: i32) -> i32 {
        let minitem = self
            .building(id)
            .and_then(|b| match &b.data {
                BuildData::Conveyor(d) => Some(d.minitem),
                _ => None,
            })
            .unwrap_or(1.0);
        ((minitem / ITEM_SPACE) as i32).min(amount)
    }

    /// `ConveyorBuild.handleStack(Item, int, Teamc)`.
    pub fn conveyor_handle_stack(&mut self, id: BuildId, item: &Arc<Item>, amount: i32) {
        let Some(mut data) = self.take_conveyor(id) else {
            return;
        };
        let amount = amount.min((CAPACITY - data.len) as i32);
        for i in (0..amount).rev() {
            Self::conveyor_insert(&mut data, 0);
            data.xs[0] = 0.0;
            data.ys[0] = i as f32 * ITEM_SPACE;
            data.ids[0] = Some(item.clone());
            if let Some(b) = self.building_mut(id) {
                if let Some(items) = &mut b.items {
                    items.add(item, 1);
                }
            }
        }
        self.put_conveyor(id, data);
    }

    /// `ConveyorBuild.removeStack(Item, int)`.
    pub fn conveyor_remove_stack(&mut self, id: BuildId, item: &Arc<Item>, amount: i32) -> i32 {
        let Some(mut data) = self.take_conveyor(id) else {
            return 0;
        };
        let mut removed = 0;
        for _ in 0..amount {
            let mut found = false;
            for i in 0..data.len {
                if data.ids[i].as_ref().map(|it| Arc::ptr_eq(it, item)).unwrap_or(false) {
                    Self::conveyor_shift_remove(&mut data, i);
                    removed += 1;
                    found = true;
                    break;
                }
            }
            if !found {
                break;
            }
        }
        if removed != 0 {
            if let Some(b) = self.building_mut(id) {
                if let Some(items) = &mut b.items {
                    items.remove(item, removed);
                }
            }
        }
        self.put_conveyor(id, data);
        removed
    }

    /// `ConveyorBuild.remove(int)`.
    fn conveyor_shift_remove(data: &mut ConveyorData, index: usize) {
        let mut j = index;
        while j + 1 < data.len {
            data.ids[j] = data.ids[j + 1].take();
            data.xs[j] = data.xs[j + 1];
            data.ys[j] = data.ys[j + 1];
            j += 1;
        }
        data.len -= 1;
    }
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
    fn conveyor_moves_items_to_the_next_building() {
        Time::set_delta(1.0);
        Time::set_internal_time(0.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(conveyor("belt", 0.05, 5.0)), team.clone(), 0);
        w.set_block(2, 1, sink("sink", &copper), team.clone(), 0);
        w.set_block(0, 1, sink("feeder", &copper), team, 0);
        let belt = w.build_id(1, 1).unwrap();
        let dst = w.build_id(2, 1).unwrap();
        let feeder = w.build_id(0, 1).unwrap();

        assert!(w.conveyor_accept(belt, feeder, &copper));
        w.conveyor_handle(belt, feeder, &copper);
        assert_eq!(w.building(belt).unwrap().items.as_ref().unwrap().total(), 1);

        for _ in 0..21 {
            w.update_buildings();
        }
        assert_eq!(w.building(dst).unwrap().items.as_ref().unwrap().get(&copper), 1);
        assert_eq!(w.building(belt).unwrap().items.as_ref().unwrap().total(), 0);
    }

    #[test]
    fn conveyor_tracks_next_on_proximity_change() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(conveyor("belt", 0.05, 5.0)), team.clone(), 0);
        w.set_block(2, 1, Arc::new(conveyor("belt-2", 0.05, 5.0)), team, 0);
        let belt = w.build_id(1, 1).unwrap();
        let next = w.build_id(2, 1).unwrap();

        let data = match &w.building(belt).unwrap().data {
            BuildData::Conveyor(d) => d,
            _ => panic!(),
        };
        assert_eq!(data.next, Some(next));
        assert_eq!(data.nextc, Some(next));
        assert!(data.aligned);

        let _ = copper;
    }

    #[test]
    fn conveyor_capacity_and_stack_helpers() {
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(conveyor("belt", 0.05, 5.0)), team, 0);
        let belt = w.build_id(1, 1).unwrap();

        w.conveyor_handle_stack(belt, &copper, 5);
        assert_eq!(w.building(belt).unwrap().items.as_ref().unwrap().total(), CAPACITY as i32);
        assert_eq!(w.conveyor_accept_stack(belt, 10), 2);
        assert_eq!(w.conveyor_remove_stack(belt, &copper, 2), 2);
        assert_eq!(w.building(belt).unwrap().items.as_ref().unwrap().total(), 1);
    }
}
