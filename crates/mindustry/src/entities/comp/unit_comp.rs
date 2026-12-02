//! Mirrors the shared `mindustry.entities.comp.Unitc` interface.

use crate::r#type::UnitType;

use super::entity_comp::Entityc;
use super::pos_comp::Posc;

/// Common unit-facing queries used by targeting and movement components.
pub trait Unitc: Entityc + Posc {
    fn unit_type(&self) -> &UnitType;
    fn elevation(&self) -> f32;

    fn is_grounded(&self) -> bool {
        self.elevation() < 0.001
    }

    fn is_flying(&self) -> bool {
        self.elevation() >= 0.09
    }

    fn check_target(&self, air: bool, ground: bool) -> bool {
        (self.is_flying() && air) || (self.is_grounded() && ground)
    }

    fn team_targetable(&self) -> bool {
        self.unit_type().targetable
    }

    /// Convenience helper matching the Java `Unitc` team-independent type test.
    fn type_name(&self) -> &str {
        &self.unit_type().name
    }
}
