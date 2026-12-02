//! Mirrors the `Building` entity generated from
//! `mindustry.entities.comp.BuildingComp`.
//!
//! Only the simulation-relevant parts are ported: creation state, the item /
//! liquid / power modules, proximity, health/team and the base handler methods.
//! Rendering, UI/config, payloads, logic and the indexer are documented TODOs.
//!
//! There is no global `Vars.world`, so operations that touch the world
//! (proximity, destruction, power graph) live on
//! [`World`](crate::world::World) and take a [`BuildId`]. A building is stored
//! in the world's building arena and `Tile::build` holds its [`BuildId`].

use std::sync::Arc;

use arc::math::Mathf;
use arc::math::geom::Point2;
use arc::util::Time;

use crate::entities::comp::{
    Entityc, HealthComp, Healthc, PosComp, Posc, TeamComp, Teamc, TimerComp, Timerc,
};
use crate::game::Team;
use crate::r#type::{Item, Liquid};
use crate::world::Block;
use crate::world::modules::{ItemModule, LiquidModule, PowerModule};
use crate::VARS_TILESIZE;

/// Stable index of a building in the world's building arena.
pub type BuildId = u32;

/// Java's `recentDamageTime` constant.
pub const RECENT_DAMAGE_TIME: f32 = 60.0 * 5.0;

fn is_power_consumer(cons: &Arc<dyn crate::world::consumers::Consume>) -> bool {
    cons.as_any()
        .downcast_ref::<crate::world::consumers::ConsumePower>()
        .is_some()
}

/// A building entity.
#[derive(Debug)]
pub struct Building {
    // --- ECS data ---
    added: bool,
    pub id: BuildId,
    pub pos: PosComp,
    pub health: HealthComp,
    pub team: TeamComp,
    pub timer: TimerComp,

    // --- BuildingComp data ---
    pub block: Arc<Block>,
    pub tile_x: i16,
    pub tile_y: i16,
    pub rotation: i32,

    pub enabled: bool,
    /// Base efficiency; takes the minimum value of all consumers.
    pub efficiency: f32,
    /// Same as efficiency, but for optional consumers only.
    pub optional_efficiency: f32,
    /// The efficiency this block *would* have if `should_consume()` was true.
    pub potential_efficiency: f32,
    /// Whether there are any consumers (aside from power) with efficiency > 0.
    pub should_consume_power: bool,

    pub dead: bool,
    pub was_damaged: bool,
    pub last_damage_time: f32,
    pub time_scale: f32,
    pub time_scale_duration: f32,
    /// Power generator production efficiency (`GeneratorBuild.productionEfficiency`).
    pub production_efficiency: f32,

    pub items: Option<ItemModule>,
    pub liquids: Option<LiquidModule>,
    pub power: Option<PowerModule>,

    /// Adjacent buildings of the same team (`BuildingComp.proximity`).
    pub proximity: Vec<BuildId>,
    /// Cyclic dump index (`BuildingComp.cdump`).
    pub cdump: usize,
    /// Accumulator for `dumpAccumulate()`.
    pub dump_accum: f32,
    /// Block-specific building state (`BuildingComp` subclasses).
    pub data: crate::world::blocks::data::BuildData,
}

impl Building {
    /// Sets up all necessary variables (`BuildingComp.create()`), without
    /// adding the building to any group.
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: BuildId,
        block: Arc<Block>,
        team: Arc<Team>,
        tile_x: i32,
        tile_y: i32,
        rotation: i32,
        item_catalog: Arc<Vec<Arc<Item>>>,
        liquid_catalog: Arc<Vec<Arc<Liquid>>>,
    ) -> Self {
        let data = (block.data_factory)(&block);
        let mut health = HealthComp::new();
        let max = block.computed_health();
        health.max_health = max;
        health.health = max;

        let mut pos = PosComp::new();
        // `init()` calls `set(tile.drawx(), tile.drawy())`.
        pos.set(
            block.offset + tile_x as f32 * VARS_TILESIZE,
            block.offset + tile_y as f32 * VARS_TILESIZE,
        );

        let items = if block.has_items {
            Some(ItemModule::new(item_catalog))
        } else {
            None
        };
        let liquids = if block.has_liquids {
            Some(LiquidModule::new(liquid_catalog))
        } else {
            None
        };

        Building {
            added: false,
            id,
            pos,
            health,
            team: TeamComp::new(team),
            timer: TimerComp {
                timer: arc::util::Interval::with_capacity(block.timers.max(0) as usize),
            },
            block,
            tile_x: tile_x as i16,
            tile_y: tile_y as i16,
            rotation: Mathf::mod_i(rotation, 4),
            enabled: true,
            efficiency: 0.0,
            optional_efficiency: 0.0,
            potential_efficiency: 0.0,
            should_consume_power: false,
            dead: false,
            was_damaged: false,
            last_damage_time: -RECENT_DAMAGE_TIME,
            time_scale: 1.0,
            time_scale_duration: 0.0,
            // Non-updating producers (nodes, sources, sandbox) run at full
            // efficiency; generators ramp up from zero in `updateTile`.
            production_efficiency: 1.0,
            items,
            liquids,
            power: None,
            proximity: Vec::new(),
            cdump: 0,
            dump_accum: 0.0,
            data,
        }
    }

    /// `BuildingComp.getProgressIncrease(float)`.
    pub fn get_progress_increase(&self, base_time: f32) -> f32 {
        1.0 / base_time * self.edelta()
    }

    /// `BuildingComp.put(Item)` — check whether a nearby block accepts.
    pub fn can_dump(&self, _to: &Building, _item: &Arc<Item>) -> bool {
        true
    }

    /// `BuildingComp.getLiquidDestination(Building, Liquid)` — base returns self.
    pub fn get_liquid_destination(&self, _from: &Building, _liquid: &Arc<Liquid>) -> BuildId {
        self.id
    }

    /// `BuildingComp.canDumpLiquid(Building, Liquid)`.
    pub fn can_dump_liquid(&self, _to: &Building, _liquid: &Arc<Liquid>) -> bool {
        true
    }

    /// `BuildingComp.incrementDump(int)`.
    pub fn increment_dump(&mut self, prox: usize) {
        if prox != 0 {
            self.cdump = (self.cdump + 1) % prox;
        }
    }

    /// `BuildingComp.pos()` — the packed center tile position.
    pub fn tile_pos(&self) -> i32 {
        Point2::pack(self.tile_x as i32, self.tile_y as i32)
    }

    pub fn worldx(&self) -> f32 {
        self.tile_x as f32 * VARS_TILESIZE
    }

    pub fn worldy(&self) -> f32 {
        self.tile_y as f32 * VARS_TILESIZE
    }

    /// `BuildingComp.rotdeg()`.
    pub fn rotdeg(&self) -> f32 {
        self.rotation as f32 * 90.0
    }

    /// `BuildingComp.timeScale()`.
    pub fn time_scale(&self) -> f32 {
        self.time_scale
    }

    /// `BuildingComp.delta()` — scaled delta.
    pub fn delta(&self) -> f32 {
        Time::delta() * self.time_scale
    }

    /// `BuildingComp.edelta()` — efficiency * delta.
    pub fn edelta(&self) -> f32 {
        self.efficiency * self.delta()
    }

    /// `BuildingComp.shouldConsume()` — block overrides that only need the
    /// building's own state are dispatched here.
    pub fn should_consume(&self) -> bool {
        match &self.data {
            crate::world::blocks::data::BuildData::GenericCrafter(_) => {
                if let Some(outputs) = &self.block.output_items {
                    if let Some(items) = &self.items {
                        for output in outputs {
                            if items.get(&output.item) + output.amount > self.block.item_capacity {
                                return false;
                            }
                        }
                    }
                }
                if let Some(output_liquids) = &self.block.output_liquids {
                    if !self.block.ignore_liquid_fullness {
                        if let Some(liquids) = &self.liquids {
                            let mut all_full = true;
                            for output in output_liquids {
                                if liquids.get(&output.liquid) >= self.block.liquid_capacity - 0.001 {
                                    if !self.block.dump_extra_liquid {
                                        return false;
                                    }
                                } else {
                                    all_full = false;
                                }
                            }
                            if all_full {
                                return false;
                            }
                        }
                    }
                }
                self.enabled
            }
            crate::world::blocks::data::BuildData::Drill(data) => {
                let total = self.items.as_ref().map(|i| i.total()).unwrap_or(0);
                total < self.block.item_capacity && self.enabled && data.dominant_item.is_some()
            }
            crate::world::blocks::data::BuildData::Pump(data) => {
                let Some(drop) = &data.liquid_drop else {
                    return false;
                };
                let current = self.liquids.as_ref().map(|l| l.get(drop)).unwrap_or(0.0);
                current < self.block.liquid_capacity - 0.01 && self.enabled
            }
            crate::world::blocks::data::BuildData::SolidPump(_) => {
                let Some(result) = &self.block.pump_result else {
                    return false;
                };
                let current = self.liquids.as_ref().map(|l| l.get(result)).unwrap_or(0.0);
                current < self.block.liquid_capacity - 0.01
            }
            _ => self.enabled,
        }
    }

    /// `BuildingComp.productionValid()`.
    pub fn production_valid(&self) -> bool {
        true
    }

    /// `BuildingComp.consumeTriggerValid()`.
    pub fn consume_trigger_valid(&self) -> bool {
        matches!(
            &self.data,
            crate::world::blocks::data::BuildData::ConsumeGenerator(d) if d.generate_time > 0.0
        )
    }

    /// `BuildingComp.getPowerProduction()`.
    ///
    /// `PowerGenerator.getPowerProduction()` is
    /// `enabled ? powerProduction * productionEfficiency : 0`; sandbox
    /// `PowerSource` ignores the efficiency and returns `powerProduction`.
    pub fn get_power_production(&self) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        if self.block.is_power_source {
            self.block.power_production
        } else {
            self.block.power_production * self.production_efficiency
        }
    }

    /// `BuildingComp.conductsTo(Building)`.
    pub fn conducts_to(&self, _other: &Building) -> bool {
        !self.block.insulated
    }

    /// `BuildingComp.checkSolid()`.
    pub fn check_solid(&self) -> bool {
        false
    }

    /// `BuildingComp.canUnload()`.
    pub fn can_unload(&self) -> bool {
        self.block.unloadable
    }

    /// `BuildingComp.allowUpdate()` — the rules/env checks are not ported.
    pub fn allow_update(&self) -> bool {
        self.team.team.id != 0
    }

    /// `BuildingComp.inMapArea()` — TODO(rules): map limit rectangle.
    pub fn in_map_area(&self) -> bool {
        true
    }

    /// `BuildingComp.efficiencyScale()`.
    pub fn efficiency_scale(&self) -> f32 {
        1.0
    }

    /// `BuildingComp.updateEfficiencyMultiplier()`.
    pub fn update_efficiency_multiplier(&mut self) {
        let scale = self.efficiency_scale();
        self.efficiency *= scale;
        self.optional_efficiency *= scale;
    }

    /// `BuildingComp.updateConsumption()` for the consumers ported so far
    /// (power only). Other [`Consume`](crate::world::consumers) subclasses are
    /// a TODO; they plug into the same min-efficiency loop.
    pub fn update_consumption(&mut self) {
        if !self.block.has_consumers {
            self.potential_efficiency = if self.enabled && self.production_valid() {
                1.0
            } else {
                0.0
            };
            self.efficiency = if self.should_consume() {
                self.potential_efficiency
            } else {
                0.0
            };
            self.optional_efficiency = self.efficiency;
            self.should_consume_power = true;
            self.update_efficiency_multiplier();
            return;
        }

        if !self.enabled {
            self.potential_efficiency = 0.0;
            self.efficiency = 0.0;
            self.optional_efficiency = 0.0;
            self.should_consume_power = false;
            return;
        }

        let update = self.should_consume() && self.production_valid();
        let mut min_efficiency = 1.0f32;

        self.efficiency = 1.0;
        self.optional_efficiency = 1.0;
        self.should_consume_power = true;

        // First pass: minimum efficiency of any non-optional consumer.
        for cons in &self.block.non_optional_consumers {
            let result = cons.efficiency(self);
            // The power consumer itself does not gate `shouldConsumePower`.
            if !is_power_consumer(cons) && result <= 0.0000001 {
                self.should_consume_power = false;
            }
            min_efficiency = min_efficiency.min(result);
        }

        // Optional consumers only affect `optionalEfficiency`.
        for cons in &self.block.optional_consumers {
            self.optional_efficiency = self.optional_efficiency.min(cons.efficiency(self));
        }

        self.efficiency = min_efficiency;
        self.optional_efficiency = self.optional_efficiency.min(min_efficiency);
        self.potential_efficiency = self.efficiency;

        if !update {
            self.efficiency = 0.0;
            self.optional_efficiency = 0.0;
        }

        self.update_efficiency_multiplier();

        // Second pass: update every consumer based on efficiency.
        if update && self.efficiency > 0.0 {
            let consumers = self.block.update_consumers.clone();
            for cons in consumers {
                cons.update(self);
            }
        }
    }

    /// `BuildingComp.updateTile()` — base no-op.
    pub fn update_tile(&mut self) {}

    /// `BuildingComp.consume()` — triggers every consumer (power is a no-op,
    /// items/liquids are removed).
    pub fn consume(&mut self) {
        let consumers = self.block.consumers.clone();
        for cons in consumers {
            cons.trigger(self);
        }
    }

    /// `BuildingComp.update()`.
    pub fn update_building(&mut self) {
        self.time_scale_duration -= Time::delta();
        if self.time_scale_duration <= 0.0 {
            self.time_scale = 1.0;
        }

        self.update_consumption();

        if self.enabled || !self.block.no_update_disabled {
            self.update_tile();
        }
    }

    /// `BuildingComp.checkAllowUpdate()`.
    pub fn check_allow_update(&mut self) {
        if !self.allow_update() {
            self.enabled = false;
        }
    }

    /// `BuildingComp.wasRecentlyDamaged()`.
    pub fn was_recently_damaged(&self) -> bool {
        self.last_damage_time + RECENT_DAMAGE_TIME >= Time::time()
    }

    /// `BuildingComp.acceptItem(Building, Item)`.
    pub fn accept_item(&self, _source: &Building, item: &Arc<Item>) -> bool {
        match &self.items {
            Some(items) => {
                self.block.consumes_item(item)
                    && items.get(item) < self.get_maximum_accepted(item)
            }
            None => false,
        }
    }

    /// `BuildingComp.handleItem(Building, Item)`.
    pub fn handle_item(&mut self, _source: &Building, item: &Arc<Item>) {
        if let Some(items) = &mut self.items {
            items.add(item, 1);
        }
    }

    /// `BuildingComp.acceptLiquid(Building, Liquid)`.
    pub fn accept_liquid(&self, _source: &Building, liquid: &Arc<Liquid>) -> bool {
        self.block.has_liquids && self.block.consumes_liquid(liquid)
    }

    /// `BuildingComp.handleLiquid(Building, Liquid, float)`.
    pub fn handle_liquid(&mut self, _source: &Building, liquid: &Arc<Liquid>, amount: f32) {
        if let Some(liquids) = &mut self.liquids {
            liquids.add(liquid, amount);
        }
    }

    /// `BuildingComp.getMaximumAccepted(Item)`.
    pub fn get_maximum_accepted(&self, _item: &Arc<Item>) -> i32 {
        self.block.item_capacity
    }

    /// `BuildingComp.acceptStack(Item, int, Teamc)`.
    pub fn accept_stack(
        &self,
        item: &Arc<Item>,
        amount: i32,
        source_team: Option<&Arc<Team>>,
    ) -> i32 {
        // `acceptItem(self(), item)` is only reachable for a building; the
        // caller passes `self` in Java, so mirror that with a local check.
        let accept = match &self.items {
            Some(items) => {
                self.block.consumes_item(item)
                    && items.get(item) < self.get_maximum_accepted(item)
            }
            None => false,
        };
        if accept
            && self.block.has_items
            && source_team.map(|t| Arc::ptr_eq(t, &self.team.team)).unwrap_or(true)
        {
            (self.get_maximum_accepted(item) - self.items.as_ref().unwrap().get(item)).min(amount)
        } else {
            0
        }
    }

    /// `BuildingComp.removeStack(Item, int)`.
    pub fn remove_stack(&mut self, item: &Arc<Item>, amount: i32) -> i32 {
        match &mut self.items {
            Some(items) => {
                let amount = amount.min(items.get(item));
                items.remove(item, amount);
                amount
            }
            None => 0,
        }
    }

    /// `BuildingComp.handleStack(Item, int, Teamc)`.
    pub fn handle_stack(&mut self, item: &Arc<Item>, amount: i32) {
        if let Some(items) = &mut self.items {
            items.add(item, amount);
        }
    }

    /// `BuildingComp.relativeTo(Building)`.
    pub fn relative_to_building(&self, other: &Building) -> i8 {
        if (self.pos.x - other.pos.x).abs() > (self.pos.y - other.pos.y).abs() {
            if self.pos.x <= other.pos.x - 1.0 {
                return 0;
            }
            if self.pos.x >= other.pos.x + 1.0 {
                return 2;
            }
        } else {
            if self.pos.y <= other.pos.y - 1.0 {
                return 1;
            }
            if self.pos.y >= other.pos.y + 1.0 {
                return 3;
            }
        }
        -1
    }

    /// `BuildingComp.relativeTo(int, int)` — `tile.absoluteRelativeTo`.
    pub fn relative_to_xy(&self, cx: i32, cy: i32) -> i8 {
        let x = self.tile_x as f32;
        let y = self.tile_y as f32;
        let cx = cx as f32;
        let cy = cy as f32;

        if self.block.size % 2 == 1 {
            if (x - cx).abs() > (y - cy).abs() {
                if x <= cx - 1.0 {
                    return 0;
                }
                if x >= cx + 1.0 {
                    return 2;
                }
            } else {
                if y <= cy - 1.0 {
                    return 1;
                }
                if y >= cy + 1.0 {
                    return 3;
                }
            }
        } else if (x - cx + 0.5).abs() > (y - cy + 0.5).abs() {
            if x + 0.5 <= cx - 1.0 {
                return 0;
            }
            if x + 0.5 >= cx + 1.0 {
                return 2;
            }
        } else {
            if y + 0.5 <= cy - 1.0 {
                return 1;
            }
            if y + 0.5 >= cy + 1.0 {
                return 3;
            }
        }
        -1
    }

    /// `BuildingComp.onProximityAdded()` — the power graph hook lives on
    /// [`World`](crate::world::World).
    pub fn on_proximity_added(&mut self) {}

    /// `BuildingComp.onProximityUpdate()`.
    pub fn on_proximity_update(&mut self) {}

    /// `BuildingComp.onProximityRemoved()`.
    pub fn on_proximity_removed(&mut self) {}

    /// `BuildingComp.onRemoved()`.
    pub fn on_removed(&mut self) {}

    /// `BuildingComp.onDestroyed()` — explosion/effect parts are TODO.
    pub fn on_destroyed(&mut self) {}

    /// `BuildingComp.killed()` — marks the building dead and runs
    /// `onDestroyed`. The actual tile removal is performed by
    /// [`World::destroy_building`](crate::world::World::destroy_building),
    /// because buildings cannot reach the world.
    pub fn killed(&mut self) {
        self.dead = true;
        self.on_destroyed();
    }

    /// `BuildingComp.sleep()` — sleeping is not ported (headless update loops
    /// are not implemented yet), so this is a no-op.
    pub fn sleep(&mut self) {}

    /// `BuildingComp.noSleep()`.
    pub fn no_sleep(&mut self) {}
}

impl Entityc for Building {
    fn id(&self) -> i32 {
        self.id as i32
    }
    fn is_added(&self) -> bool {
        self.added
    }
    fn set_added(&mut self, added: bool) {
        self.added = added;
    }
}

impl Posc for Building {
    fn get_x(&self) -> f32 {
        self.pos.x
    }
    fn get_y(&self) -> f32 {
        self.pos.y
    }
    fn set_xy(&mut self, x: f32, y: f32) {
        self.pos.set(x, y);
    }
}

impl Teamc for Building {
    fn team(&self) -> &Arc<Team> {
        &self.team.team
    }
    fn set_team(&mut self, team: Arc<Team>) {
        self.team.team = team;
    }
}

impl Healthc for Building {
    fn health(&self) -> f32 {
        self.health.health
    }
    fn set_health(&mut self, health: f32) {
        self.health.health = health;
    }
    fn max_health(&self) -> f32 {
        self.health.max_health
    }
    fn set_max_health(&mut self, max_health: f32) {
        self.health.max_health = max_health;
    }
    fn hit_time(&self) -> f32 {
        self.health.hit_time
    }
    fn set_hit_time(&mut self, hit_time: f32) {
        self.health.hit_time = hit_time;
    }
    fn dead(&self) -> bool {
        self.dead
    }
    fn set_dead(&mut self, dead: bool) {
        self.dead = dead;
    }

    fn killed(&mut self) {
        Building::killed(self);
    }
}

impl Timerc for Building {
    fn timer_interval(&mut self) -> &mut arc::util::Interval {
        &mut self.timer.timer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::world::Block;

    fn catalogs() -> (Arc<Vec<Arc<Item>>>, Arc<Vec<Arc<Liquid>>>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        (
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone(), liquids.slag.clone()]),
        )
    }

    fn block(item: &Arc<Item>, liquid: &Arc<Liquid>) -> Arc<Block> {
        let mut b = Block::new("test-block");
        b.item_capacity = 10;
        b.liquid_capacity = 30.0;
        b.consume_item(item.clone(), 1);
        b.consume_liquid(liquid.clone(), 0.1);
        b.init_block();
        Arc::new(b)
    }

    fn build() -> (Building, Arc<Vec<Arc<Item>>>, Arc<Vec<Arc<Liquid>>>) {
        let (items, liquids) = catalogs();
        let b = Building::create(
            0,
            block(&items[0], &liquids[0]),
            crate::game::team(1).clone(),
            2,
            3,
            5,
            items.clone(),
            liquids.clone(),
        );
        (b, items, liquids)
    }

    #[test]
    fn create_sets_health_modules_and_rotation() {
        let (b, _, _) = build();
        assert_eq!(b.health.health, 40.0);
        assert_eq!(b.health.max_health, 40.0);
        assert!(b.items.is_some());
        assert!(b.liquids.is_some());
        assert!(b.power.is_none());
        // Rotation is wrapped to [0, 4).
        assert_eq!(b.rotation, 1);
        // `init` positions the building at the tile's draw position.
        assert_eq!(b.pos.x, 2.0 * VARS_TILESIZE);
        assert_eq!(b.pos.y, 3.0 * VARS_TILESIZE);
        assert_eq!(b.tile_pos(), Point2::pack(2, 3));
        assert!(b.allow_update());
    }

    #[test]
    fn item_and_liquid_handlers() {
        let (mut b, items, liquids) = build();
        let src = {
            let (other, _, _) = build();
            other
        };

        assert!(b.accept_item(&src, &items[0]));
        b.handle_item(&src, &items[0]);
        assert_eq!(b.items.as_ref().unwrap().get(&items[0]), 1);

        assert_eq!(b.accept_stack(&items[0], 20, None), 9);
        // `items[1]` is not consumed by this block, so it accepts nothing.
        assert_eq!(b.accept_stack(&items[1], 20, None), 0);
        assert_eq!(b.remove_stack(&items[0], 1), 1);
        b.handle_stack(&items[1], 4);
        assert_eq!(b.items.as_ref().unwrap().total(), 4);

        assert!(b.accept_liquid(&src, &liquids[0]));
        b.handle_liquid(&src, &liquids[0], 2.5);
        assert_eq!(b.liquids.as_ref().unwrap().get(&liquids[0]), 2.5);
    }

    #[test]
    fn efficiency_without_consumers() {
        let (items, liquids) = catalogs();
        let mut plain = Block::new("plain");
        plain.has_items = true;
        plain.init_block();
        let mut b = Building::create(
            0,
            Arc::new(plain),
            crate::game::team(1).clone(),
            0,
            0,
            0,
            items.clone(),
            liquids.clone(),
        );
        b.update_consumption();
        assert_eq!(b.potential_efficiency, 1.0);
        assert_eq!(b.efficiency, 1.0);
        assert_eq!(b.optional_efficiency, 1.0);
        assert!(b.should_consume_power);

        b.enabled = false;
        b.update_consumption();
        assert_eq!(b.efficiency, 0.0);
        // With no consumers, `shouldConsumePower` is always set.
        assert!(b.should_consume_power);
    }

    #[test]
    fn health_kill_marks_dead() {
        let (mut b, _, _) = build();
        b.damage(100.0);
        assert!(b.dead);
        assert!(!b.is_valid());
    }
}