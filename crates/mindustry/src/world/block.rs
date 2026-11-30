//! Mirrors `mindustry.world.Block` — **partial**.
//!
//! Only the data that the ported simulation needs is present. Drawing (regions,
//! icons, bars), UI/editor config, item/liquid consumer filtering and
//! serialization are TODO. Power consumer data and the fields used by
//! [`Building`](super::Building) are present.
//!
//! Subclasses ported so far: [`Floor`].

use std::any::Any;

use arc::graphics::Color;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};
use crate::entities::effect::Effect;
use crate::entities::BulletType;
use crate::graphics::CacheLayer;
use crate::r#type::{Category, ItemStack, Liquid, StatusEffect};
use crate::world::consumers::ConsumePower;
use crate::VARS_TILESIZE;
use std::sync::Arc;

/// A block. Partial port of `Block`.
#[derive(Debug)]
pub struct Block {
    base: ContentBase,
    pub name: String,
    pub localized_name: String,

    // --- placement / shape ---
    /// Whether this block should be drawn/updated as a wall layer
    /// (`Block.cacheLayer`; `isStatic()` is `cacheLayer == walls`).
    pub cache_layer: CacheLayer,
    /// Multiblock size (in tiles).
    pub size: i32,
    /// Multiblock offset (`Block.offset`), set by `init_block`.
    pub offset: f32,
    /// Iteration offset for multiblocks (`Block.sizeOffset`), set by `init_block`.
    pub size_offset: i32,
    /// Whether this block fills its whole tile when rendered (`Block.fillsTile`).
    pub fills_tile: bool,
    /// Whether this block can be darkened even if synthetic (`Block.forceDark`).
    pub force_dark: bool,
    /// Whether this block's tile `data` is saved (`Block.saveData`).
    pub save_data: bool,
    /// Number of timer intervals this block uses (`Block.timers`).
    pub timers: i32,
    /// Whether this block can be replaced in all cases (`Block.alwaysReplace`).
    pub always_replace: bool,
    /// Whether this block can ever be replaced (`Block.replaceable`).
    pub replaceable: bool,
    /// Whether this logic block is privileged (`Block.privileged`).
    pub privileged: bool,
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
    /// Whether this block consumes power (`Block.consumesPower`, default true).
    pub consumes_power: bool,
    /// Whether this block produces power (`Block.outputsPower`).
    pub outputs_power: bool,
    /// Whether this block can conduct power without being a consumer/producer.
    pub conductive_power: bool,
    /// Whether this block blocks power connections (`Block.insulated`).
    pub insulated: bool,
    /// Whether this block has any (ported) consumers (`Block.hasConsumers`).
    pub has_consumers: bool,
    /// The power consumer, if any (`Block.consPower`).
    pub cons_power: Option<ConsumePower>,
    /// Whether this block updates even when disabled (`Block.noUpdateDisabled`).
    pub no_update_disabled: bool,
    /// Power produced per tick at full efficiency (`PowerGenerator.powerProduction`).
    pub power_production: f32,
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

            cache_layer: CacheLayer::Normal,
            size: 1,
            offset: 0.0,
            size_offset: 0,
            fills_tile: true,
            force_dark: false,
            save_data: false,
            timers: 0,
            always_replace: false,
            replaceable: true,
            privileged: false,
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
            consumes_power: true,
            outputs_power: false,
            conductive_power: false,
            insulated: false,
            has_consumers: false,
            cons_power: None,
            no_update_disabled: false,
            power_production: 0.0,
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

    /// Mirrors the size-dependent part of `Block.init()`/`afterPatch()`:
    /// computes `offset`, `sizeOffset` and the default `health`.
    ///
    /// Call this after all block fields are configured (before wrapping in
    /// `Arc`), analogous to `Liquid::setup`.
    pub fn init_block(&mut self) {
        self.offset = ((self.size + 1) % 2) as f32 * VARS_TILESIZE / 2.0;
        self.size_offset = -((self.size - 1) / 2);

        if self.health == -1 {
            let mut round = false;
            if self.scaled_health < 0.0 {
                self.scaled_health = 40.0;
                let mut scaling = 1.0;
                for stack in &self.requirements {
                    scaling += stack.item.health_scaling;
                }
                self.scaled_health *= scaling;
                round = true;
            }

            let value = (self.size * self.size) as f32 * self.scaled_health;
            self.health = if round {
                arc::math::Mathf::round_fstep(value, 5.0) as i32
            } else {
                value as i32
            };
        }
    }

    /// `Block.isStatic()` — walls are cached and never have buildings.
    pub fn is_static(&self) -> bool {
        self.cache_layer == CacheLayer::Walls
    }

    /// `Block.isMultiblock()`.
    pub fn is_multiblock(&self) -> bool {
        self.size > 1
    }

    /// `Block.hasBuilding()`.
    pub fn has_building(&self) -> bool {
        self.destructible || self.update
    }

    /// `Block.isAir()` — air is always content id 0.
    pub fn is_air(&self) -> bool {
        self.id() == 0
    }

    /// `Block.isDarkened(Tile)` (the default `checkForceDark` returns
    /// `forceDark`; subclasses may override this later).
    pub fn is_darkened(&self) -> bool {
        self.solid && ((!self.synthetic() && self.fills_tile) || self.force_dark)
    }

    /// Called after this block is placed/removed on a tile (`Block.blockChanged`).
    pub fn block_changed(&self, _tile: &super::Tile) {}

    /// Health of a placed building (`Block.health` when set, else `scaledHealth`).
    pub fn computed_health(&self) -> f32 {
        if self.health > 0 {
            self.health as f32
        } else {
            let scaled = if self.scaled_health < 0.0 { 40.0 } else { self.scaled_health };
            scaled * (self.size * self.size) as f32
        }
    }

    /// Mirrors `Block.canPlaceOn(Tile, Team, int)`; the team/world checks of
    /// subclasses are not ported, so this is `true` like the base class.
    pub fn can_place_on_tile(&self) -> bool {
        true
    }

    /// Whether this block can be placed on `floor` (simplified: no team/world).
    pub fn can_place_on(&self, floor_is_liquid: bool) -> bool {
        self.placeable_on && (!floor_is_liquid || self.placeable_liquid)
    }

    /// Mirrors `Block.consumePower(float)`: installs a power consumer and marks
    /// the block as powered.
    pub fn consume_power(&mut self, power_per_tick: f32) {
        self.cons_power = Some(ConsumePower::new(power_per_tick, 0.0, false));
        self.has_power = true;
        self.has_consumers = true;
    }

    /// Mirrors `Block.consumePowerBuffered(float)`.
    pub fn consume_power_buffered(&mut self, capacity: f32) {
        self.cons_power = Some(ConsumePower::new(0.0, capacity, true));
        self.has_power = true;
        self.has_consumers = true;
    }

    /// `Block.outputsItems()` — true if this block outputs items.
    pub fn outputs_items(&self) -> bool {
        self.has_items
    }

    /// `Block.synthetic()` — true for blocks that update or can be destroyed.
    pub fn synthetic(&self) -> bool {
        self.update || self.destructible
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
/// data behind an `Arc` (shared with the tiles that use it) and forwards
/// `Content` to it.
#[derive(Debug)]
pub struct Floor {
    pub block: Arc<Block>,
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
    /// Whether an overlay floor may be placed on this one (`Floor.supportsOverlay`).
    pub supports_overlay: bool,
    /// Whether this floor may be used as an overlay (`supportsBeingOverlaid`).
    pub supports_being_overlaid: bool,
    /// Whether units can draw shadows over this (`Floor.canShadow`).
    pub can_shadow: bool,
    /// Whether this overlay needs a solid surface (`Floor.needsSurface`).
    pub needs_surface: bool,
    /// If true, cores can be placed on this floor (`allowCorePlacement`).
    pub allow_core_placement: bool,
    /// If true, this ore may be placed on walls (`wallOre`).
    pub wall_ore: bool,
    /// Whether this ore generates in maps by default (`oreDefault`).
    pub ore_default: bool,
    /// Ore generation scale (`Floor.oreScale`).
    pub ore_scale: f32,
    /// Ore generation threshold (`Floor.oreThreshold`).
    pub ore_threshold: f32,
}

impl Floor {
    pub fn new(name: impl Into<String>) -> Self {
        let mut block = Block::new(name);
        block.solid = false;
        // `Floor(String)` constructor defaults.
        block.placeable_liquid = true;
        // Air has no overlay, so this only affects real floors later.
        Floor::from_block(block)
    }

    /// Builds a floor from an already-configured [`Block`].
    pub fn from_block(block: Block) -> Self {
        Floor {
            block: Arc::new(block),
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
            supports_overlay: false,
            supports_being_overlaid: true,
            can_shadow: true,
            needs_surface: true,
            allow_core_placement: false,
            wall_ore: false,
            ore_default: false,
            ore_scale: 24.0,
            ore_threshold: 0.828,
        }
    }

    /// Mutable access to the underlying block (panics if it is already shared).
    pub fn block_mut(&mut self) -> &mut Block {
        Arc::get_mut(&mut self.block).expect("floor block is already shared")
    }

    /// Mirrors `Floor.hasSurface()`: `!isLiquid && !solid`.
    pub fn has_surface(&self) -> bool {
        !self.is_liquid && !self.block.solid
    }

    /// Mirrors `Floor.damages()`: damage taken or a damaging status.
    pub fn damages(&self) -> bool {
        self.damage_taken > 0.0
            || self.status.as_ref().map(|s| s.damage > 0.0).unwrap_or(false)
    }

    /// Alias kept for callers that used the earlier name.
    pub fn hurts(&self) -> bool {
        self.damages()
    }

    /// Whether this floor is deep enough to drown units.
    pub fn is_deep(&self) -> bool {
        self.drown_time > 0.0
    }

    /// Called when this floor is assigned to a tile (`Floor.floorChanged`).
    pub fn floor_changed(&self, _tile: &super::Tile) {}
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
        let mut f = Floor::new("stone");
        // `hasSurface()` is `!isLiquid && !solid`; plain floors are not solid.
        assert!(f.has_surface());
        assert!(!f.hurts());
        assert!(!f.is_deep());

        f.is_liquid = true;
        f.drown_time = 30.0;
        f.liquid_drop = None;
        assert!(!f.has_surface());
        assert!(f.is_deep());

        let mut stone_block = Block::new("stone");
        stone_block.solid = true;
        let stone = Floor::from_block(stone_block);
        // `hasSurface()` is `!isLiquid && !solid`.
        assert!(!stone.has_surface());

        let mut magma = Floor::new("magma");
        magma.damage_taken = 0.5;
        assert!(magma.damages() && magma.hurts());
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
