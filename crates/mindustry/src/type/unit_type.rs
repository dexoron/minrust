//! Mirrors `mindustry.type.UnitType` — **partial**.
//!
//! Only the fields needed by the ported components are present so far (status
//! effects, movement). Content registration (`UnlockableContent`), weapons,
//! abilities and drawing are still TODO.

use arc::structs::ObjectSet;

/// A unit type. Partial port of `UnitType`.
#[derive(Debug)]
pub struct UnitType {
    pub name: String,

    /// Movement speed (world units/t).
    pub speed: f32,
    /// Multiplier for speed when boosting.
    pub boost_multiplier: f32,
    /// How affected this unit is by terrain.
    pub floor_multiplier: f32,
    /// Body rotation speed in degrees/t.
    pub rotate_speed: f32,
    /// Mech base rotation speed in degrees/t.
    pub base_rotate_speed: f32,
    /// Movement drag as fraction.
    pub drag: f32,
    /// Acceleration as fraction of speed.
    pub accel: f32,
    /// Size of one side of the hitbox square.
    pub hit_size: f32,
    /// Building speed multiplier; <0 to disable.
    pub build_speed: f32,
    /// Whether this unit is hovering.
    pub hovering: bool,

    /// Status effect ids this unit is immune to.
    ///
    /// Java stores `ObjectSet<StatusEffect>`; ids are used here because
    /// `StatusEffect` does not implement `Hash`.
    pub immunities: ObjectSet<i16>,
}

impl UnitType {
    pub fn new(name: impl Into<String>) -> Self {
        UnitType {
            name: name.into(),
            speed: 1.1,
            boost_multiplier: 1.0,
            floor_multiplier: 1.0,
            rotate_speed: 5.0,
            base_rotate_speed: 5.0,
            drag: 0.3,
            accel: 0.5,
            hit_size: 6.0,
            build_speed: -1.0,
            hovering: false,
            immunities: ObjectSet::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_java() {
        let t = UnitType::new("dagger");
        assert_eq!(t.speed, 1.1);
        assert_eq!(t.drag, 0.3);
        assert_eq!(t.hit_size, 6.0);
        assert_eq!(t.build_speed, -1.0);
        assert!(!t.hovering);
        assert!(t.immunities.is_empty());
    }
}
