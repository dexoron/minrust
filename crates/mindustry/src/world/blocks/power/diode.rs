//! Mirrors `mindustry.world.blocks.power.PowerDiode`.

use arc::math::Mathf;

use crate::world::building::BuildId;
use crate::world::{Block, World};

/// Creates a `PowerDiode` (`PowerDiode(String)`).
pub fn power_diode(name: impl Into<String>) -> Block {
    let mut b = Block::new(name);
    b.rotate = true;
    b.update = true;
    b.solid = true;
    b.insulated = true;
    b.no_update_disabled = true;
    b.can_overdrive = false;
    b.is_diode = true;
    b
}

impl World {
    /// `PowerDiodeBuild.updateTile()`.
    pub fn update_diode(&mut self, id: BuildId) {
        let (Some(front), Some(back)) = (self.build_side(id, 0), self.build_side(id, 2)) else {
            return;
        };

        let (front_has, back_has, same_team) = match (
            self.building(front),
            self.building(back),
            self.building(id),
        ) {
            (Some(f), Some(bk), Some(s)) => (
                f.block.has_power,
                bk.block.has_power,
                f.team.team.id == s.team.team.id && bk.team.team.id == s.team.team.id,
            ),
            _ => return,
        };
        if !front_has || !back_has || !same_team {
            return;
        }

        let (Some(back_graph), Some(front_graph)) =
            (self.power_graph_of(back), self.power_graph_of(front))
        else {
            return;
        };
        if back_graph == front_graph {
            return;
        }

        let back_stored = self.get_battery_stored(back_graph);
        let back_capacity = self.get_total_battery_capacity(back_graph);
        let front_stored = self.get_battery_stored(front_graph);
        let front_capacity = self.get_total_battery_capacity(front_graph);

        let back_frac = if back_capacity > 0.0 { back_stored / back_capacity } else { 0.0 };
        let front_frac = if front_capacity > 0.0 {
            front_stored / front_capacity
        } else {
            0.0
        };
        if back_frac <= front_frac {
            return;
        }

        let total = front_capacity + back_capacity;
        let target_percentage = if total > 0.0 {
            (front_stored + back_stored) / total
        } else {
            0.0
        };
        let mut amount = (target_percentage * front_capacity - front_stored) / 2.0;
        amount = Mathf::clamp_f(amount, 0.0, front_capacity - front_stored);

        self.power_transfer(back_graph, -amount);
        self.power_transfer(front_graph, amount);
    }
}
