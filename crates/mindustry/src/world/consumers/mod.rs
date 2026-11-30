//! Mirrors `mindustry.world.consumers` (the ported consumers).

pub mod consume;
pub mod consume_item_filter;
pub mod consume_items;
pub mod consume_liquid;
pub mod consume_power;

pub use consume::{one, Consume, ConsumeBase, ConsumeBase as Base};
pub use consume_item_filter::{ConsumeItemFilter, ItemFilter};
pub use consume_items::ConsumeItems;
pub use consume_liquid::{ConsumeLiquid, ConsumeLiquidBase, ConsumeLiquids};
pub use consume_power::{consume_power, consume_power_buffered, ConsumePower};
