//! Mirrors `mindustry.type.LiquidStack`.

use std::cmp::Ordering;
use std::sync::Arc;

use super::Liquid;

/// A stack of a liquid and an amount.
#[derive(Clone, Debug)]
pub struct LiquidStack {
    pub liquid: Arc<Liquid>,
    pub amount: f32,
}

impl LiquidStack {
    pub const EMPTY: [LiquidStack; 0] = [];

    pub fn new(liquid: Arc<Liquid>, amount: f32) -> Self {
        LiquidStack { liquid, amount }
    }

    pub fn set(&mut self, liquid: Arc<Liquid>, amount: f32) -> &mut Self {
        self.liquid = liquid;
        self.amount = amount;
        self
    }

    pub fn copy(&self) -> LiquidStack {
        LiquidStack::new(self.liquid.clone(), self.amount)
    }

    pub fn equals(&self, other: &LiquidStack) -> bool {
        Arc::ptr_eq(&self.liquid, &other.liquid) && self.amount == other.amount
    }

    pub fn mult(stacks: &[LiquidStack], amount: f32) -> Vec<LiquidStack> {
        stacks.iter().map(|s| LiquidStack::new(s.liquid.clone(), s.amount * amount)).collect()
    }

    /// Builds stacks from `(liquid, amount)` pairs.
    pub fn with(pairs: &[(Arc<Liquid>, f32)]) -> Vec<LiquidStack> {
        pairs.iter().map(|(l, a)| LiquidStack::new(l.clone(), *a)).collect()
    }
}

impl PartialEq for LiquidStack {
    fn eq(&self, other: &Self) -> bool {
        self.equals(other)
    }
}
impl Eq for LiquidStack {}

impl PartialOrd for LiquidStack {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for LiquidStack {
    fn cmp(&self, other: &Self) -> Ordering {
        self.liquid.cmp(&other.liquid)
    }
}

impl std::fmt::Display for LiquidStack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LiquidStack{{liquid={}, amount={}}}", self.liquid.localized_name, self.amount)
    }
}
