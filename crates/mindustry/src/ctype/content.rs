//! Mirrors `mindustry.ctype.Content` / `MappableContent` / `UnlockableContent`.
//!
//! In Java these are classes with fields and constructor side effects that
//! register the object in the global `Vars.content` loader. In Rust the
//! registration is explicit (see [`ContentLoader`](super::ContentLoader)), and
//! the classes become traits. The mutable state that Java keeps in fields
//! (`id`, `removed`, `unlocked`) lives here behind atomics so content can be
//! shared as `Arc<dyn Content>` and still be `Send + Sync`.

use std::any::Any;
use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering as AtomicOrdering};

use super::content_type::ContentType;

/// Shared mutable state stored by every content object (mirrors the fields on
/// the Java `Content` class).
#[derive(Debug)]
pub struct ContentBase {
    id: AtomicI32,
    removed: AtomicBool,
}

impl ContentBase {
    pub const fn new() -> Self {
        ContentBase { id: AtomicI32::new(0), removed: AtomicBool::new(false) }
    }

    pub fn id(&self) -> i16 {
        self.id.load(AtomicOrdering::Relaxed) as i16
    }

    pub fn set_id(&self, id: i16) {
        self.id.store(id as i32, AtomicOrdering::Relaxed);
    }

    pub fn removed(&self) -> bool {
        self.removed.load(AtomicOrdering::Relaxed)
    }

    pub fn set_removed(&self, removed: bool) {
        self.removed.store(removed, AtomicOrdering::Relaxed);
    }
}

impl Default for ContentBase {
    fn default() -> Self {
        ContentBase::new()
    }
}

/// Mirrors `mindustry.ctype.Content`.
pub trait Content: Any + Send + Sync {
    /// Returns the type name of this piece of content.
    fn content_type(&self) -> ContentType;

    /// This content's id (assigned on registration).
    fn id(&self) -> i16;

    /// Assigns this content's id. Called by the loader only.
    fn set_id(&self, id: i16);

    /// Upcast for downcasting.
    fn as_any(&self) -> &dyn Any;

    /// Returns `Some(self)` if this content is also [`MappableContent`].
    fn as_mappable(&self) -> Option<&dyn MappableContent> {
        None
    }

    /// Called when this content is removed in a data patch.
    fn remove_content(&self) {}

    /// Called after all content and modules are created.
    fn init(&self) {}

    /// Called after `init()`.
    fn post_init(&self) {}

    /// Called after being patched.
    fn after_patch(&self) {}

    /// Called after all content is created (non-headless only).
    fn load(&self) {}

    /// Called right before `load()`.
    fn load_icon(&self) {}

    /// Whether this content is invalid (removed by a data patch).
    fn is_removed(&self) -> bool {
        false
    }

    fn compare_to(&self, other: &dyn Content) -> Ordering {
        self.id().cmp(&other.id())
    }

    /// Mirrors `Content.toString()`.
    fn content_string(&self) -> String {
        format!("{}#{}", self.content_type().java_name(), self.id())
    }
}

impl dyn Content {
    /// Downcast a content reference to a concrete type.
    pub fn downcast_ref<T: Content>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }
}

/// Mirrors `mindustry.ctype.MappableContent`.
pub trait MappableContent: Content {
    fn name(&self) -> &str;
}

/// Mirrors `mindustry.ctype.UnlockableContent`.
pub trait UnlockableContent: MappableContent {
    /// Localized, formal name. Never null.
    fn localized_name(&self) -> &str;
    /// Localized description. May be absent.
    fn description(&self) -> Option<&str>;
    /// Whether this content is always unlocked in the tech tree.
    fn always_unlocked(&self) -> bool;
    /// Whether this content is unlocked for the local player.
    fn unlocked(&self) -> bool;
    /// Makes this piece of content unlocked.
    fn unlock(&self);
    /// Locks this content again.
    fn lock(&self);
    fn is_hidden(&self) -> bool {
        false
    }
    /// Whether to show a notification toast when this is unlocked.
    fn show_unlock(&self) -> bool {
        true
    }
}
