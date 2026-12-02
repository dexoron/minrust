//! Headless game clock and rules state.

use super::Rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateStatus {
    Playing,
    Paused,
    GameOver,
    Menus,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub rules: Rules,
    pub status: GameStateStatus,
    pub tick: u64,
    pub game_time: f32,
    pub wave_time: f32,
}

impl GameState {
    pub fn new(rules: Rules) -> Self {
        Self {
            rules,
            status: GameStateStatus::Playing,
            tick: 0,
            game_time: 0.0,
            wave_time: 0.0,
        }
    }
    pub fn update(&mut self, delta: f32) {
        if self.status != GameStateStatus::Playing {
            return;
        }
        self.tick += 1;
        self.game_time += delta;
        self.wave_time += delta;
    }
    pub fn wave_ready(&self) -> bool {
        self.rules.waves && self.rules.wave_timer && self.wave_time >= self.rules.wave_spacing
    }
    pub fn advance_wave(&mut self) {
        self.rules.wave += 1;
        self.wave_time = 0.0;
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new(Rules::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_advances_and_starts_waves() {
        let mut state = GameState::new(Rules {
            wave_spacing: 5.0,
            ..Rules::default()
        });
        state.update(5.0);
        assert_eq!(state.tick, 1);
        assert!(state.wave_ready());
        state.advance_wave();
        assert_eq!(state.rules.wave, 2);
        assert_eq!(state.wave_time, 0.0);
    }
}
