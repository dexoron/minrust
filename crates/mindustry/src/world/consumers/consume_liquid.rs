//! Mirrors `mindustry.world.consumers.ConsumeLiquidBase`, `ConsumeLiquid` and
//! `ConsumeLiquids`.

use std::sync::Arc;

use crate::ctype::Content;
use crate::r#type::{Liquid, LiquidStack};
use crate::world::building::Building;
use crate::world::Block;

use super::consume::{one, Consume, ConsumeBase};

/// `ConsumeLiquidBase` — the amount used per frame.
#[derive(Debug, Clone, Copy)]
pub struct ConsumeLiquidBase {
    pub base: ConsumeBase,
    pub amount: f32,
}

impl ConsumeLiquidBase {
    pub fn new(amount: f32) -> Self {
        ConsumeLiquidBase { base: ConsumeBase::default(), amount }
    }
}

/// A single-liquid consumer (`ConsumeLiquid`).
#[derive(Debug, Clone)]
pub struct ConsumeLiquid {
    pub base: ConsumeBase,
    /// Amount used per frame.
    pub amount: f32,
    pub liquid: Arc<Liquid>,
    pub multiplier: fn(&Building) -> f32,
}

impl ConsumeLiquid {
    pub fn new(liquid: Arc<Liquid>, amount: f32) -> Self {
        ConsumeLiquid { base: ConsumeBase::default(), amount, liquid, multiplier: one }
    }

    /// `ConsumeLiquidBase.consumes(Liquid)`.
    pub fn consumes(&self, liquid: &Arc<Liquid>) -> bool {
        Arc::ptr_eq(liquid, &self.liquid)
    }
}

impl Consume for ConsumeLiquid {
    fn base(&self) -> &ConsumeBase {
        &self.base
    }

    fn apply(&self, block: &mut Block) {
        block.has_liquids = true;
        block.set_liquid_filter(self.liquid.id() as usize);
    }

    fn update(&self, build: &mut Building) {
        let mult = (self.multiplier)(build);
        let amount = self.amount * build.edelta() * mult;
        if let Some(liquids) = &mut build.liquids {
            liquids.remove(&self.liquid, amount);
        }
    }

    fn efficiency(&self, build: &Building) -> f32 {
        let mult = (self.multiplier)(build);
        let ed = build.edelta() * build.efficiency_scale();
        if ed <= 0.00000001 {
            return 0.0;
        }
        let has = build
            .liquids
            .as_ref()
            .map(|l| l.get(&self.liquid))
            .unwrap_or(0.0);
        (has / (self.amount * ed * mult)).min(1.0)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// A multi-liquid consumer (`ConsumeLiquids`).
#[derive(Debug, Clone)]
pub struct ConsumeLiquids {
    pub base: ConsumeBase,
    pub liquids: Vec<LiquidStack>,
    pub multiplier: fn(&Building) -> f32,
}

impl ConsumeLiquids {
    pub fn new(liquids: Vec<LiquidStack>) -> Self {
        ConsumeLiquids { base: ConsumeBase::default(), liquids, multiplier: one }
    }
}

impl Consume for ConsumeLiquids {
    fn base(&self) -> &ConsumeBase {
        &self.base
    }

    fn apply(&self, block: &mut Block) {
        block.has_liquids = true;
        for stack in &self.liquids {
            block.set_liquid_filter(stack.liquid.id() as usize);
        }
    }

    fn update(&self, build: &mut Building) {
        let mult = (self.multiplier)(build);
        let edelta = build.edelta();
        if let Some(liquids) = &mut build.liquids {
            for stack in &self.liquids {
                liquids.remove(&stack.liquid, stack.amount * edelta * mult);
            }
        }
    }

    fn efficiency(&self, build: &Building) -> f32 {
        let mult = (self.multiplier)(build);
        let ed = build.edelta() * build.efficiency_scale();
        if ed <= 0.00000001 {
            return 0.0;
        }
        let mut min = 1.0f32;
        for stack in &self.liquids {
            let has = build
                .liquids
                .as_ref()
                .map(|l| l.get(&stack.liquid))
                .unwrap_or(0.0);
            min = min.min(has / (stack.amount * ed * mult));
        }
        min
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::world::modules::LiquidModule;
    use arc::util::Time;

    fn setup() -> (Arc<Liquid>, Building) {
        let mut loader = ContentLoader::new();
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let water = liquids.water.clone();

        let mut block = Block::new("consumer");
        block.update = true;
        block.has_liquids = true;
        block.liquid_capacity = 20.0;
        block.init_block();

        let mut build = Building::create(
            0,
            Arc::new(block),
            crate::game::team(1).clone(),
            0,
            0,
            0,
            Arc::new(Vec::new()),
            Arc::new(vec![liquids.water.clone(), liquids.slag.clone()]),
        );
        build.liquids = Some(LiquidModule::new(build.liquids.as_ref().unwrap().catalog().clone()));
        build.efficiency = 1.0;
        (water, build)
    }

    #[test]
    fn single_liquid_consumption_and_efficiency() {
        Time::set_delta(1.0);
        let (water, mut build) = setup();
        let consumer = ConsumeLiquid::new(water.clone(), 0.5);

        // No liquid -> no efficiency.
        assert_eq!(consumer.efficiency(&build), 0.0);

        build.liquids.as_mut().unwrap().add(&water, 10.0);
        // edelta == 1, so a 0.5/tick consumer with 10 units is capped at 1.
        assert_eq!(consumer.efficiency(&build), 1.0);

        build.liquids.as_mut().unwrap().set(&water, 0.25);
        assert!((consumer.efficiency(&build) - 0.5).abs() < 1e-6);

        consumer.update(&mut build);
        assert!((build.liquids.as_ref().unwrap().get(&water) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn multi_liquid_takes_the_minimum() {
        Time::set_delta(1.0);
        let (water, mut build) = setup();
        let mut loader = ContentLoader::new();
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);

        let consumer = ConsumeLiquids::new(vec![
            LiquidStack::new(water.clone(), 0.5),
            LiquidStack::new(liquids.slag.clone(), 1.0),
        ]);

        build.liquids.as_mut().unwrap().add(&water, 10.0);
        build.liquids.as_mut().unwrap().add(&liquids.slag.clone(), 0.25);
        assert!((consumer.efficiency(&build) - 0.25).abs() < 1e-6);

        consumer.update(&mut build);
        assert!((build.liquids.as_ref().unwrap().get(&water) - 9.5).abs() < 1e-6);
        assert_eq!(build.liquids.as_ref().unwrap().get(&liquids.slag), 0.0);
    }
}