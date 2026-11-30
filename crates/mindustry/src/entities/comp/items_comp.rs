//! Mirrors `mindustry.entities.comp.ItemsComp`; generated interface `Itemsc`.
//!
//! Java's `stack` is always an `ItemStack` (its no-arg constructor defaults to
//! copper, "to prevent nulls" for serialization). The Rust port stores
//! `Option<ItemStack>` where `None` means "no item, amount 0"; every accessor
//! below is equivalent for the `amount > 0` paths that upstream actually reads.

use std::sync::Arc;

use arc::math::Mathf;

use crate::ctype::Content;
use crate::r#type::{Item, ItemStack};

use super::pos_comp::Posc;

/// Item interface (generated `Itemsc`).
pub trait Itemsc: Posc {
    fn item_comp(&self) -> &ItemsComp;
    fn item_comp_mut(&mut self) -> &mut ItemsComp;

    /// Abstract in Java; normally `type.itemCapacity`.
    fn item_capacity(&self) -> i32;

    /// Java `ItemsComp.update()` (the item portion).
    fn update_items(&mut self) {
        let cap = self.item_capacity();
        {
            let c = self.item_comp_mut();
            if let Some(stack) = &mut c.stack {
                stack.amount = Mathf::clamp(stack.amount, 0, cap);
            }
        }
        let target = Mathf::num(self.has_item()) as f32;
        let t = Mathf::lerp_delta(self.item_comp().item_time, target, 0.05);
        self.item_comp_mut().item_time = t;
    }

    fn item(&self) -> Option<&Arc<Item>> {
        self.item_comp().stack.as_ref().map(|s| &s.item)
    }

    fn clear_item(&mut self) {
        if let Some(stack) = &mut self.item_comp_mut().stack {
            stack.amount = 0;
        }
    }

    fn accepts_item(&self, item: &Arc<Item>) -> bool {
        if !self.has_item() {
            return true;
        }
        let stack = self.item_comp().stack.as_ref().unwrap();
        same_item(&stack.item, item) && stack.amount + 1 <= self.item_capacity()
    }

    fn has_item(&self) -> bool {
        self.item_comp().stack.as_ref().map(|s| s.amount > 0).unwrap_or(false)
    }

    fn add_item(&mut self, item: &Arc<Item>) {
        self.add_item_amount(item, 1);
    }

    fn add_item_amount(&mut self, item: &Arc<Item>, amount: i32) {
        let cap = self.item_capacity();
        let c = self.item_comp_mut();
        match &mut c.stack {
            Some(stack) if same_item(&stack.item, item) => stack.amount += amount,
            _ => {
                let mut stack = ItemStack::new(item.clone(), amount);
                stack.amount = stack.amount.min(cap).max(0);
                c.stack = Some(stack);
            }
        }
        if let Some(stack) = &mut c.stack {
            stack.amount = Mathf::clamp(stack.amount, 0, cap);
        }
    }

    fn max_accepted(&self, item: &Arc<Item>) -> i32 {
        match &self.item_comp().stack {
            Some(stack) if !same_item(&stack.item, item) && stack.amount > 0 => 0,
            Some(stack) => self.item_capacity() - stack.amount,
            None => self.item_capacity(),
        }
    }
}

fn same_item(a: &Arc<Item>, b: &Arc<Item>) -> bool {
    a.id() == b.id()
}

/// The fields owned by `ItemsComp`.
#[derive(Clone, Debug, Default)]
pub struct ItemsComp {
    /// `None` = empty stack (Java's amount-0 stack that still names copper).
    pub stack: Option<ItemStack>,
    pub item_time: f32,
}

impl ItemsComp {
    pub fn new() -> Self {
        ItemsComp::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::ctype::ContentLoader;

    fn load() -> Items {
        let mut loader = ContentLoader::new();
        Items::load(&mut loader)
    }

    struct Demo {
        items: ItemsComp,
        capacity: i32,
    }

    impl Posc for Demo {
        fn get_x(&self) -> f32 {
            0.0
        }
        fn get_y(&self) -> f32 {
            0.0
        }
        fn set_xy(&mut self, _x: f32, _y: f32) {}
    }

    impl Itemsc for Demo {
        fn item_comp(&self) -> &ItemsComp {
            &self.items
        }
        fn item_comp_mut(&mut self) -> &mut ItemsComp {
            &mut self.items
        }
        fn item_capacity(&self) -> i32 {
            self.capacity
        }
    }

    fn demo(capacity: i32) -> Demo {
        Demo { items: ItemsComp::new(), capacity }
    }

    #[test]
    fn add_accept_and_capacity() {
        let items = load();
        let mut d = demo(10);

        assert!(!d.has_item());
        assert!(d.accepts_item(&items.copper));
        assert_eq!(d.max_accepted(&items.copper), 10);

        d.add_item(&items.copper);
        assert!(d.has_item());
        assert_eq!(d.item().unwrap().id(), items.copper.id());
        assert_eq!(d.max_accepted(&items.copper), 9);
        assert_eq!(d.max_accepted(&items.lead), 0);
        assert!(!d.accepts_item(&items.lead));

        d.add_item_amount(&items.copper, 100);
        assert_eq!(d.item_comp().stack.as_ref().unwrap().amount, 10);
        assert_eq!(d.max_accepted(&items.copper), 0);

        d.clear_item();
        assert!(!d.has_item());
        assert_eq!(d.max_accepted(&items.lead), 10);
    }

    #[test]
    fn adding_other_item_replaces_stack() {
        let items = load();
        let mut d = demo(5);

        d.add_item_amount(&items.copper, 3);
        d.add_item_amount(&items.lead, 2);
        assert_eq!(d.item().unwrap().id(), items.lead.id());
        assert_eq!(d.item_comp().stack.as_ref().unwrap().amount, 2);
    }

    #[test]
    fn update_clamps_and_lerps_item_time() {
        let items = load();
        let mut d = demo(4);
        d.items.stack = Some(ItemStack::new(items.copper.clone(), 10));

        d.update_items();
        assert_eq!(d.item_comp().stack.as_ref().unwrap().amount, 4);
        // lerpDelta(0, 1, 0.05) = 1 - 0.95 = 0.05
        assert!((d.item_comp().item_time - 0.05).abs() < 1e-6);
    }
}
