//! Mirrors `mindustry.world.modules`.

pub mod block_module;
pub mod item_module;
pub mod liquid_module;
pub mod power_module;

pub use block_module::BlockModule;
pub use item_module::ItemModule;
pub use liquid_module::{LiquidCalculator, LiquidConsumer, LiquidModule};
pub use power_module::PowerModule;
