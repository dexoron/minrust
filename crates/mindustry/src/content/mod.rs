//! Mirrors `mindustry.type.ItemStack` and friends for content definitions.
//!
//! `Items`, `Liquids` and other content classes in Java use static fields and
//! constructor side effects. Here each becomes a struct of `Arc` handles filled
//! in by a `load` function that registers everything with a [`ContentLoader`].

pub mod items;
pub mod liquids;
pub mod status_effects;
