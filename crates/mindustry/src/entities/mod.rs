//! Mirrors `mindustry.entities` — the Arc component/entity system.
//!
//! In Arc, `@Component` classes are merged into flat entity classes by an
//! annotation processor. Here components become traits (the generated `*c`
//! interfaces) with the component logic as **provided methods**, and entity
//! structs implement those traits by exposing field accessors. This keeps the
//! logic on the trait and the data on the entity, as in the original.

pub mod comp;

mod bullet;
mod bullet_type;
mod collisions;
pub mod effect;
mod entity_group;
mod fire;
mod groups;
mod puddle;
mod unit;

pub use bullet::Bullet;
pub use bullet_type::BulletType;
pub use collisions::{legs_solid, solid, water_solid, EntityCollisions, NeverSolid, SolidPred};
pub use comp::{
    DamageComp, Damagec, EntityComp, Entityc, HealthComp, Healthc, HitboxComp, Hitboxc, ItemsComp,
    Itemsc, OwnerComp, Ownerc, PhysicsComp, Physicsc, PosComp, Posc, RotComp, Rotc, ShieldComp,
    Shieldc, StatusComp, StatusRefs, Statusc, TeamComp, Teamc, TimedComp, TimedKillComp,
    TimedKillc, Timedc, TimerComp, Timerc, Unitc, VelComp, Velc,
};
pub use effect::Effect;
pub use entity_group::EntityGroup;
pub use entity_group::{check_next_id, next_id};
pub use fire::Fire;
pub use groups::Groups;
pub use puddle::Puddle;
pub use unit::Unit;
