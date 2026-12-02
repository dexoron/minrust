//! Mirrors `mindustry.entities.comp`. Each file corresponds to one component.

mod damage_comp;
mod entity_comp;
mod health_comp;
mod hitbox_comp;
mod items_comp;
mod owner_comp;
mod physics_comp;
mod pos_comp;
mod rot_comp;
mod shield_comp;
mod status_comp;
mod team_comp;
mod timed_comp;
mod timed_kill_comp;
mod timer_comp;
mod unit_comp;
mod vel_comp;

pub use damage_comp::{DamageComp, Damagec};
pub use entity_comp::{EntityComp, Entityc};
pub use health_comp::{HealthComp, Healthc, HIT_DURATION};
pub use hitbox_comp::{HitboxComp, Hitboxc};
pub use items_comp::{ItemsComp, Itemsc};
pub use owner_comp::{OwnerComp, Ownerc};
pub use physics_comp::{PhysicsComp, Physicsc};
pub use pos_comp::{PosComp, Posc};
pub use rot_comp::{RotComp, Rotc};
pub use shield_comp::{ShieldComp, Shieldc};
pub use status_comp::{StatusComp, StatusRefs, Statusc};
pub use team_comp::{TeamComp, Teamc};
pub use timed_comp::{TimedComp, Timedc};
pub use timed_kill_comp::{TimedKillComp, TimedKillc};
pub use timer_comp::{TimerComp, Timerc};
pub use unit_comp::Unitc;
pub use vel_comp::{VelComp, Velc};
