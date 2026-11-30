//! Mirrors `mindustry.type.Liquid`.

use std::any::Any;
use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use arc::graphics::Color;
use arc::structs::ObjectSet;
use arc::util::Time;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};
use crate::entities::Effect;
use crate::r#type::{CellLiquid, StatusEffect};
use std::sync::Arc;

/// A better name for this class would be "fluid", but it's too late for that.
#[derive(Debug)]
pub struct Liquid {
    base: ContentBase,
    pub name: String,
    pub localized_name: String,
    pub description: Option<String>,
    pub details: Option<String>,
    pub credit: Option<String>,
    pub always_unlocked: bool,
    pub inline_description: bool,
    pub hide_details: bool,
    pub hide_database: bool,
    pub generate_icons: bool,
    pub selection_size: f32,
    unlocked: AtomicBool,

    /// If true, this fluid is treated as a gas (and does not create puddles).
    pub gas: bool,
    /// Color used in pipes and on the ground.
    pub color: Color,
    /// Color of this liquid in gas form.
    pub gas_color: Color,
    /// Color used in bars.
    pub bar_color: Option<Color>,
    /// Color used to draw lights.
    pub light_color: Color,
    /// 0-1 flammability.
    pub flammability: f32,
    /// 0.5 is 'room' temperature.
    pub temperature: f32,
    /// How much heat this liquid can store.
    pub heat_capacity: f32,
    /// How thick this liquid is.
    pub viscosity: f32,
    /// How prone to exploding this liquid is, when heated.
    pub explosiveness: f32,
    /// Whether this fluid reacts in blocks at all.
    pub block_reactive: bool,
    /// If false, this liquid cannot be a coolant.
    pub coolant: bool,
    /// If true, this liquid can move through blocks as a puddle.
    pub move_through_blocks: bool,
    /// If true, this liquid can be incinerated.
    pub incinerable: bool,
    /// Particle effect rate spacing in ticks.
    pub particle_spacing: f32,
    /// Temperature at which this liquid vaporizes.
    pub boil_point: f32,
    /// If true, puddle size is capped.
    pub cap_puddles: bool,
    /// If true, this liquid is hidden in most UI.
    pub hidden: bool,
    /// The associated status effect.
    pub effect: Option<Arc<StatusEffect>>,
    /// Effect shown in puddles (`None` == `Fx.none`).
    pub particle_effect: Option<Arc<Effect>>,
    /// Effect when this liquid vaporizes (`None` == `Fx.vapor`).
    pub vapor_effect: Option<Arc<Effect>>,
    /// Liquids this puddle can stay on (e.g. oil on water); stored as ids.
    pub can_stay_on: ObjectSet<i16>,
    /// Cell-liquid behaviour, set for [`CellLiquid`](crate::r#type::CellLiquid).
    pub cell: Option<CellLiquid>,
}

impl Liquid {
    /// Static animation frame count.
    pub const ANIMATION_FRAMES: i32 = 50;
    pub const ANIMATION_SCALE_GAS: f32 = 190.0;
    pub const ANIMATION_SCALE_LIQUID: f32 = 230.0;

    pub fn new(name: impl Into<String>, color: Color) -> Self {
        let name = name.into();
        Liquid {
            base: ContentBase::new(),
            localized_name: name.clone(),
            name,
            description: None,
            details: None,
            credit: None,
            always_unlocked: false,
            inline_description: true,
            hide_details: true,
            hide_database: false,
            generate_icons: true,
            selection_size: 24.0,
            unlocked: AtomicBool::new(false),

            gas: false,
            color,
            gas_color: Color::LIGHT_GRAY,
            bar_color: None,
            light_color: Color::CLEAR,
            flammability: 0.0,
            temperature: 0.5,
            heat_capacity: 0.5,
            viscosity: 0.5,
            explosiveness: 0.0,
            block_reactive: true,
            coolant: true,
            move_through_blocks: false,
            incinerable: true,
            particle_spacing: 60.0,
            boil_point: 2.0,
            cap_puddles: true,
            hidden: false,
            effect: None,
            particle_effect: None,
            vapor_effect: None,
            can_stay_on: ObjectSet::new(),
            cell: None,
        }
    }

    /// Mirrors `Liquid.init()`.
    ///
    /// In Java this is the `Content.init()` override and mutates fields; here it
    /// is an inherent `&mut self` method (named `setup` to avoid colliding with
    /// the `Content::init` trait method) meant to be called once, right after the
    /// liquid is configured and before it is shared as `Arc`.
    pub fn setup(&mut self) {
        if self.gas {
            // always "boils", it's a gas
            self.boil_point = -1.0;
            // ensure no accidental global mutation
            self.color = self.color.cpy();
            // all gases are transparent
            self.color.a = 0.6;
            // for gases, gas color is implicitly their color
            self.gas_color = self.color;
            if self.bar_color.is_none() {
                let mut bar = self.color.cpy();
                bar.a = 1.0;
                self.bar_color = Some(bar);
            }
        }
    }

    pub fn animation_frame(&self) -> i32 {
        let scale = if self.gas { Self::ANIMATION_SCALE_GAS } else { Self::ANIMATION_SCALE_LIQUID };
        ((Time::time() / scale * Self::ANIMATION_FRAMES as f32 + self.id() as f32 * 5.0) as i32)
            % Self::ANIMATION_FRAMES
    }

    pub fn can_extinguish(&self) -> bool {
        self.flammability < 0.1 && self.temperature <= 0.5
    }

    pub fn bar_color(&self) -> Color {
        if let Some(bar) = self.bar_color {
            bar
        } else {
            self.color
        }
    }

    /// Mirrors `Liquid.react(Liquid, amount, tile, x, y)`; `amount` is the
    /// returned absorption. Cell liquids absorb their spread target.
    ///
    /// TODO: the `Tile`/coordinates arguments are unused upstream except by
    /// subclasses, so they are omitted until `world` exists.
    pub fn react(&self, other_id: i16, amount: f32) -> f32 {
        match &self.cell {
            Some(cell) => cell.react(other_id, amount),
            None => 0.0,
        }
    }

    /// Whether this liquid can stay on `other` (Java `canStayOn`).
    pub fn can_stay_on(&self, other_id: i16) -> bool {
        self.can_stay_on.contains(&other_id)
    }

    /// Whether this liquid will boil in this global environment
    /// (`Attribute.heat` is not ported, so the ambient heat is 0).
    pub fn will_boil(&self) -> bool {
        0.0 >= self.boil_point
    }
}

impl Content for Liquid {
    fn content_type(&self) -> ContentType {
        ContentType::Liquid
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

impl MappableContent for Liquid {
    fn name(&self) -> &str {
        &self.name
    }
}

impl UnlockableContent for Liquid {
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

impl PartialEq for Liquid {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}
impl Eq for Liquid {}
impl PartialOrd for Liquid {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Liquid {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id().cmp(&other.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gas_init_mutates() {
        let mut l = Liquid::new("methane", Color::new(0.5, 0.5, 0.5, 1.0));
        l.gas = true;
        l.setup();
        assert_eq!(l.boil_point, -1.0);
        assert!((l.color.a - 0.6).abs() < 1e-6);
        assert_eq!(l.gas_color, l.color);
        assert_eq!(l.bar_color.unwrap().a, 1.0);
    }

    #[test]
    fn extinguish_check() {
        let mut l = Liquid::new("water", Color::BLUE);
        l.temperature = 0.4;
        assert!(l.can_extinguish());
        l.flammability = 0.5;
        assert!(!l.can_extinguish());
    }
}
