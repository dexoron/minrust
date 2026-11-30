//! Mirrors `mindustry.type.UnitType` — **partial**.
//!
//! Only the fields read by the ported components are present so far (status
//! effects, movement, physics, items). Content registration
//! (`UnlockableContent`), weapons, abilities, controllers and drawing are TODO.

use arc::math::Mathf;
use arc::structs::ObjectSet;
use arc::util::Time;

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

    /// Raw health amount.
    pub health: f32,
    /// Incoming damage is reduced by this amount.
    pub armor: f32,
    /// Item capacity; `< 0` is resolved from `hit_size` in [`UnitType::init`].
    pub item_capacity: i32,

    /// If true, the unit is always at elevation 1.
    pub flying: bool,
    /// If false, this unit cannot be hit by bullets or explosions.
    pub hittable: bool,
    /// If false, this unit is not targeted by anything.
    pub targetable: bool,
    /// If false, this unit does not take damage and cannot be killed.
    pub killable: bool,
    /// If false, this unit does not physically collide with others.
    pub physics: bool,
    /// If false, this unit ignores the unit cap and can be spawned infinitely.
    pub use_unit_cap: bool,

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

            health: 200.0,
            armor: 0.0,
            item_capacity: -1,

            flying: false,
            hittable: true,
            targetable: true,
            killable: true,
            physics: true,
            use_unit_cap: true,

            immunities: ObjectSet::new(),
        }
    }

    /// Mirrors the derived-capacity step of `UnitType.init()`.
    pub fn init(&mut self) {
        if self.item_capacity < 0 {
            self.item_capacity = Mathf::round(self.hit_size * 4.0).max(10);
        }
    }

    /// Java `UnitType.update(Unit)` — the type-driven portion. Only the
    /// elevation/boosting parts that the ported components depend on exist.
    pub fn update(&self, elevation: &mut f32) {
        if self.flying {
            *elevation = 1.0;
        }
        let _ = Time::delta();
    }

    /// Whether the unit is hittable (`type.hittable(unit)`); payload and
    /// invincibility checks are TODO.
    pub fn hittable(&self) -> bool {
        self.hittable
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
        assert_eq!(t.health, 200.0);
        assert_eq!(t.item_capacity, -1);
        assert!(!t.hovering);
        assert!(t.hittable && t.physics && t.use_unit_cap);
        assert!(t.immunities.is_empty());
    }

    #[test]
    fn init_derives_item_capacity() {
        let mut t = UnitType::new("a");
        t.hit_size = 6.0;
        t.init();
        assert_eq!(t.item_capacity, 24); // round(6*4) = 24, above the 10 floor

        let mut small = UnitType::new("b");
        small.hit_size = 1.0;
        small.init();
        assert_eq!(small.item_capacity, 10);

        let mut explicit = UnitType::new("c");
        explicit.item_capacity = 40;
        explicit.init();
        assert_eq!(explicit.item_capacity, 40);
    }

    #[test]
    fn flying_forces_elevation() {
        let mut t = UnitType::new("flare");
        t.flying = true;
        let mut elevation = 0.0;
        t.update(&mut elevation);
        assert_eq!(elevation, 1.0);

        t.flying = false;
        let mut e2 = 0.3;
        t.update(&mut e2);
        assert_eq!(e2, 0.3);
    }
}
