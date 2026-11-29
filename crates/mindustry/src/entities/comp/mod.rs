//! Mirrors `mindustry.entities.comp`. Each file corresponds to one component.

mod damage_comp;
mod entity_comp;
mod health_comp;
mod pos_comp;
mod rot_comp;
mod team_comp;
mod timed_comp;
mod timed_kill_comp;
mod timer_comp;
mod vel_comp;

pub use damage_comp::{DamageComp, Damagec};
pub use entity_comp::{Entityc, EntityComp};
pub use health_comp::{Healthc, HealthComp, HIT_DURATION};
pub use pos_comp::{Posc, PosComp};
pub use rot_comp::{Rotc, RotComp};
pub use team_comp::{TeamComp, Teamc};
pub use timed_comp::{TimedComp, Timedc};
pub use timed_kill_comp::{TimedKillComp, TimedKillc};
pub use timer_comp::{TimerComp, Timerc};
pub use vel_comp::{VelComp, Velc};