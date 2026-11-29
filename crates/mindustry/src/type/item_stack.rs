//! Mirrors `mindustry.type.ItemStack`.

use std::cmp::Ordering;
use std::sync::Arc;

use arc::math::Mathf;

use super::Item;

/// A stack of an item and an amount.
#[derive(Clone, Debug)]
pub struct ItemStack {
    pub item: Arc<Item>,
    pub amount: i32,
}

impl ItemStack {
    pub const EMPTY: [ItemStack; 0] = [];

    pub fn new(item: Arc<Item>, amount: i32) -> Self {
        ItemStack { item, amount }
    }

    pub fn set(&mut self, item: Arc<Item>, amount: i32) -> &mut Self {
        self.item = item;
        self.amount = amount;
        self
    }

    pub fn copy(&self) -> ItemStack {
        ItemStack::new(self.item.clone(), self.amount)
    }

    pub fn equals(&self, other: &ItemStack) -> bool {
        Arc::ptr_eq(&self.item, &other.item) && self.amount == other.amount
    }

    pub fn mult(stacks: &[ItemStack], amount: f32) -> Vec<ItemStack> {
        stacks
            .iter()
            .map(|s| ItemStack::new(s.item.clone(), Mathf::round(s.amount as f32 * amount)))
            .collect()
    }

    /// Builds stacks from `(item, amount)` pairs.
    pub fn with(pairs: &[(Arc<Item>, i32)]) -> Vec<ItemStack> {
        pairs.iter().map(|(i, a)| ItemStack::new(i.clone(), *a)).collect()
    }

    pub fn copy_all(stacks: &[ItemStack]) -> Vec<ItemStack> {
        stacks.iter().map(|s| s.copy()).collect()
    }
}

impl PartialEq for ItemStack {
    fn eq(&self, other: &Self) -> bool {
        self.equals(other)
    }
}
impl Eq for ItemStack {}

impl PartialOrd for ItemStack {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ItemStack {
    fn cmp(&self, other: &Self) -> Ordering {
        self.item.cmp(&other.item)
    }
}

impl std::fmt::Display for ItemStack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.item.localized_name, self.amount)
    }
}
