//! Headless counterpart of `mindustry.game.Rules`.

#[derive(Debug, Clone)]
pub struct Rules {
    pub wave_timer: bool,
    pub waves: bool,
    pub wave: i32,
    pub wave_time: f32,
    pub wave_spacing: f32,
    pub drop_zone_radius: f32,
    pub unit_cap: i32,
    pub enemy_core_build_radius: f32,
    pub solar_multiplier: f32,
    pub unit_health_multiplier: f32,
    pub unit_damage_multiplier: f32,
    pub default_team: TeamId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamId(pub i32);

impl Rules {
    pub fn new() -> Self {
        Self {
            wave_timer: true,
            waves: true,
            wave: 1,
            wave_time: 0.0,
            wave_spacing: 600.0,
            drop_zone_radius: 46.0,
            unit_cap: cap_default(),
            enemy_core_build_radius: core_radius_default(),
            solar_multiplier: 1.0,
            unit_health_multiplier: 1.0,
            unit_damage_multiplier: 1.0,
            default_team: TeamId(1),
        }
    }
}

const fn cap_default() -> i32 {
    50
}
const fn core_radius_default() -> f32 {
    45.0
}

impl Default for Rules {
    fn default() -> Self {
        Self::new()
    }
}
