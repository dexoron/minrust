//! Mirrors `mindustry.world.blocks.power.PowerGraph`.
//!
//! Java graphs hold live `Building` references and are owned by the building's
//! `PowerModule`. There is no `Vars.world` here, so graphs live in a world-level
//! arena and refer to buildings by [`BuildId`]; the graph algorithms are
//! `impl World` methods in this module.
//!
//! The `PowerGraphUpdater` entity (a headless update driver), `cheating()` and
//! the graph's `toString` are not ported. Merged source graphs are cleared
//! instead of being garbage-collected, so the arena grows with reflows.

use arc::math::Mathf;
use arc::math::WindowedMean;
use arc::util::Time;

use crate::world::building::BuildId;
use crate::world::World;

/// A power network.
#[derive(Debug)]
pub struct PowerGraph {
    pub producers: Vec<BuildId>,
    pub consumers: Vec<BuildId>,
    pub batteries: Vec<BuildId>,
    pub all: Vec<BuildId>,

    power_balance: WindowedMean,
    last_power_produced: f32,
    last_power_needed: f32,
    last_power_stored: f32,
    last_scaled_power_in: f32,
    last_scaled_power_out: f32,
    last_capacity: f32,
    /// Diodes workaround for correct energy production info.
    energy_delta: f32,

    graph_id: u32,
}

impl PowerGraph {
    pub fn new(graph_id: u32) -> Self {
        PowerGraph {
            producers: Vec::new(),
            consumers: Vec::new(),
            batteries: Vec::new(),
            all: Vec::new(),
            power_balance: WindowedMean::new(60),
            last_power_produced: 0.0,
            last_power_needed: 0.0,
            last_power_stored: 0.0,
            last_scaled_power_in: 0.0,
            last_scaled_power_out: 0.0,
            last_capacity: 0.0,
            energy_delta: 0.0,
            graph_id,
        }
    }

    pub fn id(&self) -> u32 {
        self.graph_id
    }

    pub fn last_scaled_power_in(&self) -> f32 {
        self.last_scaled_power_in
    }

    pub fn last_scaled_power_out(&self) -> f32 {
        self.last_scaled_power_out
    }

    pub fn last_capacity(&self) -> f32 {
        self.last_capacity
    }

    pub fn power_balance(&mut self) -> f32 {
        self.power_balance.raw_mean()
    }

    pub fn has_power_balance_samples(&self) -> bool {
        self.power_balance.has_enough_data()
    }

    pub fn last_power_needed(&self) -> f32 {
        self.last_power_needed
    }

    pub fn last_power_produced(&self) -> f32 {
        self.last_power_produced
    }

    pub fn last_power_stored(&self) -> f32 {
        self.last_power_stored
    }

    /// `PowerGraph.getSatisfaction()`.
    pub fn get_satisfaction(&self) -> f32 {
        if Mathf::zero(self.last_power_produced) {
            0.0
        } else if Mathf::zero(self.last_power_needed) {
            1.0
        } else {
            Mathf::clamp_f(self.last_power_produced / self.last_power_needed, 0.0, 1.0)
        }
    }

    fn clear(&mut self) {
        self.all.clear();
        self.producers.clear();
        self.consumers.clear();
        self.batteries.clear();
    }
}

impl World {
    /// `PowerGraph.getID()` for a graph in the arena.
    pub fn power_graph(&self, graph: u32) -> &PowerGraph {
        &self.graphs[graph as usize]
    }

    /// Mutable [`World::power_graph`].
    pub fn power_graph_mut(&mut self, graph: u32) -> &mut PowerGraph {
        &mut self.graphs[graph as usize]
    }

    /// Allocates a new empty graph (`new PowerGraph()`).
    pub fn new_power_graph(&mut self) -> u32 {
        let id = self.graphs.len() as u32;
        self.graphs.push(PowerGraph::new(id));
        id
    }

    /// The graph a building belongs to, if any.
    pub fn power_graph_of(&self, build: BuildId) -> Option<u32> {
        self.building(build)
            .and_then(|b| b.power.as_ref())
            .and_then(|p| p.graph)
    }

    /// `PowerGraph.add(Building)`.
    pub fn power_add(&mut self, target: u32, build: BuildId) {
        let info = match self.building(build) {
            Some(b) => match &b.power {
                Some(p) => Some((p.graph, p.init)),
                None => return,
            },
            None => return,
        };
        let (current, init) = info.expect("power module disappeared");
        if current == Some(target) && init {
            return;
        }

        // Any old graph this building pointed at is invalid; Java removes its
        // `PowerGraphUpdater` entity, which is a headless no-op here.
        {
            let b = self.building_mut(build).unwrap();
            let power = b.power.as_mut().unwrap();
            power.graph = Some(target);
            power.init = true;
        }

        let block = self.building(build).unwrap().block.clone();
        let buffered = block.cons_power.map(|c| c.buffered).unwrap_or(false);
        let graph = &mut self.graphs[target as usize];
        graph.all.push(build);

        if block.outputs_power && block.consumes_power && !buffered {
            graph.producers.push(build);
            graph.consumers.push(build);
        } else if block.outputs_power && block.consumes_power {
            graph.batteries.push(build);
        } else if block.outputs_power {
            graph.producers.push(build);
        } else if block.consumes_power && block.cons_power.is_some() {
            graph.consumers.push(build);
        }
    }

    /// `PowerGraph.addGraph(PowerGraph)`.
    pub fn power_add_graph(&mut self, target: u32, source: u32) {
        if target == source {
            return;
        }

        // Merge into the larger graph instead.
        if self.graphs[source as usize].all.len() > self.graphs[target as usize].all.len() {
            self.power_add_graph(source, target);
            return;
        }

        let nodes = std::mem::take(&mut self.graphs[source as usize].all);
        self.graphs[source as usize].clear();

        for build in nodes {
            self.power_add(target, build);
        }
        self.power_check_add(target);
    }

    /// `PowerGraph.checkAdd()` — the updater entity is not ported.
    pub fn power_check_add(&mut self, _graph: u32) {}

    /// `PowerGraph.clear()`.
    pub fn power_clear(&mut self, graph: u32) {
        if let Some(g) = self.graphs.get_mut(graph as usize) {
            g.clear();
        }
    }

    /// `PowerGraph.reflow(Building)` on a fresh graph.
    pub fn power_reflow(&mut self, graph: u32, tile: BuildId) {
        let mut queue = std::collections::VecDeque::new();
        let mut closed = std::collections::HashSet::new();
        queue.push_back(tile);
        closed.clear();

        while let Some(child) = queue.pop_front() {
            self.power_add(graph, child);
            self.power_check_add(graph);

            for next in self.power_get_connections(child) {
                if closed.insert(self.building(next).map(|b| b.tile_pos()).unwrap_or(-1)) {
                    queue.push_back(next);
                }
            }
        }
    }

    /// `PowerGraph.remove(Building)` — creates new graphs for the disconnected
    /// branches. This invalidates the old graph.
    pub fn power_remove(&mut self, tile: BuildId) {
        let Some(this_graph) = self.power_graph_of(tile) else {
            return;
        };

        for other in self.power_get_connections(tile) {
            if self.power_graph_of(other) != Some(this_graph) {
                continue;
            }

            let graph = self.new_power_graph();
            self.power_check_add(graph);
            self.power_add(graph, other);

            let mut queue = std::collections::VecDeque::new();
            queue.push_back(other);
            while let Some(child) = queue.pop_front() {
                self.power_add(graph, child);

                for next in self.power_get_connections(child) {
                    if next != tile && self.power_graph_of(next) != Some(graph) {
                        self.power_add(graph, next);
                        queue.push_back(next);
                    }
                }
            }

            // Update once so direct consumers without a producer lose power.
            self.update_power_graph(graph);
        }

        // The removed building's graph is invalidated: every reachable branch
        // was moved into a new graph. Clear it so the arena never updates a
        // stale network (Java simply drops the object).
        self.power_clear(this_graph);
    }

    /// `BuildingComp.getPowerConnections(Seq)`.
    pub fn power_get_connections(&self, build: BuildId) -> Vec<BuildId> {
        let mut out = Vec::new();
        let Some(b) = self.building(build) else {
            return out;
        };
        let Some(power) = &b.power else {
            return out;
        };

        for &other in &b.proximity {
            if let Some(o) = self.building(other) {
                if o.power.is_none() {
                    continue;
                }
                if o.team.team.id != b.team.team.id {
                    continue;
                }
                let both_consume_no_output = b.block.consumes_power
                    && o.block.consumes_power
                    && !b.block.outputs_power
                    && !o.block.outputs_power
                    && !b.block.conductive_power
                    && !o.block.conductive_power;
                if both_consume_no_output {
                    continue;
                }
                if !b.conducts_to(o) || !o.conducts_to(b) {
                    continue;
                }
                if power.links.contains(&o.tile_pos()) {
                    continue;
                }
                out.push(other);
            }
        }

        for &link in &power.links {
            if let Some(o) = self.build_pos(link) {
                if o.power.is_some() && o.team.team.id == b.team.team.id {
                    out.push(o.id);
                }
            }
        }

        out
    }

    /// `PowerGraph.transferPower(float)`.
    pub fn power_transfer(&mut self, graph: u32, amount: f32) {
        if amount > 0.0 {
            self.charge_batteries(graph, amount);
        } else {
            self.use_batteries(graph, -amount);
        }
        self.graphs[graph as usize].energy_delta += amount;
    }

    /// `PowerGraph.getPowerProduced()`.
    pub fn get_power_produced(&self, graph: u32) -> f32 {
        let mut power_produced = 0.0;
        for &id in &self.graphs[graph as usize].producers {
            if let Some(producer) = self.building(id) {
                power_produced += producer.get_power_production() * producer.delta();
            }
        }
        power_produced
    }

    /// `PowerGraph.getPowerNeeded()`.
    pub fn get_power_needed(&self, graph: u32) -> f32 {
        let mut power_needed = 0.0;
        for &id in &self.graphs[graph as usize].consumers {
            if let Some(consumer) = self.building(id) {
                if let Some(consume_power) = consumer.block.cons_power {
                    if consumer.should_consume_power {
                        power_needed += consume_power.requested_power(consumer) * consumer.delta();
                    }
                }
            }
        }
        power_needed
    }

    /// `PowerGraph.getBatteryStored()`.
    pub fn get_battery_stored(&self, graph: u32) -> f32 {
        let mut total = 0.0;
        for &id in &self.graphs[graph as usize].batteries {
            if let Some(battery) = self.building(id) {
                if battery.enabled {
                    let capacity = battery.block.cons_power.map(|c| c.capacity).unwrap_or(0.0);
                    let status = battery.power.as_ref().map(|p| p.status).unwrap_or(0.0);
                    total += status * capacity;
                }
            }
        }
        total
    }

    /// `PowerGraph.getBatteryCapacity()` — the *missing* capacity.
    pub fn get_battery_capacity(&self, graph: u32) -> f32 {
        let mut total = 0.0;
        for &id in &self.graphs[graph as usize].batteries {
            if let Some(battery) = self.building(id) {
                if battery.enabled {
                    let capacity = battery.block.cons_power.map(|c| c.capacity).unwrap_or(0.0);
                    let status = battery.power.as_ref().map(|p| p.status).unwrap_or(0.0);
                    total += (1.0 - status) * capacity;
                }
            }
        }
        total
    }

    /// `PowerGraph.getTotalBatteryCapacity()`.
    pub fn get_total_battery_capacity(&self, graph: u32) -> f32 {
        let mut total = 0.0;
        for &id in &self.graphs[graph as usize].batteries {
            if let Some(battery) = self.building(id) {
                if battery.enabled {
                    total += battery.block.cons_power.map(|c| c.capacity).unwrap_or(0.0);
                }
            }
        }
        total
    }

    /// `PowerGraph.useBatteries(float)`.
    pub fn use_batteries(&mut self, graph: u32, needed: f32) -> f32 {
        let stored = self.get_battery_stored(graph);
        if Mathf::equal(stored, 0.0) {
            return 0.0;
        }

        let used = stored.min(needed);
        let consumed_power_percentage = (needed / stored).min(1.0);

        let batteries = self.graphs[graph as usize].batteries.clone();
        for id in batteries {
            if let Some(battery) = self.building_mut(id) {
                if battery.enabled {
                    if let Some(power) = &mut battery.power {
                        power.status *= 1.0 - consumed_power_percentage;
                    }
                }
            }
        }
        used
    }

    /// `PowerGraph.chargeBatteries(float)`.
    pub fn charge_batteries(&mut self, graph: u32, excess: f32) -> f32 {
        let capacity = self.get_battery_capacity(graph);
        // Java computes this before the zero check (0/0 = NaN there).
        let charged_percent = (excess / capacity).min(1.0);
        if Mathf::equal(capacity, 0.0) {
            return 0.0;
        }

        let batteries = self.graphs[graph as usize].batteries.clone();
        for id in batteries {
            if let Some(battery) = self.building_mut(id) {
                if battery.enabled {
                    let cap = battery.block.cons_power.map(|c| c.capacity).unwrap_or(0.0);
                    if cap > 0.0 {
                        if let Some(power) = &mut battery.power {
                            power.status += (1.0 - power.status) * charged_percent;
                        }
                    }
                }
            }
        }
        excess.min(capacity)
    }

    /// `PowerGraph.distributePower(float, float, boolean)`.
    pub fn distribute_power(&mut self, graph: u32, needed: f32, produced: f32, charged: bool) {
        let last_power_stored = self.graphs[graph as usize].last_power_stored;
        let coverage = if Mathf::zero(needed)
            && Mathf::zero(produced)
            && !charged
            && Mathf::zero(last_power_stored)
        {
            0.0
        } else if Mathf::zero(needed) {
            1.0
        } else {
            (produced / needed).min(1.0)
        };

        let consumers = self.graphs[graph as usize].consumers.clone();
        for id in consumers {
            let Some(consumer) = self.building(id) else {
                continue;
            };
            let cons = match consumer.block.cons_power {
                Some(c) => c,
                None => continue,
            };
            let should_consume_power = consumer.should_consume_power;
            let delta = consumer.delta();

            let mut new_status = None;
            if cons.buffered {
                if !Mathf::zero(cons.capacity) {
                    let maximum_rate = cons.requested_power(consumer) * coverage * delta;
                    let status = consumer.power.as_ref().map(|p| p.status).unwrap_or(0.0);
                    new_status = Some(Mathf::clamp_f(status + maximum_rate / cons.capacity, 0.0, 1.0));
                }
            } else if should_consume_power {
                new_status = Some(coverage);
            } else {
                let mut status = (produced / (needed + cons.usage * delta)).min(1.0);
                if status.is_nan() {
                    status = 0.0;
                }
                new_status = Some(status);
            }

            if let Some(status) = new_status {
                if let Some(power) = self.building_mut(id).and_then(|b| b.power.as_mut()) {
                    power.status = status;
                }
            }
        }
    }

    /// `PowerGraph.update()`.
    pub fn update_power_graph(&mut self, graph: u32) {
        // TODO(cheating): blocks with a cheating team bypass the simulation.
        let power_needed = self.get_power_needed(graph);
        let power_produced = self.get_power_produced(graph);

        let scaled_in = (power_produced + self.graphs[graph as usize].energy_delta) / Time::delta();
        let scaled_out = power_needed / Time::delta();
        let total_capacity = self.get_total_battery_capacity(graph);
        let battery_stored = self.get_battery_stored(graph);

        {
            let g = &mut self.graphs[graph as usize];
            g.last_power_needed = power_needed;
            g.last_power_produced = power_produced;
            g.last_scaled_power_in = scaled_in;
            g.last_scaled_power_out = scaled_out;
            g.last_capacity = total_capacity;
            g.last_power_stored = battery_stored;
            g.power_balance
                .add((g.last_power_produced - g.last_power_needed + g.energy_delta) / Time::delta());
            g.energy_delta = 0.0;
        }

        let empty = {
            let g = &self.graphs[graph as usize];
            g.consumers.is_empty() && g.producers.is_empty() && g.batteries.is_empty()
        };
        if empty {
            return;
        }

        let mut produced = power_produced;
        let mut charged = false;

        if !Mathf::equal(power_needed, power_produced) {
            if power_needed > power_produced {
                let battery_used = self.use_batteries(graph, power_needed - power_produced);
                produced += battery_used;
                self.graphs[graph as usize].last_power_produced += battery_used;
            } else if power_produced > power_needed {
                charged = true;
                produced -= self.charge_batteries(graph, power_produced - power_needed);
            }
        }

        self.distribute_power(graph, power_needed, produced, charged);
    }

    /// Updates every graph in the arena whose lists are non-empty.
    ///
    /// Java's `PowerGraphUpdater` entities call `graph.update()` once per tick;
    /// this is the headless equivalent.
    pub fn update_power_graphs(&mut self) {
        for graph in 0..self.graphs.len() as u32 {
            let g = &self.graphs[graph as usize];
            if g.consumers.is_empty() && g.producers.is_empty() && g.batteries.is_empty() {
                continue;
            }
            self.update_power_graph(graph);
        }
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
    use std::sync::Arc;

    fn world() -> World {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);
        let blocks =
            crate::content::blocks::Blocks::load(&mut loader, &items, &liquids);
        let mut w = World::new(8, 8, blocks.air_floor());
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        w
    }

    fn consumer(name: &str, usage: f32) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.consume_power(usage);
        b.init_block();
        Arc::new(b)
    }

    fn battery(name: &str, capacity: f32) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.outputs_power = true;
        b.consume_power_buffered(capacity);
        b.init_block();
        Arc::new(b)
    }

    fn generator(name: &str, production: f32) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.outputs_power = true;
        b.consumes_power = false;
        b.has_power = true;
        b.power_production = production;
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn consumers_get_coverage() {
        arc::util::Time::set_delta(1.0);
        let mut w = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, consumer("consumer", 1.0), team.clone(), 0);
        let id = w.build_id(1, 1).unwrap();
        w.building_mut(id).unwrap().update_building();
        let graph = w.power_graph_of(id).unwrap();
        assert_eq!(w.power_graph(graph).consumers.len(), 1);
        assert_eq!(w.get_power_needed(graph), 1.0);

        // No producers: no coverage.
        w.update_power_graph(graph);
        assert_eq!(w.building(id).unwrap().power.as_ref().unwrap().status, 0.0);

        // Adding an adjacent generator merges the graphs and gives full coverage.
        w.set_block(2, 1, generator("gen", 2.0), team.clone(), 0);
        let gen_id = w.build_id(2, 1).unwrap();
        assert_eq!(w.power_graph_of(id), w.power_graph_of(gen_id));

        w.update_power_graph(w.power_graph_of(id).unwrap());
        assert_eq!(w.building(id).unwrap().power.as_ref().unwrap().status, 1.0);
        assert_eq!(w.get_power_produced(w.power_graph_of(id).unwrap()), 2.0);
    }

    #[test]
    fn battery_charge_and_discharge() {
        arc::util::Time::set_delta(1.0);
        let mut w = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, battery("battery", 100.0), team.clone(), 0);
        let id = w.build_id(1, 1).unwrap();
        let graph = w.power_graph_of(id).unwrap();

        let charged = w.charge_batteries(graph, 40.0);
        assert_eq!(charged, 40.0);
        let status = w.building(id).unwrap().power.as_ref().unwrap().status;
        assert!((status - 0.4).abs() < 1e-6);

        let used = w.use_batteries(graph, 100.0);
        assert!((used - 40.0).abs() < 1e-6);
        let status = w.building(id).unwrap().power.as_ref().unwrap().status;
        assert!(status.abs() < 1e-6);

        // transferPower routes through the batteries and tracks the delta.
        w.power_transfer(graph, 10.0);
        assert!((w.get_battery_stored(graph) - 10.0).abs() < 1e-6);
        assert_eq!(w.power_graph(graph).energy_delta, 10.0);
    }

    #[test]
    fn proximity_connects_and_merges() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, consumer("a", 1.0), team.clone(), 0);
        w.set_block(2, 1, consumer("b", 1.0), team.clone(), 0);
        let a = w.build_id(1, 1).unwrap();
        let b = w.build_id(2, 1).unwrap();

        // Consumers that consume but don't produce are not connected directly.
        assert!(w.power_graph_of(a) != w.power_graph_of(b));
        assert!(!w.power_get_connections(a).contains(&b));

        // A generator between them merges the graphs on placement.
        w.set_block(5, 5, generator("gen", 1.0), team, 0);
        let gen_id = w.build_id(5, 5).unwrap();
        w.power_add_graph(w.power_graph_of(gen_id).unwrap(), w.power_graph_of(a).unwrap());
        assert_eq!(w.power_graph_of(a), w.power_graph_of(gen_id));
        assert!(w.power_graph(w.power_graph_of(a).unwrap()).consumers.contains(&a));
        assert!(w.power_graph(w.power_graph_of(a).unwrap()).producers.contains(&gen_id));
    }

    #[test]
    fn removing_a_linked_building_reflows() {
        let mut w = world();
        let team = crate::game::team(1).clone();
        w.set_block(1, 1, consumer("a", 1.0), team.clone(), 0);
        w.set_block(2, 1, generator("gen", 2.0), team.clone(), 0);
        w.set_block(3, 1, consumer("b", 1.0), team.clone(), 0);
        let a = w.build_id(1, 1).unwrap();
        let gen = w.build_id(2, 1).unwrap();
        let b = w.build_id(3, 1).unwrap();
        let graph = w.power_graph_of(gen).unwrap();
        assert_eq!(w.power_graph_of(a), Some(graph));
        assert_eq!(w.power_graph_of(b), Some(graph));

        // Give the consumers power so a stale graph would be visible.
        for id in [a, b] {
            w.building_mut(id).unwrap().update_building();
        }
        w.update_power_graph(graph);
        assert_eq!(w.building(a).unwrap().power.as_ref().unwrap().status, 1.0);

        // Removing the generator splits the consumers into separate graphs.
        w.set_block(2, 1, w.air().block.clone(), team, 0);
        let a_graph = w.power_graph_of(a).unwrap();
        let b_graph = w.power_graph_of(b).unwrap();
        assert_ne!(a_graph, b_graph);
        assert!(w.power_graph(a_graph).all.contains(&a));
        assert!(w.power_graph(b_graph).all.contains(&b));

        // The invalidated graph is empty and does not hand out power anymore.
        assert!(w.power_graph(graph).all.is_empty());
        w.update_power_graphs();
        assert_eq!(w.building(a).unwrap().power.as_ref().unwrap().status, 0.0);
        assert_eq!(w.building(b).unwrap().power.as_ref().unwrap().status, 0.0);
    }
}