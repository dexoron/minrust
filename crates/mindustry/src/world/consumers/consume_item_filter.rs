//! Mirrors `mindustry.world.consumers.ConsumeItemFilter`.

use std::sync::Arc;

use crate::ctype::Content;
use crate::r#type::Item;
use crate::world::building::Building;
use crate::world::Block;

use super::consume::{Consume, ConsumeBase};

/// `ConsumeItemFilter.filter` — implemented as a boxed predicate so consumers
/// stay `Send + Sync`.
pub type ItemFilter = dyn Fn(&Arc<Item>) -> bool + Send + Sync;

/// Consumes one item matching a filter per craft (e.g. generators).
pub struct ConsumeItemFilter {
    pub base: ConsumeBase,
    pub filter: Arc<ItemFilter>,
    pub catalog: Arc<Vec<Arc<Item>>>,
}

impl ConsumeItemFilter {
    pub fn new(catalog: Arc<Vec<Arc<Item>>>, filter: Arc<ItemFilter>) -> Self {
        ConsumeItemFilter { base: ConsumeBase::default(), filter, catalog }
    }

    /// `ConsumeItemFilter.getConsumed(Building)`.
    pub fn get_consumed(&self, build: &Building) -> Option<Arc<Item>> {
        let items = build.items.as_ref()?;
        self.catalog
            .iter()
            .find(|item| items.has(item) && (self.filter)(item))
            .cloned()
    }
}

impl std::fmt::Debug for ConsumeItemFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConsumeItemFilter").field("base", &self.base).finish()
    }
}

impl Consume for ConsumeItemFilter {
    fn base(&self) -> &ConsumeBase {
        &self.base
    }

    fn apply(&self, block: &mut Block) {
        block.has_items = true;
        block.accepts_items = true;
        for item in self.catalog.iter() {
            if (self.filter)(item) {
                block.set_item_filter(item.id() as usize);
            }
        }
    }

    fn trigger(&self, build: &mut Building) {
        if let Some(item) = self.get_consumed(build) {
            if let Some(items) = &mut build.items {
                items.remove(&item, 1);
            }
        }
    }

    fn efficiency(&self, build: &Building) -> f32 {
        if build.consume_trigger_valid() || self.get_consumed(build).is_some() {
            1.0
        } else {
            0.0
        }
    }

    fn efficiency_multiplier(&self, build: &Building) -> f32 {
        // `ConsumeItemFilter.itemEfficiencyMultiplier(Item)` returns 1; only
        // specialized filters (e.g. flammable) override it.
        match self.get_consumed(build) {
            Some(_) => 1.0,
            None => 0.0,
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;

    #[test]
    fn filter_selects_items() {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let catalog = Arc::new(vec![items.copper.clone(), items.coal.clone()]);
        let consumer = ConsumeItemFilter::new(
            catalog.clone(),
            Arc::new(|item: &Arc<Item>| item.flammability > 0.0),
        );
        // Coal is flammable; copper is not.
        assert!((consumer.filter)(&items.coal));
        assert!(!(consumer.filter)(&items.copper));
    }
}