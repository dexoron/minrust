//! Mirrors `mindustry.world.modules.ItemModule`.
//!
//! Java indexes a global `content.items()` array; here the item catalog is an
//! `Arc<Vec<Arc<Item>>>` shared by every module (so `take()`/`first()`/`each()`
//! can return the real items).
//!
//! The flow-rate statistics in Java keep their caches in **static** fields, so
//! only the most recently polled module has valid display values. They are
//! per-module here; the UI polls one displayed module at a time, which makes the
//! two behave identically in practice.

use std::sync::Arc;

use arc::math::WindowedMean;
use arc::util::io::{Reads, Writes};
use arc::structs::Bits;
use arc::util::Interval;

use crate::ctype::Content;
use crate::r#type::{Item, ItemStack};

use super::block_module::BlockModule;

/// Consumes `(item, amount)` pairs.
pub type ItemConsumer<'a> = dyn FnMut(&Arc<Item>, i32) + 'a;
/// Computes a value for an `(item, amount)` pair.
pub type ItemCalculator<'a> = dyn Fn(&Arc<Item>, i32) -> f32 + 'a;

/// A module holding item counts.
#[derive(Clone, Debug)]
pub struct ItemModule {
    catalog: Arc<Vec<Arc<Item>>>,
    items: Vec<i32>,
    total: i32,
    take_rotation: usize,

    flow: Option<Vec<WindowedMean>>,
    cache_sums: Vec<f32>,
    display_flow: Vec<f32>,
    cache_bits: Bits,
    flow_timer: Interval,
}

impl ItemModule {
    /// Total number of samples of flow rate that are taken.
    pub const FLOW_WINDOW_SIZE: usize = 12;
    /// Interval between which samples are added to the window, in ticks.
    pub const FLOW_POLL_INTERVAL: f32 = 10.0;
    /// Visual refresh rate of the value, in ticks.
    pub const FLOW_VISUAL_REFRESH_INTERVAL: f32 = 15.0;

    /// Creates an empty module over the given item catalog.
    pub fn new(catalog: Arc<Vec<Arc<Item>>>) -> Self {
        let len = catalog.len();
        ItemModule {
            catalog,
            items: vec![0; len],
            total: 0,
            take_rotation: 0,
            flow: None,
            cache_sums: vec![0.0; len],
            display_flow: vec![-1.0; len],
            cache_bits: Bits::new(),
            flow_timer: Interval::with_capacity(2),
        }
    }

    /// Mirrors `ItemModule.empty` — a module with no items.
    pub fn empty() -> Self {
        ItemModule::new(Arc::new(Vec::new()))
    }

    pub fn copy(&self) -> Self {
        let mut out = ItemModule::new(self.catalog.clone());
        out.set_from(self);
        out
    }

    /// `set(ItemModule)`.
    pub fn set_from(&mut self, other: &ItemModule) {
        self.total = other.total;
        self.take_rotation = other.take_rotation;
        self.items.copy_from_slice(&other.items);
        // Java `System.arraycopy` copies exactly `items.length`; a mismatched
        // catalog length is a programming error, so mirror the panic.
        assert_eq!(self.items.len(), other.items.len(), "item module length mismatch");
    }

    pub fn catalog(&self) -> &Arc<Vec<Arc<Item>>> {
        &self.catalog
    }

    pub fn update_flow(&mut self) {
        if !self.flow_timer.get_at(1, Self::FLOW_POLL_INTERVAL) {
            return;
        }

        let len = self.catalog.len();
        let recreate = self.flow.is_none() || self.flow.as_ref().unwrap().len() != len;

        if recreate {
            // Java only resets the shared caches when the length is right;
            // there is no shared cache here, so always start from scratch.
            for sum in &mut self.cache_sums {
                *sum = 0.0;
            }
            self.cache_bits.clear_all();
            self.display_flow.fill(-1.0);
            self.flow = Some((0..len).map(|_| WindowedMean::new(Self::FLOW_WINDOW_SIZE)).collect());
        }

        let update_flow = self.flow_timer.get_at(0, Self::FLOW_VISUAL_REFRESH_INTERVAL);
        let flow = self.flow.as_mut().unwrap();

        for i in 0..len {
            flow[i].add(self.cache_sums[i]);
            if self.cache_sums[i] > 0.0 {
                self.cache_bits.set(i);
            }
            self.cache_sums[i] = 0.0;

            if update_flow {
                self.display_flow[i] = if flow[i].has_enough_data() {
                    flow[i].mean() / Self::FLOW_POLL_INTERVAL
                } else {
                    -1.0
                };
            }
        }
    }

    pub fn stop_flow(&mut self) {
        self.flow = None;
    }

    pub fn length(&self) -> usize {
        self.items.len()
    }

    /// A specific item's flow rate in items/s; any value < 0 means not ready.
    pub fn get_flow_rate(&self, item: &Arc<Item>) -> f32 {
        match (&self.flow, self.display_flow.get(item.id() as usize)) {
            (Some(_), Some(rate)) => rate * 60.0,
            _ => -1.0,
        }
    }

    pub fn has_flow_item(&self, item: &Arc<Item>) -> bool {
        self.flow.is_some() && self.cache_bits.get(item.id() as usize)
    }

    pub fn each(&self, mut cons: impl FnMut(&Arc<Item>, i32)) {
        for (i, &amount) in self.items.iter().enumerate() {
            if amount != 0 {
                cons(&self.catalog[i], amount);
            }
        }
    }

    pub fn sum(&self, calc: impl Fn(&Arc<Item>, i32) -> f32) -> f32 {
        let mut sum = 0.0;
        for (i, &amount) in self.items.iter().enumerate() {
            if amount > 0 {
                sum += calc(&self.catalog[i], amount);
            }
        }
        sum
    }

    pub fn has_id(&self, id: usize) -> bool {
        self.items[id] > 0
    }

    pub fn has(&self, item: &Arc<Item>) -> bool {
        self.get(item) > 0
    }

    pub fn has_amount(&self, item: &Arc<Item>, amount: i32) -> bool {
        self.get(item) >= amount
    }

    pub fn has_stacks(&self, stacks: &[ItemStack]) -> bool {
        stacks.iter().all(|s| self.has_amount(&s.item, s.amount))
    }

    pub fn has_stacks_mult(&self, stacks: &[ItemStack], multiplier: f32) -> bool {
        stacks.iter().all(|s| {
            let id = s.item.id() as usize;
            id < self.items.len() && self.has_amount(&s.item, (s.amount as f32 * multiplier).round() as i32)
        })
    }

    /// Whether this entity has at least one of each item in each stack.
    pub fn has_one(&self, stacks: &[ItemStack]) -> bool {
        stacks.iter().all(|s| self.has_amount(&s.item, 1))
    }

    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    pub fn total(&self) -> i32 {
        self.total
    }

    pub fn any(&self) -> bool {
        self.total > 0
    }

    pub fn first(&self) -> Option<&Arc<Item>> {
        self.items.iter().position(|&n| n > 0).map(|i| &self.catalog[i])
    }

    pub fn take(&mut self) -> Option<&Arc<Item>> {
        let len = self.items.len();
        for i in 0..len {
            let mut index = i + self.take_rotation;
            if index >= len {
                index -= len;
            }
            if self.items[index] > 0 {
                self.items[index] -= 1;
                self.total -= 1;
                self.take_rotation = index + 1;
                return Some(&self.catalog[index]);
            }
        }
        None
    }

    pub fn get_id(&self, id: usize) -> i32 {
        self.items[id]
    }

    pub fn get(&self, item: &Arc<Item>) -> i32 {
        self.items[item.id() as usize]
    }

    pub fn set(&mut self, item: &Arc<Item>, amount: i32) {
        let id = item.id() as usize;
        self.total += amount - self.items[id];
        self.items[id] = amount;
    }

    pub fn add_stacks(&mut self, stacks: &[ItemStack]) {
        for stack in stacks {
            self.add(&stack.item, stack.amount);
        }
    }

    pub fn add_module(&mut self, other: &ItemModule) {
        for (i, &amount) in other.items.iter().enumerate() {
            self.add_id(i, amount);
        }
    }

    pub fn add(&mut self, item: &Arc<Item>, amount: i32) {
        self.add_id(item.id() as usize, amount);
    }

    fn add_id(&mut self, id: usize, amount: i32) {
        self.items[id] += amount;
        self.total += amount;
        if self.flow.is_some() {
            self.cache_sums[id] += amount as f32;
        }
    }

    pub fn handle_flow(&mut self, item: &Arc<Item>, amount: i32) {
        if self.flow.is_some() {
            self.cache_sums[item.id() as usize] += amount as f32;
        }
    }

    pub fn undo_flow(&mut self, item: &Arc<Item>) {
        if self.flow.is_some() {
            self.cache_sums[item.id() as usize] -= 1.0;
        }
    }

    pub fn remove(&mut self, item: &Arc<Item>, amount: i32) {
        let id = item.id() as usize;
        let amount = amount.min(self.items[id]);
        self.items[id] -= amount;
        self.total -= amount;
    }

    pub fn remove_stack(&mut self, stack: &ItemStack) {
        self.remove(&stack.item, stack.amount);
    }

    pub fn remove_stacks(&mut self, stacks: &[ItemStack]) {
        for stack in stacks {
            self.remove(&stack.item, stack.amount);
        }
    }

    pub fn clear(&mut self) {
        self.items.fill(0);
        self.total = 0;
    }

    pub fn check_array_capacity(&mut self, size: usize) {
        if self.items.len() != size {
            self.items.resize(size, 0);
        }
        self.flow = None;
        self.cache_sums = vec![0.0; size];
        self.display_flow = vec![-1.0; size];
    }
}

impl BlockModule for ItemModule {
    /// Mirrors `ItemModule.write`: only non-zero items, as `(short id, int amount)`.
    fn write(&self, write: &mut Writes) {
        let amount = self.items.iter().filter(|&&n| n > 0).count();
        write.s(amount as i32);

        for (i, &count) in self.items.iter().enumerate() {
            if count > 0 {
                write.s(i as i32);
                write.i(count);
            }
        }
    }

    /// Mirrors `ItemModule.read(read, legacy)`: legacy uses unsigned-byte counts
    /// and item ids, current format uses shorts.
    fn read(&mut self, read: &mut Reads<'_>, legacy: bool) {
        self.items.fill(0);
        let count = if legacy { read.ub() } else { read.s() as i32 };
        self.total = 0;

        for _ in 0..count {
            let item_id = if legacy { read.ub() } else { read.s() as i32 };
            let item_amount = read.i();
            if item_id >= 0 && (item_id as usize) < self.items.len() {
                self.items[item_id as usize] = item_amount;
                self.total += item_amount;
            }
        }
    }

    fn read_current(&mut self, read: &mut Reads<'_>) {
        self.read(read, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;

    fn catalog() -> Arc<Vec<Arc<Item>>> {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        Arc::new(vec![
            items.copper.clone(),
            items.lead.clone(),
            items.metaglass.clone(),
        ])
    }

    #[test]
    fn add_remove_and_take() {
        let cat = catalog();
        let mut m = ItemModule::new(cat.clone());

        assert!(m.is_empty());
        m.add(&cat[0], 5);
        m.add(&cat[1], 3);
        assert_eq!(m.total(), 8);
        assert!(m.has(&cat[0]));
        assert!(m.has_amount(&cat[0], 5));
        assert!(!m.has_amount(&cat[0], 6));
        assert_eq!(m.first().unwrap().id(), cat[0].id());

        m.remove(&cat[0], 2);
        assert_eq!(m.get(&cat[0]), 3);
        m.remove(&cat[0], 100);
        assert_eq!(m.get(&cat[0]), 0);

        // take rotates through item ids
        m.remove(&cat[1], 100); // drain the lead left from above
        m.add(&cat[0], 1);
        m.add(&cat[2], 1);
        let first = m.take().unwrap().id();
        let second = m.take().unwrap().id();
        assert_eq!((first, second), (cat[0].id(), cat[2].id()));
        assert!(m.take().is_none());
    }

    #[test]
    fn stacks_and_set() {
        let cat = catalog();
        let mut m = ItemModule::new(cat.clone());
        let stacks = vec![ItemStack::new(cat[0].clone(), 4), ItemStack::new(cat[2].clone(), 2)];

        m.add_stacks(&stacks);
        assert_eq!(m.total(), 6);
        assert!(m.has_one(&stacks));
        assert!(m.has_stacks(&stacks));
        assert!(!m.has_stacks_mult(&stacks, 2.0));
        assert!(m.has_stacks_mult(&stacks, 0.5));

        m.set(&cat[1], 7);
        assert_eq!(m.total(), 13);
        m.remove_stacks(&stacks);
        assert_eq!(m.total(), 7);

        assert!(ItemModule::empty().is_empty());
        assert_eq!(ItemModule::empty().length(), 0);

        let mut copy = m.copy();
        assert_eq!(copy.total(), 7);
        copy.clear();
        assert_eq!(copy.total(), 0);
        assert_eq!(m.total(), 7);
    }

    #[test]
    fn write_and_read_roundtrip() {
        let cat = catalog();
        let mut m = ItemModule::new(cat.clone());
        m.add(&cat[0], 5);
        m.add(&cat[2], 9);

        let mut w = Writes::new();
        BlockModule::write(&m, &mut w);
        let bytes = w.into_bytes();

        // 2 entries -> count short (2), then (id, amount) pairs.
        assert_eq!(bytes.len(), 2 + 2 * (2 + 4));

        let mut m2 = ItemModule::new(cat.clone());
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m2, &mut r, false);
        assert_eq!(m2.total(), 14);
        assert_eq!(m2.get(&cat[0]), 5);
        assert_eq!(m2.get(&cat[2]), 9);
        assert!(r.is_empty());
    }

    #[test]
    fn legacy_read_uses_bytes() {
        let cat = catalog();
        let mut w = Writes::new();
        w.b(1); // count
        w.b(2); // item id as unsigned byte
        w.i(3); // amount
        let bytes = w.into_bytes();

        let mut m = ItemModule::new(cat.clone());
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m, &mut r, true);
        assert_eq!(m.total(), 3);
        assert_eq!(m.get(&cat[2]), 3);
    }

    #[test]
    fn flow_rate_after_enough_polls() {
        arc::util::Time::set_internal_time(0.0);
        let cat = catalog();
        let mut m = ItemModule::new(cat.clone());

        for _ in 0..(ItemModule::FLOW_WINDOW_SIZE + 2) {
            arc::util::Time::set_internal_time(arc::util::Time::time() as f64 + ItemModule::FLOW_POLL_INTERVAL as f64);
            m.update_flow();
            m.handle_flow(&cat[0], 2);
        }

        // 2 items per 10 ticks = 12 items/s
        assert!((m.get_flow_rate(&cat[0]) - 12.0).abs() < 1e-4);
        assert!(m.has_flow_item(&cat[0]));
        m.stop_flow();
        assert_eq!(m.get_flow_rate(&cat[0]), -1.0);
    }
}
