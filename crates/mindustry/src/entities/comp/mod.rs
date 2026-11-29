//! Mirrors `mindustry.entities.comp`. Each file corresponds to one component.

mod entity_comp;
mod health_comp;
mod pos_comp;
mod rot_comp;
mod team_comp;
mod vel_comp;

pub use entity_comp::{Entityc, EntityComp};
pub use health_comp::{Healthc, HealthComp, HIT_DURATION};
pub use pos_comp::{Posc, PosComp};
pub use rot_comp::{Rotc, RotComp};
pub use team_comp::{TeamComp, Teamc};
pub use vel_comp::{VelComp, Velc};