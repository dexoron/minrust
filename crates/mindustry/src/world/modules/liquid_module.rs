//! Mirrors `mindustry.world.modules.LiquidModule`.
//!
//! Java indexes a global `content.liquids()` array; here the liquid catalog is
//! an `Arc<Vec<Arc<Liquid>>>` shared by every module, like [`ItemModule`].
//!
//! Java keeps the flow-rate caches in **static** fields (only the most recently
//! polled module has valid display values). They are per-module here, matching
//! the [`ItemModule`] port.
//!
//! [`ItemModule`]: super::ItemModule

use std::sync::Arc;

use arc::math::WindowedMean;
use arc::structs::Bits;
use arc::util::Interval;
use arc::util::io::{Reads, Writes};

use crate::ctype::Content;
use crate::r#type::Liquid;

use super::block_module::BlockModule;

/// Consumes `(liquid, amount)` pairs.
pub type LiquidConsumer<'a> = dyn FnMut(&Arc<Liquid>, f32) + 'a;
/// Computes a value for a `(liquid, amount)` pair.
pub type LiquidCalculator<'a> = dyn Fn(&Arc<Liquid>, f32) -> f32 + 'a;

/// A module holding fluid amounts.
#[derive(Clone, Debug)]
pub struct LiquidModule {
    catalog: Arc<Vec<Arc<Liquid>>>,
    liquids: Vec<f32>,
    current: usize,

    flow: Option<Vec<WindowedMean>>,
    cache_sums: Vec<f32>,
    display_flow: Vec<f32>,
    cache_bits: Bits,
    flow_timer: Interval,
}

impl LiquidModule {
    /// Total number of samples of flow rate that are taken.
    pub const FLOW_WINDOW_SIZE: usize = 6;
    /// Interval between which samples are added to the window, in ticks.
    pub const FLOW_POLL_INTERVAL: f32 = 10.0;
    /// Visual refresh rate of the value, in ticks.
    pub const FLOW_VISUAL_REFRESH_INTERVAL: f32 = 15.0;

    /// Creates an empty module over the given liquid catalog.
    pub fn new(catalog: Arc<Vec<Arc<Liquid>>>) -> Self {
        let len = catalog.len();
        LiquidModule {
            catalog,
            liquids: vec![0.0; len],
            current: 0,
            flow: None,
            cache_sums: vec![0.0; len],
            display_flow: vec![-1.0; len],
            cache_bits: Bits::new(),
            flow_timer: Interval::with_capacity(2),
        }
    }

    /// A module with no liquids.
    pub fn empty() -> Self {
        LiquidModule::new(Arc::new(Vec::new()))
    }

    pub fn catalog(&self) -> &Arc<Vec<Arc<Liquid>>> {
        &self.catalog
    }

    pub fn update_flow(&mut self) {
        if !self.flow_timer.get_at(1, Self::FLOW_POLL_INTERVAL) {
            return;
        }

        let len = self.catalog.len();
        if self.liquids.len() != len {
            self.liquids.resize(len, 0.0);
        }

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

    /// The current liquid's flow rate in units/s; any value < 0 means not ready.
    pub fn get_flow_rate(&self, liquid: &Arc<Liquid>) -> f32 {
        match (&self.flow, self.display_flow.get(liquid.id() as usize)) {
            (Some(_), Some(rate)) => rate * 60.0,
            _ => -1.0,
        }
    }

    pub fn has_flow_liquid(&self, liquid: &Arc<Liquid>) -> bool {
        self.flow.is_some() && self.cache_bits.get(liquid.id() as usize)
    }

    /// Last received or loaded liquid. Only valid for modules with one liquid.
    pub fn current(&self) -> &Arc<Liquid> {
        &self.catalog[self.current]
    }

    pub fn reset(&mut self, liquid: &Arc<Liquid>, amount: f32) {
        self.liquids.fill(0.0);
        self.liquids[liquid.id() as usize] = amount;
        self.current = liquid.id() as usize;
    }

    pub fn set(&mut self, liquid: &Arc<Liquid>, amount: f32) {
        if amount >= self.liquids[self.current] {
            self.current = liquid.id() as usize;
        }
        self.liquids[liquid.id() as usize] = amount;
    }

    pub fn current_amount(&self) -> f32 {
        self.liquids[self.current]
    }

    pub fn get(&self, liquid: &Arc<Liquid>) -> f32 {
        self.liquids[liquid.id() as usize]
    }

    pub fn clear(&mut self) {
        self.liquids.fill(0.0);
    }

    pub fn add(&mut self, liquid: &Arc<Liquid>, amount: f32) {
        let id = liquid.id() as usize;
        self.liquids[id] += amount;
        self.current = id;

        if self.flow.is_some() {
            self.cache_sums[id] += amount.max(0.0);
        }
    }

    pub fn handle_flow(&mut self, liquid: &Arc<Liquid>, amount: f32) {
        if self.flow.is_some() {
            self.cache_sums[liquid.id() as usize] += amount.max(0.0);
        }
    }

    pub fn remove(&mut self, liquid: &Arc<Liquid>, amount: f32) {
        // Cap to prevent negative removal.
        let id = liquid.id() as usize;
        let amount = (-amount).max(-self.liquids[id]);
        self.add(liquid, amount);
    }

    pub fn each(&self, mut cons: impl FnMut(&Arc<Liquid>, f32)) {
        for (i, &amount) in self.liquids.iter().enumerate() {
            if amount > 0.0 {
                cons(&self.catalog[i], amount);
            }
        }
    }

    pub fn sum(&self, calc: impl Fn(&Arc<Liquid>, f32) -> f32) -> f32 {
        let mut sum = 0.0;
        for (i, &amount) in self.liquids.iter().enumerate() {
            if amount > 0.0 {
                sum += calc(&self.catalog[i], amount);
            }
        }
        sum
    }

    pub fn check_array_capacity(&mut self, size: usize) {
        if self.liquids.len() != size {
            self.liquids.resize(size, 0.0);
        }
        self.flow = None;
        self.cache_sums = vec![0.0; size];
        self.display_flow = vec![-1.0; size];
    }
}

impl BlockModule for LiquidModule {
    /// Mirrors `LiquidModule.write`: only non-zero liquids, as `(short id, float amount)`.
    fn write(&self, write: &mut Writes) {
        let amount = self.liquids.iter().filter(|&&n| n > 0.0).count();
        write.s(amount as i32);

        for (i, &count) in self.liquids.iter().enumerate() {
            if count > 0.0 {
                write.s(i as i32);
                write.f(count);
            }
        }
    }

    /// Mirrors `LiquidModule.read(read, legacy)`: legacy uses unsigned-byte
    /// counts and ids, current format uses shorts.
    fn read(&mut self, read: &mut Reads<'_>, legacy: bool) {
        self.liquids.fill(0.0);
        let count = if legacy { read.ub() } else { read.s() as i32 };

        for _ in 0..count {
            let liquid_id = if legacy { read.ub() } else { read.s() as i32 };
            let amount = read.f();
            if liquid_id >= 0 && (liquid_id as usize) < self.liquids.len() {
                let id = liquid_id as usize;
                self.liquids[id] = amount;
                if amount > self.liquids[self.current] {
                    self.current = id;
                }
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
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;

    fn catalog() -> Arc<Vec<Arc<Liquid>>> {
        let mut loader = ContentLoader::new();
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        Arc::new(vec![
            liquids.water.clone(),
            liquids.slag.clone(),
            liquids.oil.clone(),
        ])
    }

    #[test]
    fn add_remove_and_current() {
        let cat = catalog();
        let mut m = LiquidModule::new(cat.clone());

        assert_eq!(m.current_amount(), 0.0);
        m.add(&cat[0], 0.5);
        m.add(&cat[1], 0.25);
        assert_eq!(m.get(&cat[0]), 0.5);
        assert_eq!(m.get(&cat[1]), 0.25);
        assert_eq!(m.current().id(), cat[1].id());
        assert_eq!(m.current_amount(), 0.25);

        // `set` only changes the current liquid when the amount is not smaller.
        m.set(&cat[0], 0.1);
        assert_eq!(m.current().id(), cat[1].id());
        m.set(&cat[0], 0.75);
        assert_eq!(m.current().id(), cat[0].id());

        // Removing more than present clamps to zero.
        m.remove(&cat[1], 10.0);
        assert_eq!(m.get(&cat[1]), 0.0);
        assert_eq!(m.current().id(), cat[1].id());

        m.reset(&cat[2], 2.0);
        assert_eq!(m.get(&cat[0]), 0.0);
        assert_eq!(m.get(&cat[2]), 2.0);
        assert_eq!(m.current().id(), cat[2].id());

        let mut sum = 0.0;
        m.each(|_, amount| sum += amount);
        assert_eq!(sum, 2.0);
        assert_eq!(m.sum(|_, amount| amount * 2.0), 4.0);

        m.clear();
        assert_eq!(m.current_amount(), 0.0);
        assert_eq!(LiquidModule::empty().catalog().len(), 0);
    }

    #[test]
    fn write_and_read_roundtrip() {
        let cat = catalog();
        let mut m = LiquidModule::new(cat.clone());
        m.add(&cat[0], 0.5);
        m.add(&cat[2], 1.25);

        let mut w = Writes::new();
        BlockModule::write(&m, &mut w);
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 2 + 2 * (2 + 4));

        let mut m2 = LiquidModule::new(cat.clone());
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m2, &mut r, false);
        assert_eq!(m2.get(&cat[0]), 0.5);
        assert_eq!(m2.get(&cat[2]), 1.25);
        assert_eq!(m2.current().id(), cat[2].id());
        assert!(r.is_empty());
    }

    #[test]
    fn legacy_read_uses_bytes() {
        let cat = catalog();
        let mut w = Writes::new();
        w.b(1); // count
        w.b(1); // liquid id as unsigned byte
        w.f(3.5); // amount
        let bytes = w.into_bytes();

        let mut m = LiquidModule::new(cat.clone());
        let mut r = Reads::new(&bytes);
        BlockModule::read(&mut m, &mut r, true);
        assert_eq!(m.get(&cat[1]), 3.5);
        assert_eq!(m.current().id(), cat[1].id());
    }

    #[test]
    fn flow_rate_after_enough_polls() {
        arc::util::Time::set_internal_time(0.0);
        let cat = catalog();
        let mut m = LiquidModule::new(cat.clone());

        for _ in 0..(LiquidModule::FLOW_WINDOW_SIZE + 2) {
            arc::util::Time::set_internal_time(
                arc::util::Time::time() as f64 + LiquidModule::FLOW_POLL_INTERVAL as f64,
            );
            m.update_flow();
            m.handle_flow(&cat[0], 2.0);
        }

        // 2 units per 10 ticks = 12 units/s
        assert!((m.get_flow_rate(&cat[0]) - 12.0).abs() < 1e-4);
        assert!(m.has_flow_liquid(&cat[0]));
        m.stop_flow();
        assert_eq!(m.get_flow_rate(&cat[0]), -1.0);
    }
}