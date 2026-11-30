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

    pub items: Option<ItemModule>,
    pub liquids: Option<LiquidModule>,
    pub power: Option<PowerModule>,

    /// Adjacent buildings of the same team (`BuildingComp.proximity`).
    pub proximity: Vec<BuildId>,
    /// Cyclic dump index (`BuildingComp.cdump`).
    pub cdump: usize,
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
            items,
            liquids,
            power: None,
            proximity: Vec::new(),
            cdump: 0,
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

    /// `BuildingComp.shouldConsume()`.
    pub fn should_consume(&self) -> bool {
        self.enabled
    }

    /// `BuildingComp.productionValid()`.
    pub fn production_valid(&self) -> bool {
        true
    }

    /// `BuildingComp.consumeTriggerValid()`.
    pub fn consume_trigger_valid(&self) -> bool {
        false
    }

    /// `BuildingComp.getPowerProduction()`.
    ///
    /// `PowerGenerator.getPowerProduction()` is
    /// `enabled ? powerProduction * productionEfficiency : 0`; the production
    /// efficiency field is not ported yet, so it defaults to 1.
    pub fn get_power_production(&self) -> f32 {
        if self.enabled {
            self.block.power_production
        } else {
            0.0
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

        if self.block.cons_power.is_some() {
            // Java skips the `shouldConsumePower` check for `block.consPower`
            // itself, so a consumer without power still requests it.
            let result = self.power.as_ref().map(|p| p.status).unwrap_or(0.0);
            min_efficiency = min_efficiency.min(result);
        }

        self.efficiency = min_efficiency;
        self.optional_efficiency = self.optional_efficiency.min(min_efficiency);
        self.potential_efficiency = self.efficiency;

        if !update {
            self.efficiency = 0.0;
            self.optional_efficiency = 0.0;
        }

        self.update_efficiency_multiplier();
    }

    /// `BuildingComp.updateTile()` — base no-op.
    pub fn update_tile(&mut self) {}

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

    /// `BuildingComp.acceptItem(Building, Item)` — the `consumesItem` check is
    /// simplified to "has items" until block consumers are ported.
    pub fn accept_item(&self, _source: &Building, item: &Arc<Item>) -> bool {
        match &self.items {
            Some(items) => items.get(item) < self.get_maximum_accepted(item),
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
    pub fn accept_liquid(&self, _source: &Building, _liquid: &Arc<Liquid>) -> bool {
        self.block.has_liquids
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
            Some(items) => items.get(item) < self.get_maximum_accepted(item),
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

    fn block() -> Arc<Block> {
        let mut b = Block::new("test-block");
        b.has_items = true;
        b.has_liquids = true;
        b.item_capacity = 10;
        b.liquid_capacity = 30.0;
        b.init_block();
        Arc::new(b)
    }

    fn build() -> (Building, Arc<Vec<Arc<Item>>>, Arc<Vec<Arc<Liquid>>>) {
        let (items, liquids) = catalogs();
        let b = Building::create(
            0,
            block(),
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
        assert_eq!(b.accept_stack(&items[1], 20, None), 10);
        assert_eq!(b.remove_stack(&items[0], 1), 1);
        b.handle_stack(&items[1], 4);
        assert_eq!(b.items.as_ref().unwrap().total(), 4);

        assert!(b.accept_liquid(&src, &liquids[0]));
        b.handle_liquid(&src, &liquids[0], 2.5);
        assert_eq!(b.liquids.as_ref().unwrap().get(&liquids[0]), 2.5);
    }

    #[test]
    fn efficiency_without_consumers() {
        let (mut b, _, _) = build();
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