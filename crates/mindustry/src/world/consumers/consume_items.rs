//! Mirrors `mindustry.world.consumers.ConsumeItems`.

use std::sync::Arc;

use crate::ctype::Content;
use crate::r#type::{Item, ItemStack};
use crate::world::building::Building;
use crate::world::Block;

use super::consume::{one, Consume, ConsumeBase};

/// Consumes a fixed list of item stacks per craft.
#[derive(Debug, Clone)]
pub struct ConsumeItems {
    pub base: ConsumeBase,
    pub items: Vec<ItemStack>,
    /// `Consume.multiplier`; defaults to 1.
    pub multiplier: fn(&Building) -> f32,
}

impl ConsumeItems {
    pub fn new(items: Vec<ItemStack>) -> Self {
        ConsumeItems { base: ConsumeBase::default(), items, multiplier: one }
    }

    /// Java `new ConsumeItems(new ItemStack[]{new ItemStack(item, amount)})`.
    pub fn single(item: Arc<Item>, amount: i32) -> Self {
        ConsumeItems::new(vec![ItemStack::new(item, amount)])
    }
}

impl Consume for ConsumeItems {
    fn base(&self) -> &ConsumeBase {
        &self.base
    }

    fn apply(&self, block: &mut Block) {
        block.has_items = true;
        block.accepts_items = true;
        for stack in &self.items {
            block.set_item_filter(stack.item.id() as usize);
        }
    }

    fn trigger(&self, build: &mut Building) {
        let mult = (self.multiplier)(build);
        for stack in &self.items {
            if let Some(items) = &mut build.items {
                items.remove(&stack.item, (stack.amount as f32 * mult).round() as i32);
            }
        }
    }

    fn efficiency(&self, build: &Building) -> f32 {
        let mult = (self.multiplier)(build);
        if build.consume_trigger_valid()
            || build
                .items
                .as_ref()
                .map(|items| items.has_stacks_mult(&self.items, mult))
                .unwrap_or(false)
        {
            1.0
        } else {
            0.0
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}