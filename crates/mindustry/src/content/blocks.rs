//! Mirrors `mindustry.content.Blocks` — **partial**.
//!
//! `air` must stay the first registered block so that `Block.isAir()`
//! (`id == 0`) matches Java. Buildable blocks are registered in Java's
//! declaration order (skipping blocks that are not ported yet).

use std::sync::Arc;

use crate::content::items::Items;
use crate::content::liquids::Liquids;
use crate::ctype::{ContentLoader, UnlockableContent};
use crate::world::blocks::defense::wall;
use crate::world::blocks::distribution::{conveyor, junction, overflow_gate, router, sorter};
use crate::world::blocks::liquid::{conduit, liquid_junction, liquid_router};
use crate::world::blocks::power::{
    battery, consume_generator, impact_reactor, nuclear_reactor, power_diode, power_node,
    power_source, power_void, solar_generator, thermal_generator,
};
use crate::world::blocks::production::{drill, generic_crafter, pump, solid_pump};
use crate::world::blocks::sandbox::{item_source, item_void, liquid_source, liquid_void};
use crate::world::blocks::storage::{core_block, storage_block, unloader};
use crate::world::{Block, Floor};

/// All blocks. Fields mirror the Java static fields for the original
/// distribution family; every registered block is also available through
/// [`Blocks::get`].
pub struct Blocks {
    pub air: Arc<Floor>,

    // --- distribution ---
    pub conveyor: Arc<Block>,
    pub junction: Arc<Block>,
    pub sorter: Arc<Block>,
    pub router: Arc<Block>,
    pub overflow_gate: Arc<Block>,

    /// Every block except `air`, in registration (= content id) order.
    pub all: Vec<Arc<Block>>,
}

impl Blocks {
    /// Creates `Blocks.air` (`AirBlock`) and registers every ported block.
    ///
    /// Items/liquids must be loaded first because several blocks reference
    /// them (fuels, outputs). Content ids are per-type, so loading items before
    /// blocks does not affect block ids.
    pub fn load(loader: &mut ContentLoader, items: &Items, liquids: &Liquids) -> Self {
        let mut air = Floor::new("air");
        air.block_mut().always_replace = true;
        air.block_mut().fills_tile = true;
        air.can_shadow = false;
        air.needs_surface = false;
        air.supports_overlay = false;
        air.block_mut().init_block();
        let air = Arc::new(air);

        loader.handle_content(air.clone());

        let mut all: Vec<Arc<Block>> = Vec::new();

        macro_rules! reg {
            ($block:expr) => {{
                let b = arc(loader, $block);
                all.push(b.clone());
                b
            }};
        }

        // --- crafting (Java 1041) ---
        let mut b = generic_crafter("graphite-press");
        b.size = 2;
        b.craft_time = 90.0;
        b.output_items = Some(vec![crate::r#type::ItemStack::new(
            items.graphite.clone(),
            1,
        )]);
        b.consume_item(items.coal.clone(), 2);
        reg!(b);
        let mut b = generic_crafter("silicon-smelter");
        b.size = 2;
        b.craft_time = 40.0;
        b.output_items = Some(vec![crate::r#type::ItemStack::new(
            items.silicon.clone(),
            1,
        )]);
        b.consume_items(vec![
            crate::r#type::ItemStack::new(items.coal.clone(), 1),
            crate::r#type::ItemStack::new(items.sand.clone(), 2),
        ]);
        b.consume_power(0.5);
        reg!(b);
        let mut b = generic_crafter("kiln");
        b.size = 2;
        b.craft_time = 30.0;
        b.output_items = Some(vec![crate::r#type::ItemStack::new(
            items.metaglass.clone(),
            1,
        )]);
        b.consume_items(vec![
            crate::r#type::ItemStack::new(items.lead.clone(), 1),
            crate::r#type::ItemStack::new(items.sand.clone(), 1),
        ]);
        b.consume_power(0.6);
        reg!(b);

        // --- defense walls (Java 1708) ---
        let mut w = wall("copper-wall");
        w.health = 80;
        reg!(w);
        let mut w = wall("copper-wall-large");
        w.size = 2;
        w.health = 320;
        reg!(w);
        let mut w = wall("titanium-wall");
        w.health = 110;
        reg!(w);
        let mut w = wall("titanium-wall-large");
        w.size = 2;
        w.health = 440;
        reg!(w);
        let mut w = wall("thorium-wall");
        w.health = 200;
        reg!(w);
        let mut w = wall("thorium-wall-large");
        w.size = 2;
        w.health = 800;
        reg!(w);

        // --- distribution (Java 2070) ---
        let mut b = conveyor("conveyor", 0.035, 5.0);
        b.health = 45;
        let conveyor = reg!(b);

        let mut b = junction("junction");
        b.health = 30;
        b.build_cost_multiplier = 3.0;
        let junction = reg!(b);

        let mut b = sorter("sorter");
        b.build_cost_multiplier = 3.0;
        let sorter = reg!(b);

        let mut b = router("router");
        b.build_cost_multiplier = 4.0;
        let router = reg!(b);

        let mut b = overflow_gate("overflow-gate", false);
        b.build_cost_multiplier = 3.0;
        let overflow_gate = reg!(b);

        reg!(unloader("unloader"));

        // --- pumps (Java 2299) ---
        let mut b = pump("mechanical-pump");
        b.pump_amount = 7.0 / 60.0;
        b.liquid_capacity = 20.0;
        reg!(b);
        let mut b = pump("rotary-pump");
        b.size = 2;
        b.pump_amount = 0.2;
        b.liquid_capacity = 80.0;
        reg!(b);
        let mut b = pump("impulse-pump");
        b.size = 3;
        b.pump_amount = 0.22;
        b.liquid_capacity = 200.0;
        reg!(b);

        // --- conduits (Java 2323) ---
        let mut b = conduit("conduit");
        b.liquid_capacity = 20.0;
        b.health = 45;
        reg!(b);
        let mut b = conduit("pulse-conduit");
        b.liquid_capacity = 40.0;
        b.health = 90;
        reg!(b);

        // --- liquid storage (Java 2346) ---
        let mut b = liquid_router("liquid-router");
        b.liquid_capacity = 120.0;
        reg!(b);
        let mut b = liquid_router("liquid-container");
        b.size = 2;
        b.liquid_capacity = 700.0;
        reg!(b);
        let mut b = liquid_router("liquid-tank");
        b.size = 3;
        b.liquid_capacity = 1800.0;
        b.health = 500;
        reg!(b);
        let mut b = liquid_junction("liquid-junction");
        b.liquid_capacity = 100.0;
        reg!(b);

        // --- power (Java 2483) ---
        let mut b = power_node("power-node");
        b.max_nodes = 10;
        b.laser_range = 6.0;
        b.under_bullets = true;
        reg!(b);
        let mut b = power_node("power-node-large");
        b.size = 2;
        b.max_nodes = 15;
        b.laser_range = 15.0;
        reg!(b);
        let mut b = power_node("surge-tower");
        b.size = 2;
        b.max_nodes = 2;
        b.laser_range = 40.0;
        reg!(b);

        reg!(power_diode("diode"));

        let mut b = battery("battery");
        b.consume_power_buffered(4000.0);
        b.base_explosiveness = 1.0;
        reg!(b);
        let mut b = battery("battery-large");
        b.size = 3;
        b.consume_power_buffered(50000.0);
        b.base_explosiveness = 5.0;
        reg!(b);

        // --- generators (Java 2523) ---
        let mut b = consume_generator("combustion-generator");
        b.power_production = 1.0;
        b.item_duration = 120.0;
        // Java uses `ConsumeItemFlammable`; the port consumes coal directly.
        b.consume_item(items.coal.clone(), 1);
        reg!(b);
        let mut b = thermal_generator("thermal-generator");
        b.power_production = 1.8;
        b.size = 2;
        reg!(b);
        let mut b = consume_generator("steam-generator");
        b.size = 2;
        b.power_production = 5.5;
        b.item_duration = 90.0;
        b.has_liquids = true;
        b.consume_liquid(liquids.water.clone(), 0.1);
        reg!(b);
        let mut b = solar_generator("solar-panel");
        b.power_production = 0.12;
        reg!(b);
        let mut b = solar_generator("solar-panel-large");
        b.size = 3;
        b.power_production = 1.6;
        reg!(b);
        let mut b = nuclear_reactor("thorium-reactor");
        b.size = 3;
        b.health = 1400;
        b.item_duration = 360.0;
        b.power_production = 15.0;
        b.fuel_item = Some(items.thorium.clone());
        b.consume_item(items.thorium.clone(), 1);
        reg!(b);
        let mut b = impact_reactor("impact-reactor");
        b.size = 4;
        b.health = 900;
        b.power_production = 130.0;
        b.item_duration = 140.0;
        b.liquid_capacity = 80.0;
        b.consume_power(25.0);
        b.consume_item(items.blast_compound.clone(), 1);
        b.consume_liquid(liquids.cryofluid.clone(), 0.25);
        reg!(b);

        // --- drills (Java 2884) ---
        let mut b = drill("mechanical-drill");
        b.tier = 2;
        b.drill_time = 600.0;
        b.size = 2;
        reg!(b);
        let mut b = drill("pneumatic-drill");
        b.tier = 3;
        b.drill_time = 400.0;
        b.size = 2;
        reg!(b);
        let mut b = drill("laser-drill");
        b.tier = 4;
        b.drill_time = 280.0;
        b.size = 3;
        reg!(b);
        let mut b = drill("blast-drill");
        b.tier = 5;
        b.drill_time = 280.0;
        b.size = 4;
        b.liquid_boost_intensity = 1.8;
        reg!(b);
        let mut b = solid_pump("water-extractor", liquids.water.clone());
        b.pump_amount = 0.11;
        b.size = 2;
        reg!(b);

        // --- cores (Java 3145) ---
        let mut b = core_block("core-shard");
        b.health = 1100;
        b.item_capacity = 4000;
        b.size = 3;
        reg!(b);
        let mut b = core_block("core-foundation");
        b.health = 3500;
        b.item_capacity = 9000;
        b.size = 4;
        reg!(b);
        let mut b = core_block("core-nucleus");
        b.health = 6000;
        b.item_capacity = 13000;
        b.size = 5;
        reg!(b);

        // --- storage (Java 3243) ---
        let mut b = storage_block("container");
        b.size = 2;
        b.item_capacity = 300;
        b.scaled_health = 55.0;
        reg!(b);
        let mut b = storage_block("vault");
        b.size = 3;
        b.item_capacity = 1000;
        b.scaled_health = 55.0;
        reg!(b);

        // --- sandbox (Java 6747) ---
        let mut b = power_source("power-source");
        b.power_production = 10000.0;
        reg!(b);
        reg!(power_void("power-void"));
        reg!(item_source("item-source"));
        reg!(item_void("item-void"));
        reg!(liquid_source("liquid-source"));
        reg!(liquid_void("liquid-void"));

        Blocks {
            air,
            conveyor,
            junction,
            sorter,
            router,
            overflow_gate,
            all,
        }
    }

    /// Looks a registered block up by content name.
    pub fn get(&self, name: &str) -> Option<&Arc<Block>> {
        self.all.iter().find(|b| b.name == name)
    }

    /// `Blocks.air.asFloor()` (Java `Block.asFloor`).
    pub fn air_floor(&self) -> Arc<Floor> {
        self.air.clone()
    }

    /// The air block used for empty tile slots (`Blocks.air` viewed as a
    /// `Block`).
    pub fn air_block(&self) -> Arc<crate::world::Block> {
        self.air.block.clone()
    }

    /// Name of the air block (used in tests/logging).
    pub fn air_name(&self) -> &str {
        self.air.localized_name()
    }
}

fn arc(loader: &mut ContentLoader, mut block: Block) -> Arc<Block> {
    block.init_block();
    let block = Arc::new(block);
    loader.handle_content(block.clone());
    block
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{Content, ContentType};
    use crate::world::World;

    fn load() -> (Blocks, ContentLoader) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks = Blocks::load(&mut loader, &items, &liquids);
        (blocks, loader)
    }

    #[test]
    fn air_is_first_block_and_is_air() {
        let (blocks, loader) = load();
        assert_eq!(blocks.air.id(), 0);
        assert!(blocks.air.block.is_air());
        assert!(blocks.air_block().is_air());
        assert!(!blocks.air.block.solid);
        assert!(blocks.air.block.always_replace);
        assert!(!blocks.air.can_shadow);
        assert_eq!(blocks.air_name(), "air");
        assert_eq!(
            loader.get_by(ContentType::Block).len(),
            blocks.all.len() + 1
        );
    }

    #[test]
    fn world_starts_full_of_air() {
        let (blocks, _) = load();
        let world = World::new(3, 3, blocks.air_floor());
        for tile in world.tiles.iter() {
            assert!(tile.block().is_air());
            assert!(tile.floor().block.is_air());
            assert!(tile.passable());
        }
    }

    #[test]
    fn blocks_register_in_java_order() {
        let (blocks, _) = load();
        assert_eq!(blocks.air.id(), 0);
        assert_eq!(blocks.conveyor.name, "conveyor");
        assert_eq!(blocks.conveyor.health, 45);
        assert_eq!(blocks.conveyor.item_capacity, 3);
        assert!(blocks.conveyor.rotate && blocks.conveyor.update);
        assert_eq!(blocks.junction.health, 30);
        assert_eq!(blocks.junction.buffer_capacity, 6);
        assert!(blocks.router.no_update_disabled);
        assert!(blocks.overflow_gate.instant_transfer);
        assert_eq!(blocks.overflow_gate.item_capacity, 0);

        // Walls are registered before distribution.
        let copper = blocks.get("copper-wall").unwrap();
        assert!(copper.id() < blocks.conveyor.id());
        assert!(copper.solid && copper.destructible);

        // The new families exist and are ordered by Java declaration blocks.
        let container = blocks.get("container").unwrap();
        let vault = blocks.get("vault").unwrap();
        assert_eq!(container.item_capacity, 300);
        assert_eq!(vault.item_capacity, 1000);
        assert!(blocks.get("thorium-reactor").unwrap().has_power);
        assert!(blocks.get("solar-panel").unwrap().outputs_power);
        assert!(blocks.get("mechanical-drill").is_some());
        assert!(blocks.get("conduit").is_some());
        assert!(blocks.get("liquid-junction").is_some());
        assert!(blocks.get("power-node").unwrap().is_power_node);
        assert_eq!(blocks.get("power-node").unwrap().max_nodes, 10);
        assert!(blocks.get("power-source").unwrap().is_power_source);
        assert!(blocks.get("item-source").is_some());
        assert!(blocks.get("liquid-void").is_some());

        // `all` is in strictly increasing id order.
        for pair in blocks.all.windows(2) {
            assert!(pair[0].id() < pair[1].id());
        }
    }
}