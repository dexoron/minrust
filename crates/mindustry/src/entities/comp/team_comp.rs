//! Mirrors `mindustry.entities.comp.TeamComp`; generated interface `Teamc`.
//!
//! `cheating()`, `inFogTo()`, `core()`, `closestCore()` and
//! `closestEnemyCore()` depend on `GameState`/`Rules`/fog and are not ported yet.

use std::sync::Arc;

use crate::game::Team;

use super::entity_comp::Entityc;

/// Team interface (generated `Teamc`).
pub trait Teamc: Entityc {
    fn team(&self) -> &Arc<Team>;
    fn set_team(&mut self, team: Arc<Team>);
}

/// The fields owned by `TeamComp`.
#[derive(Debug)]
pub struct TeamComp {
    pub team: Arc<Team>,
}

impl TeamComp {
    pub fn new(team: Arc<Team>) -> Self {
        TeamComp { team }
    }

    /// Defaults to `Team.derelict`, like the Java field initializer.
    pub fn derelict() -> Self {
        TeamComp { team: crate::game::team(0).clone() }
    }
}

impl Default for TeamComp {
    fn default() -> Self {
        TeamComp::derelict()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::comp::{EntityComp, Posc, PosComp};

    #[derive(Debug)]
    struct Demo {
        entity: EntityComp,
        pos: PosComp,
        team: TeamComp,
    }

    impl Entityc for Demo {
        fn id(&self) -> i32 {
            self.entity.id
        }
        fn is_added(&self) -> bool {
            self.entity.added
        }
        fn set_added(&mut self, added: bool) {
            self.entity.added = added;
        }
    }

    impl Posc for Demo {
        fn get_x(&self) -> f32 {
            self.pos.x
        }
        fn get_y(&self) -> f32 {
            self.pos.y
        }
        fn set_xy(&mut self, x: f32, y: f32) {
            self.pos.x = x;
            self.pos.y = y;
        }
    }

    impl Teamc for Demo {
        fn team(&self) -> &Arc<Team> {
            &self.team.team
        }
        fn set_team(&mut self, team: Arc<Team>) {
            self.team.team = team;
        }
    }

    #[test]
    fn defaults_to_derelict_and_can_change() {
        let mut d = Demo { entity: EntityComp::new(), pos: PosComp::new(), team: TeamComp::default() };
        assert_eq!(d.team().name, "derelict");
        d.set_team(crate::game::team(2).clone());
        assert_eq!(d.team().name, "crux");
        assert_eq!(d.team().id, 2);
    }
}