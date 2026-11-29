//! Mirrors `mindustry.game.Team` and the static `Team.all`/`baseTeams` registry.
//!
//! Java keeps 256 teams in static arrays built by a static initializer. Here a
//! [`TeamRegistry`] is built deterministically by [`TeamRegistry::load`] and
//! exposed through a `LazyLock` global (`teams()` / `team(id)`), which mirrors
//! the static accessors while keeping construction explicit and testable.
//!
//! Methods that depend on `GameState`/`Rules`/`TeamData` (`items`, `rules`,
//! `data`, `core`, `active`, `isAlive`, `isAI`, ...) are not ported yet.

use std::sync::{Arc, LazyLock};

use arc::graphics::Color;
use arc::math::rand::Rand;

use crate::graphics::Pal;

/// A team.
#[derive(Debug)]
pub struct Team {
    pub id: i32,
    pub name: String,
    pub color: Color,
    pub palette: [Color; 3],
    pub palettei: [i32; 3],
    pub ignore_unit_cap: bool,
    pub emoji: String,
    pub has_palette: bool,
}

impl Team {
    /// `Team(int id, String name, Color color)`.
    pub fn new(id: i32, name: impl Into<String>, color: Color) -> Self {
        let mut team = Team {
            id,
            name: name.into(),
            color,
            palette: [Color::CLEAR; 3],
            palettei: [0; 3],
            ignore_unit_cap: false,
            emoji: String::new(),
            has_palette: false,
        };
        team.set_palette(color);
        team
    }

    /// `Team(int id, String name, Color color, Color pal1, Color pal2, Color pal3)`.
    pub fn with_palette(
        id: i32,
        name: impl Into<String>,
        color: Color,
        pal1: Color,
        pal2: Color,
        pal3: Color,
    ) -> Self {
        let mut team = Team::new(id, name, color);
        team.set_palette3(pal1, pal2, pal3);
        team.color = color;
        team
    }

    /// Specifies a 3-color team palette derived from one color.
    pub fn set_palette(&mut self, color: Color) {
        let mut pal2 = color;
        pal2.mul_f(0.75);
        let mut pal3 = color;
        pal3.mul_f(0.5);
        self.set_palette3(color, pal2, pal3);
        self.has_palette = false;
    }

    /// Specifies a 3-color team palette.
    pub fn set_palette3(&mut self, pal1: Color, pal2: Color, pal3: Color) {
        self.color = pal1;
        self.palette = [pal1, pal2, pal3];
        for i in 0..3 {
            self.palettei[i] = self.palette[i].rgba();
        }
        self.has_palette = true;
    }

    /// Localized team name. Bundles are not ported, so this is the raw name.
    pub fn localized(&self) -> &str {
        &self.name
    }

    pub fn colored_name(&self) -> String {
        format!("{}[#{}]{}[]", self.emoji, self.color, self.localized())
    }

    pub fn compare_to(&self, other: &Team) -> std::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

impl std::fmt::Display for Team {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for Team {}

/// The 256 registered teams (mirrors `Team.all` / `Team.baseTeams`).
pub struct TeamRegistry {
    pub derelict: Arc<Team>,
    pub sharded: Arc<Team>,
    pub crux: Arc<Team>,
    pub malis: Arc<Team>,
    pub green: Arc<Team>,
    pub blue: Arc<Team>,
    pub neoplastic: Arc<Team>,
    all: Vec<Arc<Team>>,
    base_teams: Vec<Arc<Team>>,
}

impl TeamRegistry {
    /// Creates all teams (mirrors the `Team` static initializer).
    pub fn load() -> Self {
        let derelict = Arc::new(Team::new(0, "derelict", Color::value_of("4d4e58")));

        let sharded = Arc::new(Team::with_palette(
            1,
            "sharded",
            Pal::ACCENT,
            Color::value_of("ffd37f"),
            Color::value_of("eab678"),
            Color::value_of("d4816b"),
        ));
        let crux = Arc::new(Team::with_palette(
            2,
            "crux",
            Color::value_of("f25555"),
            Color::value_of("fc8e6c"),
            Color::value_of("f25555"),
            Color::value_of("a04553"),
        ));
        let malis = Arc::new(Team::with_palette(
            3,
            "malis",
            Color::value_of("a27ce5"),
            Color::value_of("c7a4f5"),
            Color::value_of("896fd6"),
            Color::value_of("504cba"),
        ));
        let green = Arc::new(Team::new(4, "green", Color::value_of("54d67d")));
        let blue = Arc::new(Team::new(5, "blue", Color::value_of("6c87fd")));
        let neoplastic = {
            let mut t = Team::new(6, "neoplastic", Color::value_of("e05438"));
            t.ignore_unit_cap = true;
            Arc::new(t)
        };

        // Deterministic placeholder teams, matching the Java static initializer.
        let mut rand = Rand::from_seed(8);
        // fix random seed shift caused by new team
        for _ in 0..3 {
            rand.next_float();
        }

        let mut all = vec![
            derelict.clone(),
            sharded.clone(),
            crux.clone(),
            malis.clone(),
            green.clone(),
            blue.clone(),
            neoplastic.clone(),
        ];
        for i in 7..256 {
            let color = Color::hsv_to_rgb(
                360.0 * rand.next_float(),
                100.0 * rand.random_range(0.4, 1.0),
                100.0 * rand.random_range(0.6, 1.0),
                1.0,
            );
            all.push(Arc::new(Team::new(i, format!("team#{i}"), color)));
        }

        let base_teams = all[0..6].to_vec();

        TeamRegistry { derelict, sharded, crux, malis, green, blue, neoplastic, all, base_teams }
    }

    /// Mirrors `Team.get(int)`: `all[((byte)id) & 0xff]`.
    pub fn get(&self, id: i32) -> &Arc<Team> {
        &self.all[(id as u8) as usize]
    }

    pub fn all(&self) -> &[Arc<Team>] {
        &self.all
    }

    pub fn base_teams(&self) -> &[Arc<Team>] {
        &self.base_teams
    }
}

static REGISTRY: LazyLock<TeamRegistry> = LazyLock::new(TeamRegistry::load);

/// Global team registry (mirrors the static `Team.all`).
pub fn teams() -> &'static TeamRegistry {
    &REGISTRY
}

/// `Team.get(id)` on the global registry.
pub fn team(id: i32) -> &'static Arc<Team> {
    teams().get(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_256_teams() {
        let r = TeamRegistry::load();
        assert_eq!(r.all().len(), 256);
        assert_eq!(r.base_teams().len(), 6);
        assert_eq!(r.derelict.id, 0);
        assert_eq!(r.crux.id, 2);
        assert_eq!(r.neoplastic.id, 6);
    }

    #[test]
    fn named_team_props() {
        let r = TeamRegistry::load();
        assert_eq!(r.crux.color, Color::value_of("f25555"));
        assert_eq!(r.crux.palette[0], Color::value_of("fc8e6c"));
        assert!(r.crux.has_palette);
        assert!(r.neoplastic.ignore_unit_cap);
        assert!(!r.green.has_palette);
        // derived palette for non-palette teams
        let mut expected = Color::value_of("54d67d");
        expected.mul_f(0.75);
        assert_eq!(r.green.palette[1], expected);
    }

    #[test]
    fn get_wraps_like_byte_cast() {
        let r = TeamRegistry::load();
        assert_eq!(r.get(0).id, 0);
        assert_eq!(r.get(256).id, 0); // (byte)256 == 0
        assert_eq!(r.get(7).id, 7);
        assert_eq!(team(2).name, "crux");
    }

    #[test]
    fn placeholder_teams_are_distinct() {
        let r = TeamRegistry::load();
        assert_eq!(r.get(7).name, "team#7");
        assert_eq!(r.get(255).name, "team#255");
        // determinism: same seed -> same color
        let r2 = TeamRegistry::load();
        assert_eq!(r.get(7).color, r2.get(7).color);
        assert_eq!(r.get(255).color, r2.get(255).color);
    }
}