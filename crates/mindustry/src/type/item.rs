//! Mirrors `mindustry.type.Item`.

use std::any::Any;
use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use arc::graphics::Color;

use crate::ctype::{Content, ContentBase, ContentType, MappableContent, UnlockableContent};

/// An item type.
#[derive(Debug)]
pub struct Item {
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

    /// Item color.
    pub color: Color,
    /// How explosive this item is.
    pub explosiveness: f32,
    /// Flammability above 0.3 makes this eligible for item burners.
    pub flammability: f32,
    /// How radioactive this item is.
    pub radioactivity: f32,
    /// How electrically potent this item is.
    pub charge: f32,
    /// Drill hardness of the item.
    pub hardness: i32,
    /// Base material cost of this item, used for calculating place times.
    pub cost: f32,
    /// Health multiplier used when this item is part of a build cost.
    pub health_scaling: f32,
    /// If true, this item has the lowest priority to drills.
    pub low_priority: bool,
    /// If > 0, this item is animated.
    pub frames: i32,
    /// Number of generated transition frames between each frame.
    pub transition_frames: i32,
    /// Ticks in-between animation frames.
    pub frame_time: f32,
    /// If true, this material is used by buildings.
    pub buildable: bool,
    pub hidden: bool,
}

impl Item {
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        let name = name.into();
        Item {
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
            color,
            explosiveness: 0.0,
            flammability: 0.0,
            radioactivity: 0.0,
            charge: 0.0,
            hardness: 0,
            cost: 1.0,
            health_scaling: 0.0,
            low_priority: false,
            frames: 0,
            transition_frames: 0,
            frame_time: 5.0,
            buildable: true,
            hidden: false,
        }
    }
}

impl Content for Item {
    fn content_type(&self) -> ContentType {
        ContentType::Item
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

impl MappableContent for Item {
    fn name(&self) -> &str {
        &self.name
    }
}

impl UnlockableContent for Item {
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

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id().cmp(&other.id())
    }
}
