//! Mirrors `mindustry.world.blocks.liquid`:
//! `LiquidBlock`, `Conduit`, `LiquidRouter`, `LiquidJunction`.

use arc::math::Mathf;

use crate::world::blocks::data::BuildData;
use crate::world::building::BuildId;
use crate::world::{Block, World};

/// The `ConduitBuild` fields.
#[derive(Debug, Default)]
pub struct ConduitData {
    pub smooth_liquid: f32,
}

/// The `LiquidSourceBuild` field (sandbox source).
#[derive(Debug, Default)]
pub struct LiquidSourceData {
    pub source: Option<std::sync::Arc<crate::r#type::Liquid>>,
}

/// Creates a `LiquidBlock` (`LiquidBlock(String)`).
pub fn liquid_block(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_liquids = true;
    b.outputs_liquid = true;
    b
}

/// Creates a `Conduit` (`Conduit(String)`).
pub fn conduit(name: impl Into<String>) -> Block {
    let mut b = liquid_block(name);
    b.rotate = true;
    b.solid = false;
    b.under_bullets = true;
    b.no_update_disabled = true;
    b.can_overdrive = false;
    // Slot 0 is the flow timer; `init_block` assigns `timer_dump` slot 1.
    b.timers = 1;
    b.data_factory = |_| BuildData::Conduit(ConduitData::default());
    b
}

/// Creates a `LiquidRouter` (`LiquidRouter(String)`).
pub fn liquid_router(name: impl Into<String>) -> Block {
    let mut b = liquid_block(name);
    b.solid = true;
    b.no_update_disabled = true;
    b.can_overdrive = false;
    b.data_factory = |_| BuildData::LiquidRouter;
    b
}

/// Creates a `LiquidJunction` (`LiquidJunction(String)`).
pub fn liquid_junction(name: impl Into<String>) -> Block {
    let mut b = liquid_block(name);
    b.update = false;
    b.destructible = true;
    b.data_factory = |_| BuildData::LiquidJunction;
    b
}

impl World {
    /// `ConduitBuild.acceptLiquid(Building, Liquid)`.
    pub fn conduit_accept_liquid(
        &self,
        id: BuildId,
        source: BuildId,
        liquid: &std::sync::Arc<crate::r#type::Liquid>,
    ) -> bool {
        let Some(b) = self.building(id) else {
            return false;
        };
        let Some(liquids) = &b.liquids else {
            return false;
        };
        let same = std::sync::Arc::ptr_eq(liquids.current(), liquid);
        if !(same || liquids.current_amount() < 0.2) {
            return false;
        }
        if source == id {
            return true;
        }
        let rel = self.relative_between(source, id) as i32;
        Mathf::mod_i(rel + 2, 4) != b.rotation
    }

    /// `LiquidRouterBuild.acceptLiquid(Building, Liquid)`.
    pub fn router_accept_liquid(
        &self,
        id: BuildId,
        liquid: &std::sync::Arc<crate::r#type::Liquid>,
    ) -> bool {
        match self.building(id).and_then(|b| b.liquids.as_ref()) {
            Some(liquids) => {
                std::sync::Arc::ptr_eq(liquids.current(), liquid)
                    || liquids.current_amount() < 0.2
            }
            None => false,
        }
    }

    /// `LiquidJunctionBuild.getLiquidDestination(Building, Liquid)`.
    pub fn junction_destination(
        &self,
        id: BuildId,
        from: BuildId,
        liquid: &std::sync::Arc<crate::r#type::Liquid>,
    ) -> BuildId {
        let Some(b) = self.building(id) else {
            return id;
        };
        if !b.enabled {
            return id;
        }
        let dir = Mathf::mod_i(self.relative_between(from, id) as i32, 4);
        let Some(next) = self.build_at_rotation(id, dir) else {
            return id;
        };
        let next_is_junction = self
            .building(next)
            .map(|n| matches!(n.data, BuildData::LiquidJunction))
            .unwrap_or(false);
        if !self.building_accept_liquid(next, id, liquid) && !next_is_junction {
            return id;
        }
        self.building_liquid_destination(next, id, liquid)
    }

    /// `ConduitBuild.updateTile()`.
    pub fn update_conduit(&mut self, id: BuildId) {
        let (current_amount, capacity, current_liquid, leaks) = match self.building(id) {
            Some(b) => (
                b.liquids.as_ref().map(|l| l.current_amount()).unwrap_or(0.0),
                b.block.liquid_capacity,
                b.liquids.as_ref().map(|l| l.current().clone()),
                b.block.leaks,
            ),
            None => return,
        };

        let smooth = if capacity > 0.0 { current_amount / capacity } else { 0.0 };
        if let Some(b) = self.building_mut(id) {
            if let BuildData::Conduit(data) = &mut b.data {
                data.smooth_liquid = Mathf::lerp_delta(data.smooth_liquid, smooth, 0.05);
            }
        }

        if current_amount > 0.0001 {
            let ready = self
                .building_mut(id)
                .map(|b| b.timer.timer.get_at(0, 1.0))
                .unwrap_or(false);
            if ready {
                if let Some(liquid) = current_liquid {
                    self.move_liquid_forward(id, leaks, &liquid);
                }
            }
        }
    }

    /// `LiquidRouterBuild.updateTile()`.
    pub fn update_liquid_router(&mut self, id: BuildId) {
        let current = self
            .building(id)
            .and_then(|b| b.liquids.as_ref().map(|l| l.current().clone()));
        if let Some(liquid) = current {
            self.dump_liquid(id, &liquid, 2.0, -1);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc::util::Time;

    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::world::{Block, Floor, World};

    fn world() -> (World, Arc<crate::r#type::Liquid>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let air = Arc::new(Floor::new("air"));
        let mut w = World::new(8, 8, air);
        w.set_catalogs(
            Arc::new(vec![items.copper.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        (w, liquids.water.clone())
    }

    fn tank(name: &str, capacity: f32) -> Block {
        let mut b = liquid_router(name);
        b.liquid_capacity = capacity;
        b
    }

    #[test]
    fn conduit_moves_liquid_forward() {
        Time::set_delta(1.0);
        let (mut w, water) = world();
        let team = crate::game::team(1).clone();

        let mut c1 = conduit("c1");
        c1.liquid_capacity = 20.0;
        let mut c2 = conduit("c2");
        c2.liquid_capacity = 20.0;
        w.set_block(1, 1, Arc::new(c1), team.clone(), 0);
        w.set_block(2, 1, Arc::new(c2), team.clone(), 0);
        w.set_block(3, 1, Arc::new(tank("router", 120.0)), team, 0);
        let c1 = w.build_id(1, 1).unwrap();
        let c2 = w.build_id(2, 1).unwrap();
        let router = w.build_id(3, 1).unwrap();

        w.building_mut(c1).unwrap().liquids.as_mut().unwrap().add(&water, 10.0);
        w.building_mut(c1).unwrap().timer.timer.reset(0, 1.0);
        w.update_conduit(c1);
        assert!(w.building(c2).unwrap().liquids.as_ref().unwrap().get(&water) > 0.0);

        w.building_mut(c2).unwrap().timer.timer.reset(0, 1.0);
        w.update_conduit(c2);
        assert!(w.building(router).unwrap().liquids.as_ref().unwrap().get(&water) > 0.0);
    }

    #[test]
    fn junction_routes_away_from_source() {
        let (mut w, water) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, Arc::new(tank("source", 100.0)), team.clone(), 0);
        w.set_block(2, 1, Arc::new(liquid_junction("junction")), team.clone(), 0);
        w.set_block(3, 1, Arc::new(tank("target", 100.0)), team, 0);
        let source = w.build_id(1, 1).unwrap();
        let junction = w.build_id(2, 1).unwrap();
        let target = w.build_id(3, 1).unwrap();

        let dest = w.junction_destination(junction, source, &water);
        assert_eq!(dest, target);
    }
}