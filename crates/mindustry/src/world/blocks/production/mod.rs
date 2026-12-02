//! Mirrors `mindustry.world.blocks.production` (ported blocks).

pub mod drill;
pub mod generic_crafter;
pub mod pump;

pub use drill::{drill, DrillData};
pub use generic_crafter::{generic_crafter, GenericCrafterData};
pub use pump::{pump, solid_pump, PumpData, SolidPumpData};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc::util::Time;

    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::r#type::{Item, ItemStack};
    use crate::world::{Floor, World};

    fn world() -> (World, Arc<Item>, Arc<Item>, Arc<crate::r#type::Liquid>) {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let air = Arc::new(Floor::new("air"));
        let mut w = World::new(10, 10, air);
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        (w, items.copper.clone(), items.lead.clone(), liquids.water.clone())
    }

    #[test]
    fn crafter_produces_and_stores_output() {
        Time::set_delta(1.0);
        let (mut w, copper, lead, _) = world();
        let team = crate::game::team(1).clone();

        let mut b = generic_crafter("smelter");
        b.craft_time = 1.0;
        b.item_capacity = 10;
        b.output_items = Some(vec![ItemStack::new(lead.clone(), 1)]);
        b.consume_item(copper.clone(), 1);
        b.init_block();
        let block = Arc::new(b);

        w.set_block(3, 3, block, team, 0);
        let id = w.build_id(3, 3).unwrap();
        w.building_mut(id).unwrap().items.as_mut().unwrap().add(&copper, 1);

        w.update_buildings();
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&lead), 1);
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&copper), 0);
    }

    #[test]
    fn crafter_stops_when_output_is_full() {
        Time::set_delta(1.0);
        let (mut w, copper, lead, _) = world();
        let team = crate::game::team(1).clone();

        let mut b = generic_crafter("smelter");
        b.craft_time = 1.0;
        b.item_capacity = 1;
        b.output_items = Some(vec![ItemStack::new(lead.clone(), 1)]);
        b.consume_item(copper.clone(), 1);
        b.init_block();
        w.set_block(3, 3, Arc::new(b), team, 0);
        let id = w.build_id(3, 3).unwrap();

        w.building_mut(id).unwrap().items.as_mut().unwrap().add(&lead, 1);
        w.building_mut(id).unwrap().items.as_mut().unwrap().add(&copper, 5);
        // Output is full, so `shouldConsume` is false: nothing is crafted.
        assert!(!w.building(id).unwrap().should_consume());
        for _ in 0..5 {
            w.update_buildings();
        }
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&copper), 5);
    }

    #[test]
    fn drill_mines_the_floor_item() {
        Time::set_delta(1.0);
        let (mut w, copper, _, _) = world();
        let team = crate::game::team(1).clone();

        let mut floor = Floor::new("ore");
        floor.block_mut().item_drop = Some(copper.clone());
        let floor = Arc::new(floor);
        w.set_floor(4, 4, floor);

        let mut b = drill("drill");
        b.drill_time = 1.0;
        b.hardness_drill_multiplier = 0.0;
        b.warmup_speed = 1.0;
        b.tier = 1;
        b.init_block();
        w.set_block(4, 4, Arc::new(b), team, 0);
        let id = w.build_id(4, 4).unwrap();

        {
            let data = match &w.building(id).unwrap().data {
                crate::world::blocks::data::BuildData::Drill(d) => d,
                _ => panic!(),
            };
            assert_eq!(data.dominant_items, 1);
        }

        w.update_buildings();
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&copper), 1);
    }

    #[test]
    fn pump_extracts_liquid_from_the_floor() {
        Time::set_delta(1.0);
        let (mut w, _, _, water) = world();
        let team = crate::game::team(1).clone();

        let mut floor = Floor::new("liquid");
        floor.is_liquid = true;
        floor.liquid_drop = Some(water.clone());
        floor.liquid_multiplier = 1.0;
        w.set_floor(5, 5, Arc::new(floor));

        let mut b = pump("pump");
        b.liquid_capacity = 100.0;
        b.pump_amount = 0.2;
        b.init_block();
        w.set_block(5, 5, Arc::new(b), team, 0);
        let id = w.build_id(5, 5).unwrap();

        w.update_buildings();
        let amount = w.building(id).unwrap().liquids.as_ref().unwrap().get(&water);
        assert!((amount - 0.2).abs() < 1e-5, "amount = {amount}");
    }

    #[test]
    fn solid_pump_produces_its_liquid() {
        Time::set_delta(1.0);
        let (mut w, _, _, water) = world();
        let team = crate::game::team(1).clone();

        let mut b = solid_pump("water-extractor", water.clone());
        b.liquid_capacity = 100.0;
        b.pump_amount = 0.2;
        b.base_efficiency = 1.0;
        b.init_block();
        w.set_block(6, 6, Arc::new(b), team, 0);
        let id = w.build_id(6, 6).unwrap();

        {
            let data = match &w.building(id).unwrap().data {
                crate::world::blocks::data::BuildData::SolidPump(d) => d,
                _ => panic!(),
            };
            assert!((data.valid_tiles - 1.0).abs() < 1e-6);
        }

        w.update_buildings();
        let amount = w.building(id).unwrap().liquids.as_ref().unwrap().get(&water);
        assert!((amount - 0.2).abs() < 1e-5, "amount = {amount}");
    }
}