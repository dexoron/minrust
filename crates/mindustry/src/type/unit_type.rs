//! Mirrors `mindustry.type.UnitType` — the simulation-relevant part.
//!
//! Ported: all movement/combat/AI flags and numeric fields that the ported
//! components read, default values from `UnitType.java`, `init()` derivation of
//! `itemCapacity`, and the `update()`/`hittable()`/`targetable()` helpers.
//!
//! TODO: weapons, abilities, controllers, plans, `setStats`, sprite/icon
//! generation, `load()`, `createController`, `copy()` — they need `Weapon`,
//! `Ability`, `UnitController` and the render layer.

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use arc::graphics::Color;
use arc::math::Mathf;
use arc::structs::ObjectSet;
use arc::util::Time;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};
use crate::graphics::Pal;

/// A unit type.
#[derive(Debug)]
pub struct UnitType {
    base: ContentBase,
    pub name: String,
    pub localized_name: String,
    pub description: Option<String>,
    pub always_unlocked: bool,
    pub hidden: bool,
    unlocked: AtomicBool,

    // --- movement ---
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
    /// Minimum distance from this unit that weapons can target.
    pub aim_dst: f32,
    /// Whether this unit is hovering.
    pub hovering: bool,
    /// Whether this unit is always at elevation 1.
    pub flying: bool,
    /// Whether this flying unit should wobble around.
    pub wobble: bool,
    /// Whether the unit can move in any direction regardless of rotation.
    pub omni_movement: bool,
    /// Whether the unit faces its moving direction before actually moving.
    pub rotate_move_first: bool,
    /// Elevation of shadow drawn under this ground unit (visual only).
    pub shadow_elevation: f32,
    /// Backwards engine offset from center of unit.
    pub engine_offset: f32,
    /// Main engine radius.
    pub engine_size: f32,
    /// Radius of light emitted; <0 for default.
    pub light_radius: f32,
    /// Light color opacity.
    pub light_opacity: f32,
    /// Fog view radius in tiles; <0 for automatic radius.
    pub fog_radius: f32,

    // --- health / damage ---
    /// Raw health amount.
    pub health: f32,
    /// Incoming damage is reduced by this amount.
    pub armor: f32,
    /// Multiplier for knockback this unit receives.
    pub knockback_multiplier: f32,
    /// Gravity multiplier used when falling.
    pub fall_speed: f32,
    /// Multiplier for health used for the wreck.
    pub wreck_health_multiplier: f32,
    /// Health threshold (fraction) below which a ground unit is destroyed.
    pub health_fraction: f32,

    // --- combat ---
    /// If true, this unit counts as an enemy in the wave counter.
    pub is_enemy: bool,
    /// Whether this unit tries to attack air units.
    pub target_air: bool,
    /// Whether this unit tries to attack ground units.
    pub target_ground: bool,
    /// If true, this unit will face its target when shooting/aiming.
    pub face_target: bool,
    /// If true, this flying unit circles around its target like a bomber.
    pub circle_target: bool,
    /// Radius for `circleTarget`.
    pub circle_target_radius: f32,
    /// If false, this unit has no weapons that can attack.
    pub can_attack: bool,
    /// If true, all weapons attack the same target.
    pub single_target: bool,
    /// If false, bullets/explosions cannot hit this unit.
    pub hittable: bool,
    /// If false, this unit is not targeted by anything.
    pub targetable: bool,
    /// If false, this unit does not take damage and cannot be killed.
    pub killable: bool,
    /// If false, this unit does not physically collide with others.
    pub physics: bool,
    /// If false, this unit ignores the unit cap.
    pub use_unit_cap: bool,
    /// If false, this unit cannot be moved into payloads.
    pub allowed_in_payloads: bool,
    /// If true, this unit can pick up units.
    pub pickup_units: bool,
    /// Payload capacity of this unit in world units^2.
    pub payload_capacity: f32,
    /// If true, this unit can be hit/targeted while carrying payloads.
    pub vulnerable_with_payloads: bool,
    /// If true, RTS AI units automatically attack things while moving.
    pub auto_find_target: bool,
    /// If false, 'under' blocks like conveyors are not targeted.
    pub target_under_blocks: bool,
    /// If true, this unit can boost into the air.
    pub can_boost: bool,
    /// If true, this unit always boosts when building.
    pub boost_when_building: bool,
    /// If true, this unit always boosts when mining.
    pub boost_when_mining: bool,
    /// If true, this unit will always shoot while moving regardless of slowdown.
    pub always_shoot_when_moving: bool,

    // --- misc behaviour ---
    /// If true, this ground unit drowns in deep liquids.
    pub can_drown: bool,
    /// If false, no falling "corpse" is created when this unit dies.
    pub create_wreck: bool,
    /// If false, no scorch marks are created when it dies.
    pub create_scorch: bool,
    /// If true, the unit is drawn under effects/bullets.
    pub low_altitude: bool,
    /// If true, the unit will look at whatever it is building.
    pub rotate_to_building: bool,
    /// Whether the unit can heal blocks; initialized in `init()`.
    pub can_heal: bool,
    /// If true, this unit is bounded to map edges.
    pub bounded: bool,
    /// If true, this unit is detected as naval (set in `init()`).
    pub naval: bool,
    /// If true, units can be selected with the global selection hotkey.
    pub control_select_global: bool,
    /// If false, logic processors cannot control this unit.
    pub logic_controllable: bool,
    /// If false, players cannot control this unit.
    pub player_controllable: bool,
    /// Multiplier for how slowly this unit drowns.
    pub drown_time_multiplier: f32,
    /// Fractional movement penalty when strafing.
    pub strafe_penalty: f32,
    /// Multiplier for damage dealt when crashing (flying units).
    pub crash_damage_multiplier: f32,
    /// WIP target priority.
    pub target_priority: f32,
    /// Multiplier for cost of research in the tech tree.
    pub research_cost_multiplier: f32,
    /// Ticks until a missile accelerates to full speed.
    pub missile_accel_time: f32,
    /// Very rough DPS estimate; computed in `init()`.
    pub dps_estimate: f32,

    // --- items ---
    /// Item capacity; `< 0` is resolved from `hit_size` in [`UnitType::init`].
    pub item_capacity: i32,
    /// Visual backwards offset of items on the unit.
    pub item_offset_y: f32,
    /// If true, carried items are drawn.
    pub draw_items: bool,

    // --- visuals ---
    /// Color flashed when healed.
    pub heal_color: Color,
    /// Color of light emitted by this unit.
    pub light_color: Color,
    /// Override for unit shield color.
    pub shield_color: Option<Color>,
    /// If true, generates a square shadow.
    pub square_shape: bool,
    /// If false, the team indicator is not drawn.
    pub draw_cell: bool,
    /// If false, the unit shield is not drawn.
    pub draw_shields: bool,
    /// If false, the unit body is not drawn.
    pub draw_body: bool,
    /// If false, the soft shadow is not drawn.
    pub draw_soft_shadow: bool,
    /// If false, the unit is not drawn on the minimap.
    pub draw_minimap: bool,
    /// Whether this unit has a hover tooltip.
    pub hoverable: bool,

    /// Status effects this unit is immune to (stored as ids, see [`UnitType::immunities`]).
    pub immunities: ObjectSet<i16>,
}

impl UnitType {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        UnitType {
            base: ContentBase::new(),
            localized_name: name.clone(),
            name,
            description: None,
            always_unlocked: false,
            hidden: false,
            unlocked: AtomicBool::new(false),

            speed: 1.1,
            boost_multiplier: 1.0,
            floor_multiplier: 1.0,
            rotate_speed: 5.0,
            base_rotate_speed: 5.0,
            drag: 0.3,
            accel: 0.5,
            hit_size: 6.0,
            build_speed: -1.0,
            aim_dst: -1.0,
            hovering: false,
            flying: false,
            wobble: true,
            omni_movement: true,
            rotate_move_first: false,
            shadow_elevation: -1.0,
            engine_offset: 5.0,
            engine_size: 2.5,
            light_radius: -1.0,
            light_opacity: 0.6,
            fog_radius: -1.0,

            health: 200.0,
            armor: 0.0,
            knockback_multiplier: 1.0,
            fall_speed: 0.018,
            wreck_health_multiplier: 0.25,
            health_fraction: 1.0,

            is_enemy: true,
            target_air: true,
            target_ground: true,
            face_target: true,
            circle_target: false,
            circle_target_radius: 80.0,
            can_attack: true,
            single_target: false,
            hittable: true,
            targetable: true,
            killable: true,
            physics: true,
            use_unit_cap: true,
            allowed_in_payloads: true,
            pickup_units: true,
            payload_capacity: 8.0,
            vulnerable_with_payloads: false,
            auto_find_target: true,
            target_under_blocks: true,
            can_boost: false,
            boost_when_building: true,
            boost_when_mining: true,
            always_shoot_when_moving: false,

            can_drown: true,
            create_wreck: true,
            create_scorch: true,
            low_altitude: false,
            rotate_to_building: true,
            can_heal: false,
            bounded: true,
            naval: false,
            control_select_global: true,
            logic_controllable: true,
            player_controllable: true,
            drown_time_multiplier: 1.0,
            strafe_penalty: 0.5,
            crash_damage_multiplier: 1.0,
            target_priority: 0.0,
            research_cost_multiplier: 50.0,
            missile_accel_time: 0.0,
            dps_estimate: -1.0,

            item_capacity: -1,
            item_offset_y: 3.0,
            draw_items: true,

            heal_color: Pal::HEAL,
            light_color: Pal::POWER_LIGHT,
            shield_color: None,
            square_shape: false,
            draw_cell: true,
            draw_shields: true,
            draw_body: true,
            draw_soft_shadow: true,
            draw_minimap: true,
            hoverable: true,

            immunities: ObjectSet::new(),
        }
    }

    /// Mirrors the derived steps of `UnitType.init()`.
    ///
    /// Named `setup` because the inherent `init` would lose to
    /// [`Content::init`] in method resolution (same trap as `Liquid::setup`).
    pub fn setup(&mut self) {
        if self.item_capacity < 0 {
            // Java: `Mathf.round((int)(hitSize * 4f), 10)` — the two-arg
            // overload rounds *down* to a multiple of 10, then clamps to >= 10.
            self.item_capacity = Mathf::round_step((self.hit_size * 4.0) as i32, 10).max(10);
        }
        // Java: `naval = ...`; requires floor/`Env` checks, kept false here.
        self.can_heal = self.build_speed > 0.0;
    }

    /// Java `UnitType.update(Unit)` — only the type-driven elevation exists so
    /// far; `update()` on the unit runs the rest.
    pub fn update(&self, elevation: &mut f32) {
        if self.flying {
            *elevation = 1.0;
        }
        let _ = Time::delta();
    }

    /// Whether the unit is hittable (`type.hittable(unit)`; payload checks TODO).
    pub fn hittable(&self) -> bool {
        self.hittable
    }

    /// `UnitType.targetable(team)`; the team is only needed for payload checks.
    pub fn targetable(&self) -> bool {
        self.targetable
    }

    /// `UnitType.checkTarget(air, ground)` — whether this unit can be hit by
    /// weapons with the given target flags.
    pub fn check_target(&self, air: bool, ground: bool) -> bool {
        if self.flying {
            air
        } else {
            ground
        }
    }

    /// Whether this unit can shoot at the given targets (`canAttack`).
    pub fn can_attack_target(&self, air: bool, ground: bool) -> bool {
        self.can_attack && self.check_target(air, ground)
    }
}

impl Content for UnitType {
    fn content_type(&self) -> ContentType {
        ContentType::Unit
    }
    fn id(&self) -> i16 {
        self.base.id()
    }
    fn set_id(&self, id: i16) {
        self.base.set_id(id);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_mappable(&self) -> Option<&dyn MappableContent> {
        Some(self)
    }
    fn is_removed(&self) -> bool {
        self.base.removed()
    }
}

impl MappableContent for UnitType {
    fn name(&self) -> &str {
        &self.name
    }
}

impl UnlockableContent for UnitType {
    fn localized_name(&self) -> &str {
        &self.localized_name
    }
    fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
    fn always_unlocked(&self) -> bool {
        self.always_unlocked
    }
    fn unlocked(&self) -> bool {
        self.unlocked.load(AtomicOrdering::Relaxed)
    }
    fn unlock(&self) {
        if !self.unlocked() && !self.always_unlocked {
            self.unlocked.store(true, AtomicOrdering::Relaxed);
        }
    }
    fn lock(&self) {
        if self.unlocked() {
            self.unlocked.store(false, AtomicOrdering::Relaxed);
        }
    }
    fn is_hidden(&self) -> bool {
        self.hidden
    }
}

impl PartialEq for UnitType {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id() && self.name == other.name
    }
}
impl Eq for UnitType {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::ContentLoader;

    #[test]
    fn defaults_match_java() {
        let t = UnitType::new("dagger");
        assert_eq!(t.speed, 1.1);
        assert_eq!(t.boost_multiplier, 1.0);
        assert_eq!(t.drag, 0.3);
        assert_eq!(t.accel, 0.5);
        assert_eq!(t.hit_size, 6.0);
        assert_eq!(t.rotate_speed, 5.0);
        assert_eq!(t.build_speed, -1.0);
        assert_eq!(t.aim_dst, -1.0);
        assert_eq!(t.health, 200.0);
        assert_eq!(t.armor, 0.0);
        assert_eq!(t.knockback_multiplier, 1.0);
        assert_eq!(t.fall_speed, 0.018);
        assert_eq!(t.wreck_health_multiplier, 0.25);
        assert_eq!(t.strafe_penalty, 0.5);
        assert_eq!(t.payload_capacity, 8.0);
        assert_eq!(t.engine_offset, 5.0);
        assert_eq!(t.engine_size, 2.5);
        assert_eq!(t.item_capacity, -1);
        assert_eq!(t.item_offset_y, 3.0);
        assert_eq!(t.circle_target_radius, 80.0);
        assert!(t.is_enemy && t.target_air && t.target_ground && t.face_target);
        assert!(t.hittable && t.targetable && t.killable && t.physics && t.use_unit_cap);
        assert!(t.can_drown && t.create_wreck && t.create_scorch && t.bounded);
        assert!(t.omni_movement && t.auto_find_target && t.target_under_blocks);
        assert!(!t.flying && !t.hovering && !t.can_boost && !t.naval && !t.hidden);
        assert!(t.immunities.is_empty());
    }

    #[test]
    fn init_derives_item_capacity_and_heal() {
        let mut t = UnitType::new("a");
        t.hit_size = 6.0;
        t.setup();
        // Mathf.round(6*4, 10) = (24/10)*10 = 20
        assert_eq!(t.item_capacity, 20);

        let mut small = UnitType::new("b");
        small.hit_size = 1.0;
        small.setup();
        assert_eq!(small.item_capacity, 10);

        let mut builder = UnitType::new("c");
        builder.build_speed = 1.5;
        builder.setup();
        assert!(builder.can_heal);

        let mut explicit = UnitType::new("d");
        explicit.item_capacity = 40;
        explicit.setup();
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

    #[test]
    fn target_checks_follow_elevation() {
        let ground = UnitType::new("dagger");
        // target checks do not depend on init()
        assert!(ground.check_target(true, true));
        assert!(ground.check_target(false, true));
        assert!(!ground.check_target(true, false));

        let mut air = UnitType::new("flare");
        air.flying = true;
        assert!(air.check_target(true, false));
        assert!(!air.check_target(false, true));
    }

    #[test]
    fn registers_as_unit_content() {
        let mut loader = ContentLoader::new();
        let a = std::sync::Arc::new(UnitType::new("dagger"));
        let b = std::sync::Arc::new(UnitType::new("mace"));
        loader.handle_content(a.clone());
        loader.handle_content(b.clone());
        assert_eq!(a.id(), 0);
        assert_eq!(b.id(), 1);
        assert_eq!(loader.get_by(ContentType::Unit).len(), 2);
    }
}
