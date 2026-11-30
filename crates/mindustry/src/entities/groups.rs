//! Mirrors the `Groups` class generated from `mindustry.entities.GroupDefs`
//! and the entity `@GroupDef` annotations.
//!
//! Java keeps these as `public static` fields initialized by `Groups.init()`.
//! Following this port's "no global `Vars`" rule, the registry is an explicit
//! value: create it once and pass it around (a global can be added together
//! with `GameState`).
//!
//! Group layout (from `GroupDefs`):
//! `all`, `effect`, `player`, `bullet`, `unit`, `build`, `sync`, `draw`,
//! `weather`, `powerGraph`. Only the groups whose entity types exist are
//! present so far (`all`, `unit`); the rest are TODO.

use super::entity_group::EntityGroup;
use super::unit::Unit;

/// Entity groups, in the order `GroupDefs` declares them.
#[derive(Default)]
pub struct Groups {
    /// Java's `all` group excludes units, bullets, players, effect states and
    /// power-graph updaters, so with only `Unit` ported it stays empty.
    pub all: EntityGroup<Unit>,
    /// Spatial group with id mapping in Java; both are unported here.
    pub unit: EntityGroup<Unit>,
}

impl Groups {
    pub fn new() -> Self {
        Groups::default()
    }

    /// Mirrors `Groups.clear()`.
    pub fn clear(&mut self) {
        self.all.clear();
        self.unit.clear();
    }

    /// Updates the groups flagged `update = true` in `GroupDefs`. In Java that
    /// is `all` and `build`; `unit` is updated explicitly by the game loop.
    pub fn update(&mut self) {
        self.all.update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::entities::comp::{StatusRefs, Velc};
    use crate::entities::comp::Posc;
    use crate::entities::Entityc;
    use crate::r#type::UnitType;
    use std::sync::Arc;

    fn setup() -> (StatusEffects, Arc<crate::game::Team>) {
        let mut loader = ContentLoader::new();
        let statuses = StatusEffects::load(&mut loader);
        loader.init();
        (statuses, crate::game::team(1).clone())
    }

    fn spawn(s: &StatusEffects, team: Arc<crate::game::Team>) -> Unit {
        let mut ty = UnitType::new("dagger");
        ty.init();
        let refs = StatusRefs::new(s.none.clone(), s.boss.clone(), s.dynamic.clone());
        Unit::new(Arc::new(ty), team, refs)
    }

    #[test]
    fn groups_track_units_by_id() {
        let (s, team) = setup();
        let mut groups = Groups::new();

        let a = spawn(&s, team.clone());
        let b = spawn(&s, team);
        let (a_id, b_id) = (a.id(), b.id());

        groups.unit.add(a);
        groups.unit.add(b);
        assert_eq!(groups.unit.size(), 2);
        assert!(groups.unit.get_by_id(a_id).is_some());
        assert!(groups.unit.get_by_id(b_id).is_some());
        assert!(groups.all.is_empty());

        let removed = groups.unit.remove_by_id(a_id).unwrap();
        assert_eq!(removed.id(), a_id);
        // Java `EntityGroup.removeIndex` does not touch the entity; only the
        // generated `remove()` does.
        assert!(removed.is_added());
        assert_eq!(groups.unit.size(), 1);

        // `Entityc::remove` is the entity-side half.
        let mut removed = removed;
        Entityc::remove(&mut removed);
        assert!(!removed.is_added());

        groups.clear();
        assert!(groups.unit.is_empty());
    }

    #[test]
    fn group_update_ticks_entities() {
        let (s, team) = setup();
        let mut groups = Groups::new();
        let mut u = spawn(&s, team);
        u.add();
        u.vel_mut().set_xy(2.0, 0.0);
        groups.unit.add(u);

        groups.unit.update();
        assert_eq!(groups.unit.first().unwrap().get_x(), 2.0);

        // `all` excludes units in Java, so the unit group is the one that moves.
        groups.update();
        assert!(groups.all.is_empty());
    }
}
