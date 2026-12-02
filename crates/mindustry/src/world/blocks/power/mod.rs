//! Mirrors `mindustry.world.blocks.power`.

pub mod diode;
pub mod generators;
pub mod graph;
pub mod node;

pub use diode::power_diode;
pub use generators::{
    consume_generator, impact_reactor, nuclear_reactor, power_generator, solar_generator,
    thermal_generator, ConsumeGeneratorData, ImpactReactorData, NuclearReactorData,
    ThermalGeneratorData,
};
pub use graph::PowerGraph;
pub use node::{battery, power_node, power_source, power_void};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc::util::Time;

    use super::*;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::r#type::Item;
    use crate::world::{Block, Floor, World};

    fn world() -> (World, Arc<Item>) {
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
        (w, items.copper.clone())
    }

    fn consumer(name: &str) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.has_power = true;
        b.consume_power(1.0);
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn power_node_autolinks_nearby_blocks() {
        let (mut w, _) = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, consumer("consumer"), team.clone(), 0);
        let c = w.build_id(1, 1).unwrap();

        let mut n = power_node("node");
        n.laser_range = 10.0;
        n.max_nodes = 3;
        n.init_block();
        w.set_block(5, 5, Arc::new(n), team, 0);
        let node = w.build_id(5, 5).unwrap();

        assert_eq!(w.power_graph_of(c), w.power_graph_of(node));
        let links = w.building(node).unwrap().power.as_ref().unwrap().links.clone();
        assert_eq!(links, vec![w.building(c).unwrap().tile_pos()]);
    }

    #[test]
    fn solar_generator_produces_power() {
        Time::set_delta(1.0);
        let (mut w, _) = world();
        let team = crate::game::team(1).clone();
        let mut b = solar_generator("solar");
        b.power_production = 1.5;
        b.init_block();
        w.set_block(2, 2, Arc::new(b), team, 0);
        let id = w.build_id(2, 2).unwrap();

        w.update_buildings();
        assert!((w.building(id).unwrap().get_power_production() - 1.5).abs() < 1e-6);
    }

    #[test]
    fn consume_generator_burns_items() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        let mut b = consume_generator("combustion");
        b.power_production = 2.0;
        b.item_duration = 1.0;
        b.consume_item(copper.clone(), 1);
        b.init_block();
        w.set_block(3, 3, Arc::new(b), team, 0);
        let id = w.build_id(3, 3).unwrap();
        w.building_mut(id).unwrap().items.as_mut().unwrap().add(&copper, 5);

        w.update_buildings();
        // The first tick consumes one item and starts generation.
        assert_eq!(w.building(id).unwrap().items.as_ref().unwrap().get(&copper), 4);
        assert!(w.building(id).unwrap().get_power_production() > 0.0);
    }

    #[test]
    fn diode_transfers_between_battery_graphs() {
        let (mut w, _) = world();
        let team = crate::game::team(1).clone();

        let mut a = battery("battery-a");
        a.consume_power_buffered(100.0);
        a.init_block();
        let mut b = battery("battery-b");
        b.consume_power_buffered(100.0);
        b.init_block();
        let mut d = power_diode("diode");
        d.init_block();

        w.set_block(1, 1, Arc::new(a), team.clone(), 0);
        w.set_block(2, 1, Arc::new(d), team.clone(), 0);
        w.set_block(3, 1, Arc::new(b), team, 0);
        let ai = w.build_id(1, 1).unwrap();
        let di = w.build_id(2, 1).unwrap();
        let bi = w.build_id(3, 1).unwrap();

        w.building_mut(ai).unwrap().power.as_mut().unwrap().status = 1.0;
        assert_eq!(w.building(bi).unwrap().power.as_ref().unwrap().status, 0.0);

        w.update_diode(di);
        let bs = w.building(bi).unwrap().power.as_ref().unwrap().status;
        assert!((bs - 0.25).abs() < 1e-5, "battery b status = {bs}");
    }

    #[test]
    fn nuclear_reactor_efficiency_tracks_fuel() {
        Time::set_delta(1.0);
        let (mut w, copper) = world();
        let team = crate::game::team(1).clone();
        let mut b = nuclear_reactor("reactor");
        b.fuel_item = Some(copper.clone());
        b.item_capacity = 30;
        b.init_block();
        w.set_block(4, 4, Arc::new(b), team, 0);
        let id = w.build_id(4, 4).unwrap();
        w.building_mut(id).unwrap().items.as_mut().unwrap().add(&copper, 15);

        w.update_buildings();
        assert!((w.building(id).unwrap().production_efficiency - 0.5).abs() < 1e-5);
    }

    #[test]
    fn thermal_generator_uses_floor_heat() {
        Time::set_delta(1.0);
        let (mut w, _) = world();
        let team = crate::game::team(1).clone();

        let mut floor = Floor::new("hot");
        floor.heat = 2.0;
        w.set_floor(5, 5, Arc::new(floor));

        let mut b = thermal_generator("thermal");
        b.power_production = 1.0;
        b.init_block();
        w.set_block(5, 5, Arc::new(b), team, 0);
        let id = w.build_id(5, 5).unwrap();

        w.update_buildings();
        assert!((w.building(id).unwrap().production_efficiency - 2.0).abs() < 1e-5);
        assert!((w.building(id).unwrap().get_power_production() - 2.0).abs() < 1e-5);
    }
}