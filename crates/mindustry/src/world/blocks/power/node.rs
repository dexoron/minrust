//! Mirrors `mindustry.world.blocks.power.PowerNode`, `Battery` and the sandbox
//! `PowerSource`/`PowerVoid`.

use crate::world::building::BuildId;
use crate::world::{Block, World};
use crate::VARS_TILESIZE;

/// Creates a `Battery` (`Battery(String)`); callers add the buffered consumer.
pub fn battery(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = false;
    b.solid = true;
    b.has_power = true;
    b.outputs_power = true;
    b.consumes_power = true;
    b.can_overdrive = false;
    b.destructible = true;
    b
}

/// Creates a `PowerNode` (`PowerNode(String)`).
pub fn power_node(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = false;
    b.solid = true;
    b.has_power = true;
    b.outputs_power = false;
    b.consumes_power = false;
    b.can_overdrive = false;
    b.destructible = true;
    b.connected_power = true;
    b.is_power_node = true;
    b.autolink = true;
    b
}

/// Creates a sandbox `PowerSource` (`PowerSource(String)`).
pub fn power_source(name: impl Into<String>) -> Block {
    let mut b = power_node(name);
    b.max_nodes = 100;
    b.outputs_power = true;
    b.consumes_power = false;
    b.is_power_source = true;
    b
}

/// Creates a sandbox `PowerVoid` (`PowerVoid(String)`).
pub fn power_void(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.update = true;
    b.solid = true;
    b.has_power = true;
    b.consume_power(f32::MAX);
    b
}

/// `Intersector.overlaps(Circle, Rect)` — nearest-point test.
fn circle_rect_overlap(cx: f32, cy: f32, range: f32, rx: f32, ry: f32, hw: f32, hh: f32) -> bool {
    let nearest_x = cx.clamp(rx - hw, rx + hw);
    let nearest_y = cy.clamp(ry - hh, ry + hh);
    let dx = cx - nearest_x;
    let dy = cy - nearest_y;
    dx * dx + dy * dy <= range * range
}

impl World {
    /// `PowerNode.overlaps(float srcx, float srcy, Tile other, Block otherBlock, float range)`.
    pub fn node_overlaps(&self, a: BuildId, b: BuildId, range: f32) -> bool {
        let (Some(a), Some(b)) = (self.building(a), self.building(b)) else {
            return false;
        };
        let hw = b.block.size as f32 * VARS_TILESIZE / 2.0;
        circle_rect_overlap(a.pos.x, a.pos.y, range, b.pos.x, b.pos.y, hw, hw)
    }

    /// `PowerNode.insulated(int, int, int, int)`.
    pub fn node_insulated(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        World::raycast(x1, y1, x2, y2, &mut |wx, wy| {
            self.build(wx, wy)
                .map(|b| b.block.insulated)
                .unwrap_or(false)
        })
    }

    /// `PowerNode.linkValid(Building, Building, boolean)`.
    pub fn node_link_valid(&self, id: BuildId, other: BuildId, check_max_nodes: bool) -> bool {
        if id == other {
            return false;
        }
        let (Some(a), Some(o)) = (self.building(id), self.building(other)) else {
            return false;
        };
        if !o.block.has_power
            || !o.block.connected_power
            || a.team.team.id != o.team.team.id
            || (a.block.same_block_connection && a.block.name != o.block.name)
        {
            return false;
        }
        let in_range = self.node_overlaps(id, other, a.block.laser_range * VARS_TILESIZE)
            || (o.block.is_power_node
                && self.node_overlaps(other, id, o.block.laser_range * VARS_TILESIZE));
        if !in_range {
            return false;
        }
        if check_max_nodes && o.block.is_power_node {
            let links = o.power.as_ref().map(|p| p.links.len()).unwrap_or(0);
            let has = o
                .power
                .as_ref()
                .map(|p| p.links.contains(&a.tile_pos()))
                .unwrap_or(false);
            return links < o.block.max_nodes as usize || has;
        }
        true
    }

    /// `PowerNode.getPotentialLinks` — power blocks in range, nodes first.
    pub fn node_potential_links(&self, id: BuildId) -> Vec<BuildId> {
        let Some(a) = self.building(id) else {
            return Vec::new();
        };
        if !a.block.autolink {
            return Vec::new();
        }
        let my_graph = self.power_graph_of(id);
        let adjacent = self.edge_buildings(id);
        let range = a.block.laser_range;
        let (tx, ty) = (a.tile_x as i32, a.tile_y as i32);

        let mut candidates: Vec<(bool, f32, BuildId)> = Vec::new();
        for o in self.each_building() {
            if o.id == id {
                continue;
            }
            if adjacent.contains(&o.id) {
                continue;
            }
            if !o.block.has_power || !o.block.connected_power {
                continue;
            }
            if !(o.block.outputs_power || o.block.consumes_power || o.block.is_power_node) {
                continue;
            }
            if self.power_graph_of(o.id) == my_graph {
                continue;
            }
            if !self.node_link_valid(id, o.id, false) {
                continue;
            }
            let _ = range;
            if self.node_insulated(tx, ty, o.tile_x as i32, o.tile_y as i32) {
                continue;
            }
            if o.block.is_power_node {
                let links = o.power.as_ref().map(|p| p.links.len()).unwrap_or(0);
                if links >= o.block.max_nodes as usize {
                    continue;
                }
            }
            let dx = o.pos.x - a.pos.x;
            let dy = o.pos.y - a.pos.y;
            candidates.push((o.block.is_power_node, dx * dx + dy * dy, o.id));
        }

        // Nodes first, then nearest.
        candidates.sort_by(|x, y| {
            y.0.cmp(&x.0)
                .then_with(|| x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal))
        });

        candidates.into_iter().map(|(_, _, id)| id).collect()
    }

    /// Links a node to another power building (`config(Integer.class)` link).
    pub fn node_link(&mut self, id: BuildId, other: BuildId) {
        let (id_pos, team) = match self.building(id) {
            Some(b) => (b.tile_pos(), b.team.team.id),
            None => return,
        };
        let (other_pos, other_team) = match self.building(other) {
            Some(b) => (b.tile_pos(), b.team.team.id),
            None => return,
        };

        if let Some(power) = self.building_mut(id).and_then(|b| b.power.as_mut()) {
            if !power.links.contains(&other_pos) {
                power.links.push(other_pos);
            }
        }
        if team == other_team {
            if let Some(power) = self.building_mut(other).and_then(|b| b.power.as_mut()) {
                if !power.links.contains(&id_pos) {
                    power.links.push(id_pos);
                }
            }
        }

        if let (Some(a), Some(b)) = (self.power_graph_of(id), self.power_graph_of(other)) {
            self.power_add_graph(a, b);
        }
    }

    /// Removes a node link and reflows both sides into fresh graphs.
    pub fn node_unlink(&mut self, id: BuildId, other: BuildId) {
        let (id_pos, other_pos) = match (self.building(id), self.building(other)) {
            (Some(a), Some(b)) => (a.tile_pos(), b.tile_pos()),
            _ => return,
        };
        if let Some(power) = self.building_mut(id).and_then(|b| b.power.as_mut()) {
            power.links.retain(|&l| l != other_pos);
        }
        if let Some(power) = self.building_mut(other).and_then(|b| b.power.as_mut()) {
            power.links.retain(|&l| l != id_pos);
        }

        let old = self.power_graph_of(id);
        let g1 = self.new_power_graph();
        self.power_reflow(g1, id);
        if self.power_graph_of(other).is_some() {
            let g2 = self.new_power_graph();
            self.power_reflow(g2, other);
        }
        if let Some(old) = old {
            self.power_clear(old);
        }
    }

    /// `PowerNodeBuild.placed()` — auto-links the node.
    pub fn node_autolink(&mut self, id: BuildId) {
        let (autolink, max_nodes) = match self.building(id) {
            Some(b) => (b.block.autolink, b.block.max_nodes as usize),
            None => return,
        };
        if !autolink {
            return;
        }
        let existing = self
            .building(id)
            .and_then(|b| b.power.as_ref().map(|p| p.links.len()))
            .unwrap_or(0);
        let mut remaining = max_nodes.saturating_sub(existing);
        let links = self.node_potential_links(id);
        for other in links {
            if remaining == 0 {
                break;
            }
            self.node_link(id, other);
            remaining -= 1;
        }
    }
}
