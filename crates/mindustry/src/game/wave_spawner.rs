//! Deterministic, headless wave spawning.

use std::sync::Arc;

use crate::entities::comp::{Hitboxc, Posc};
use crate::entities::{Groups, Unit};
use crate::game::{GameState, Team};
use crate::r#type::UnitType;

#[derive(Clone)]
pub struct WaveSpawner {
    pub enemy_team: Arc<Team>,
    pub unit_type: Arc<UnitType>,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub enabled: bool,
}

impl WaveSpawner {
    pub fn new(enemy_team: Arc<Team>, unit_type: Arc<UnitType>, x: f32, y: f32) -> Self {
        Self {
            enemy_team,
            unit_type,
            spawn_x: x,
            spawn_y: y,
            enabled: true,
        }
    }
    pub fn update(
        &self,
        state: &mut GameState,
        groups: &mut Groups,
        refs: crate::entities::StatusRefs,
    ) -> usize {
        if !self.enabled || !state.wave_ready() {
            return 0;
        }
        let count = state.rules.wave.max(1).min(20) as usize;
        for i in 0..count {
            let mut unit = Unit::new(
                self.unit_type.clone(),
                self.enemy_team.clone(),
                refs.clone(),
            );
            unit.set_xy(self.spawn_x + i as f32 * unit.hit_size(), self.spawn_y);
            groups.unit.add_spatial(unit);
        }
        state.advance_wave();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::ContentLoader;
    use crate::entities::comp::StatusRefs;
    use crate::game::Rules;
    use arc::math::geom::Rect;

    #[test]
    fn wave_spawner_creates_one_unit_per_wave_index() {
        let mut loader = ContentLoader::new();
        let statuses = StatusEffects::load(&mut loader);
        let mut ty = UnitType::new("wave-unit");
        ty.setup();
        let ty = Arc::new(ty);
        let refs = StatusRefs::new(
            statuses.none.clone(),
            statuses.boss.clone(),
            statuses.dynamic.clone(),
        );
        let mut state = GameState::new(Rules {
            wave_spacing: 1.0,
            ..Rules::default()
        });
        state.update(1.0);
        let mut groups = Groups::new(Rect::new(0.0, 0.0, 1000.0, 1000.0));
        let spawner = WaveSpawner::new(crate::game::team(2).clone(), ty, 10.0, 20.0);
        assert_eq!(spawner.update(&mut state, &mut groups, refs), 1);
        assert_eq!(groups.unit.size(), 1);
        assert_eq!(state.rules.wave, 2);
    }
}
