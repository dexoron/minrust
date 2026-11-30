//! Mirrors `mindustry.world.Block` — **partial**.
//!
//! Only the data that the ported simulation needs is present. Drawing (regions,
//! icons, bars), UI/editor config, power/liquid/item networks, `Building`
//! entities and serialization are TODO.
//!
//! Subclasses ported so far: [`Floor`].

use std::any::Any;

use arc::graphics::Color;
use arc::structs::ObjectSet;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};
use crate::entities::effect::Effect;
use crate::entities::BulletType;
use crate::r#type::{Category, ItemStack, Liquid, StatusEffect};
use std::sync::Arc;

/// A block. Partial port of `Block`.
#[derive(Debug)]
pub struct Block {
    base: ContentBase,
    pub name: String,
    pub localized_name: String,

    // --- placement / shape ---
    /// Multiblock size (in tiles).
    pub size: i32,
    /// Whether this block is solid.
    pub solid: bool,
    /// Whether this block *can* be solid.
    pub solidifes: bool,
    /// Whether this block can be placed on top of others.
    pub placeable_on: bool,
    /// Whether the player can place this by hand.
    pub placeable_player: bool,
    /// Whether this block can be placed on liquids.
    pub placeable_liquid: bool,
    /// Whether this block requires water to be placed.
    pub requires_water: bool,
    /// Whether this block can rotate.
    pub rotate: bool,
    /// Whether this block is breakable.
    pub breakable: bool,
    /// Whether this block is destructible.
    pub destructible: bool,
    /// Whether this block has a tile entity that updates.
    pub update: bool,
    /// Whether bullets pass through this block.
    pub under_bullets: bool,
    /// Whether this block absorbs lasers.
    pub absorb_lasers: bool,

    // --- combat ---
    /// Health per square tile; multiplied by `size * size`. Overridden by `health`.
    pub scaled_health: f32,
    /// Building health; `-1` to use `scaled_health`.
    pub health: i32,
    /// Damage absorption, similar to unit armor.
    pub armor: f32,
    /// Base block explosiveness.
    pub base_explosiveness: f32,
    /// Bullet spawned when destroyed.
    pub destroy_bullet: Option<Arc<BulletType>>,
    /// Team of the destroyed bullet comes from the block's team.
    pub destroy_bullet_same_team: bool,

    // --- items / liquids ---
    /// If true, buildings have an `ItemModule`.
    pub has_items: bool,
    /// If true, buildings have a `LiquidModule`.
    pub has_liquids: bool,
    /// If true, buildings have a `PowerModule`.
    pub has_power: bool,
    /// Maximum items this block can carry (usually per item type).
    pub item_capacity: i32,
    /// Maximum total liquids when `has_liquids`.
    pub liquid_capacity: f32,
    /// Whether this block outputs items.
    pub outputs_liquid: bool,
    /// Item this block drops (drills).
    pub item_drop: Option<Arc<crate::r#type::Item>>,
    /// Liquid used for lighting.
    pub light_liquid: Option<Arc<Liquid>>,

    // --- build data ---
    /// Cost of constructing this block.
    pub requirements: Vec<ItemStack>,
    /// Category in build menu.
    pub category: Category,
    /// Time to build, in ticks; `<0` is derived.
    pub build_time: f32,
    /// Multiplier for building speed.
    pub build_cost_multiplier: f32,

    // --- visuals ---
    pub map_color: Color,
    pub outline_color: Color,
    pub light_color: Color,
    /// Clip size; `<0` to compute.
    pub clip_size: f32,

    // --- effects ---
    /// Effects are optional: `None` means `Fx.none`.
    pub place_effect: Option<Arc<Effect>>,
    pub break_effect: Option<Arc<Effect>>,
    pub destroy_effect: Option<Arc<Effect>>,
}

impl Block {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Block {
            base: ContentBase::new(),
            localized_name: name.clone(),
            name,

            size: 1,
            solid: false,
            solidifes: false,
            placeable_on: true,
            placeable_player: true,
            placeable_liquid: false,
            requires_water: false,
            rotate: false,
            breakable: false,
            destructible: false,
            update: false,
            under_bullets: false,
            absorb_lasers: false,

            scaled_health: -1.0,
            health: -1,
            armor: 0.0,
            base_explosiveness: 0.0,
            destroy_bullet: None,
            destroy_bullet_same_team: false,

            has_items: false,
            has_liquids: false,
            has_power: false,
            item_capacity: 10,
            liquid_capacity: -1.0,
            outputs_liquid: false,
            item_drop: None,
            light_liquid: None,

            requirements: Vec::new(),
            category: Category::Distribution,
            build_time: -1.0,
            build_cost_multiplier: 1.0,

            map_color: Color::new(0.0, 0.0, 0.0, 1.0),
            outline_color: Color::value_of("404049"),
            light_color: Color::WHITE,
            clip_size: -1.0,

            place_effect: None,
            break_effect: None,
            destroy_effect: None,
        }
    }

    /// Health of a placed building (`Block.health` when set, else `scaledHealth`).
    pub fn computed_health(&self) -> f32 {
        if self.health > 0 {
            self.health as f32
        } else {
            let scaled = if self.scaled_health < 0.0 { 40.0 } else { self.scaled_health };
            scaled * (self.size * self.size) as f32
        }
    }

    /// Whether this block can be placed on `floor` (simplified: no team/world).
    pub fn can_place_on(&self, floor_is_liquid: bool) -> bool {
        self.placeable_on && (!floor_is_liquid || self.placeable_liquid)
    }

    /// `Block.outputsItems()`.
    pub fn outputs_items(&self) -> bool {
        false // set by transport blocks once ported
    }

    /// `Block.synthetic()` — true for blocks that are never placed by players.
    pub fn synthetic(&self) -> bool {
        !self.placeable_player
    }
}

impl Content for Block {
    fn content_type(&self) -> ContentType {
        ContentType::Block
    }
    fn id(&self) -> i16 {
        self.base.id()
    }
    fn set_id(&self, id: i16) {
        self.base.set_id(id);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_mappable(&self) -> Option<&dyn MappableContent> {
        Some(self)
    }
    fn is_removed(&self) -> bool {
        self.base.removed()
    }
}

impl MappableContent for Block {
    fn name(&self) -> &str {
        &self.name
    }
}

impl UnlockableContent for Block {
    fn localized_name(&self) -> &str {
        &self.localized_name
    }
    fn description(&self) -> Option<&str> {
        None
    }
    fn always_unlocked(&self) -> bool {
        false
    }
    fn unlocked(&self) -> bool {
        true
    }
    fn unlock(&self) {}
    fn lock(&self) {}
}

/// Mirrors `mindustry.world.blocks.environment.Floor`.
///
/// Java extends `Block`; Rust has no inheritance, so a `Floor` owns its block
/// data and forwards `Content` to it.
#[derive(Debug)]
pub struct Floor {
    pub block: Block,
    /// Edge fallback, used mainly for ores.
    pub edge: String,
    /// Multiplies unit velocity when walked on.
    pub speed_multiplier: f32,
    /// Multiplies unit drag when walked on.
    pub drag_multiplier: f32,
    /// Damage taken per tick on this tile.
    pub damage_taken: f32,
    /// Ticks to drown here; 0 to disable.
    pub drown_time: f32,
    /// Status effect applied while walking (`None` == `StatusEffects.none`).
    pub status: Option<Arc<StatusEffect>>,
    /// Intensity of the applied status effect.
    pub status_duration: f32,
    /// Liquid that drops from this block (pumps).
    pub liquid_drop: Option<Arc<Liquid>>,
    /// Multiplier for pumped liquids.
    pub liquid_multiplier: f32,
    /// Whether this floor is liquid.
    pub is_liquid: bool,
    /// Opacity of the liquid overlay.
    pub overlay_alpha: f32,
    /// Shallow-water generation flag.
    pub shallow: bool,
    /// Cache for `hasSurface()`.
    is_surface: bool,
}

impl Floor {
    pub fn new(name: impl Into<String>) -> Self {
        let mut block = Block::new(name);
        block.solid = false;
        Floor {
            block,
            edge: "stone".to_string(),
            speed_multiplier: 1.0,
            drag_multiplier: 1.0,
            damage_taken: 0.0,
            drown_time: 0.0,
            status: None,
            status_duration: 60.0,
            liquid_drop: None,
            liquid_multiplier: 1.0,
            is_liquid: false,
            overlay_alpha: 0.65,
            shallow: false,
            is_surface: false,
        }
    }

    /// Mirrors `Floor.hasSurface()`: solid floors count as surface, liquids do not.
    pub fn has_surface(&self) -> bool {
        self.is_surface || (!self.is_liquid && self.block.solid)
    }

    /// Whether this floor damages units standing on it.
    pub fn hurts(&self) -> bool {
        self.damage_taken > 0.0
            || self.status.as_ref().map(|s| s.damage > 0.0).unwrap_or(false)
    }

    /// Whether this floor is deep enough to drown units.
    pub fn is_deep(&self) -> bool {
        self.drown_time > 0.0
    }
}

impl Content for Floor {
    fn content_type(&self) -> ContentType {
        ContentType::Block
    }
    fn id(&self) -> i16 {
        self.block.base.id()
    }
    fn set_id(&self, id: i16) {
        self.block.base.set_id(id);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_mappable(&self) -> Option<&dyn MappableContent> {
        Some(self)
    }
    fn is_removed(&self) -> bool {
        self.block.base.removed()
    }
}

impl MappableContent for Floor {
    fn name(&self) -> &str {
        &self.block.name
    }
}

impl UnlockableContent for Floor {
    fn localized_name(&self) -> &str {
        &self.block.localized_name
    }
    fn description(&self) -> Option<&str> {
        None
    }
    fn always_unlocked(&self) -> bool {
        false
    }
    fn unlocked(&self) -> bool {
        true
    }
    fn unlock(&self) {}
    fn lock(&self) {}
}

/// Unused import guard (Java's `ObjectSet` usage is for `Attributes`).
#[allow(dead_code)]
type Unused = ObjectSet<i16>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::ContentLoader;

    #[test]
    fn block_defaults_match_java() {
        let b = Block::new("conveyor");
        assert_eq!(b.size, 1);
        assert_eq!(b.item_capacity, 10);
        assert_eq!(b.liquid_capacity, -1.0);
        assert_eq!(b.build_time, -1.0);
        assert_eq!(b.health, -1);
        assert_eq!(b.category, Category::Distribution);
        assert!(b.placeable_on && b.placeable_player);
        assert!(!b.solid && !b.breakable && !b.update);
        assert!(b.synthetic() == false);
    }

    #[test]
    fn computed_health_uses_scale_and_size() {
        let mut b = Block::new("wall");
        b.size = 2;
        // default scaledHealth = -1 -> 40, times size^2
        assert_eq!(b.computed_health(), 160.0);

        b.health = 500;
        assert_eq!(b.computed_health(), 500.0);

        b.health = -1;
        b.scaled_health = 50.0;
        assert_eq!(b.computed_health(), 200.0);
    }

    #[test]
    fn floors_report_liquid_and_surface() {
        let mut f = Floor::new("water");
        assert!(!f.has_surface());
        assert!(!f.hurts());
        assert!(!f.is_deep());

        f.is_liquid = true;
        f.drown_time = 30.0;
        f.liquid_drop = None;
        assert!(!f.has_surface());
        assert!(f.is_deep());

        let mut stone = Floor::new("stone");
        stone.block.solid = true;
        assert!(stone.has_surface());

        let mut magma = Floor::new("magma");
        magma.damage_taken = 0.5;
        assert!(magma.hurts());
    }

    #[test]
    fn blocks_register_in_order() {
        let mut loader = ContentLoader::new();
        let a = Arc::new(Block::new("a"));
        let f = Arc::new(Floor::new("b"));
        loader.handle_content(a.clone());
        loader.handle_content(f.clone());
        assert_eq!(a.id(), 0);
        assert_eq!(f.id(), 1);
        assert_eq!(loader.get_by(ContentType::Block).len(), 2);
        assert_eq!(loader.get_by_name(ContentType::Block, "b").unwrap().id(), 1);
    }
}
