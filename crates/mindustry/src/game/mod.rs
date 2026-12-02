//! Mirrors `mindustry.game`.

mod rules;
mod state;
mod team;
mod wave_spawner;

pub use rules::{Rules, TeamId};
pub use state::{GameState, GameStateStatus};
pub use team::{team, teams, Team, TeamRegistry};
pub use wave_spawner::WaveSpawner;
