//! Mirrors `mindustry.core.ContentLoader`.
//!
//! The Java loader relies on a global `Vars.content` and on content
//! constructors registering themselves. Here the loader is a plain value that
//! is passed around explicitly; content is registered via [`ContentLoader::handle_content`].

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::content::Content;
use super::content_type::ContentType;

/// Loads all game content.
pub struct ContentLoader {
    content_map: Vec<Vec<Arc<dyn Content>>>,
    content_name_map: Vec<HashMap<String, Arc<dyn Content>>>,
    name_map: HashMap<String, Arc<dyn Content>>,
    last_added: Option<Arc<dyn Content>>,
    initialized: AtomicBool,
    loaded: AtomicBool,
}

impl Default for ContentLoader {
    fn default() -> Self {
        ContentLoader::new()
    }
}

impl ContentLoader {
    pub fn new() -> Self {
        let n = ContentType::ALL.len();
        ContentLoader {
            content_map: (0..n).map(|_| Vec::new()).collect(),
            content_name_map: (0..n).map(|_| HashMap::new()).collect(),
            name_map: HashMap::new(),
            last_added: None,
            initialized: AtomicBool::new(false),
            loaded: AtomicBool::new(false),
        }
    }

    /// Returns the name used for this content; with no mods loaded this is identity.
    pub fn transform_name(&self, name: &str) -> String {
        name.to_string()
    }

    /// Registers a piece of content, assigning it the next id for its type.
    ///
    /// Mirrors `handleContent` + `handleMappableContent`: the content is pushed
    /// first, then its name is registered; a duplicate name pops the content
    /// and panics, exactly like the original throws `IllegalArgumentException`.
    pub fn handle_content(&mut self, content: Arc<dyn Content>) {
        let ord = content.content_type().ordinal() as usize;
        content.set_id(self.content_map[ord].len() as i16);
        self.last_added = Some(content.clone());
        self.content_map[ord].push(content.clone());

        if let Some(mappable) = content.as_mappable() {
            let name = mappable.name().to_string();
            if self.content_name_map[ord].contains_key(&name) {
                self.content_map[ord].pop();
                panic!("Two content objects defined with the same name: '{name}'");
            }
            self.content_name_map[ord].insert(name.clone(), content.clone());
            self.name_map.insert(name, content);
        }
    }

    /// Returns the last piece of content created (for error-handling purposes).
    pub fn last_added(&self) -> Option<&Arc<dyn Content>> {
        self.last_added.as_ref()
    }

    /// Removes the last content added, in case of an exception.
    pub fn remove_last(&mut self) {
        if let Some(last) = &self.last_added {
            let ord = last.content_type().ordinal() as usize;
            if self.content_map[ord].last().map(|c| Arc::ptr_eq(c, last)).unwrap_or(false) {
                self.content_map[ord].pop();
                if let Some(m) = last.as_mappable() {
                    let name = m.name().to_string();
                    self.content_name_map[ord].remove(&name);
                }
            }
        }
    }

    /// The last registered content with the specified name.
    pub fn by_name(&self, name: &str) -> Option<Arc<dyn Content>> {
        self.name_map.get(name).cloned()
    }

    pub fn get_by_name(&self, type_: ContentType, name: &str) -> Option<Arc<dyn Content>> {
        self.content_name_map[type_.ordinal() as usize].get(name).cloned()
    }

    pub fn get_by_id(&self, type_: ContentType, id: i16) -> Option<Arc<dyn Content>> {
        if id < 0 {
            return None;
        }
        self.content_map[type_.ordinal() as usize].get(id as usize).cloned()
    }

    pub fn get_by(&self, type_: ContentType) -> &[Arc<dyn Content>] {
        &self.content_map[type_.ordinal() as usize]
    }

    /// Downcast helper: `get_by_id_as::<Item>(ContentType::Item, 0)`.
    pub fn get_by_id_as<'a, T: Content>(&'a self, type_: ContentType, id: i16) -> Option<&'a T> {
        self.content_map[type_.ordinal() as usize].get(id as usize).and_then(|c| c.downcast_ref::<T>())
    }

    pub fn get_by_name_as<'a, T: Content>(&'a self, type_: ContentType, name: &str) -> Option<&'a T> {
        self.content_name_map[type_.ordinal() as usize]
            .get(name)
            .and_then(|c| c.downcast_ref::<T>())
    }

    pub fn get_names_by(&self, type_: ContentType) -> &HashMap<String, Arc<dyn Content>> {
        &self.content_name_map[type_.ordinal() as usize]
    }

    /// Iterates over every piece of content.
    pub fn each(&self, mut cons: impl FnMut(&Arc<dyn Content>)) {
        for seq in &self.content_map {
            for c in seq {
                cons(c);
            }
        }
    }

    /// Calls `Content::init()` then `Content::post_init()` on everything.
    pub fn init(&self) {
        if self.initialized.swap(true, Ordering::SeqCst) {
            return;
        }
        self.initialize(|c| c.init());
        self.initialize(|c| c.post_init());
    }

    /// Calls `Content::load_icon()` then `Content::load()` on everything.
    pub fn load(&self) {
        if self.loaded.swap(true, Ordering::SeqCst) {
            return;
        }
        self.initialize(|c| c.load_icon());
        self.initialize(|c| c.load());
    }

    fn initialize(&self, callable: impl Fn(&Arc<dyn Content>)) {
        for type_ in ContentType::ALL {
            for content in self.get_by(type_) {
                callable(content);
            }
        }
    }

    /// Removes a piece of content by identity.
    pub fn remove(&mut self, content: &Arc<dyn Content>) {
        let type_ = content.content_type();
        let ord = type_.ordinal() as usize;
        if let Some(pos) = self.content_map[ord].iter().position(|c| Arc::ptr_eq(c, content)) {
            self.content_map[ord].remove(pos);
        }
        if let Some(m) = content.as_mappable() {
            let name = m.name().to_string();
            self.content_name_map[ord].remove(&name);
            if self.name_map.get(&name).map(|c| Arc::ptr_eq(c, content)).unwrap_or(false) {
                self.name_map.remove(&name);
            }
        }
        content.remove_content();
    }

    /// Convenience: the name of every `MappableContent` (used by tests/tools).
    pub fn name_of(&self, content: &Arc<dyn Content>) -> Option<String> {
        content.as_mappable().map(|m| m.name().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::MappableContent;
    use crate::r#type::{Item, Liquid};
    use arc::graphics::Color;

    fn make_item(name: &str) -> Arc<Item> {
        Arc::new(Item::new(name, Color::GRAY))
    }

    #[test]
    fn ids_are_sequential_per_type() {
        let mut loader = ContentLoader::new();
        let a = make_item("a");
        let b = make_item("b");
        let liquid = Arc::new(Liquid::new("w", Color::BLUE));
        loader.handle_content(a.clone());
        loader.handle_content(liquid);
        loader.handle_content(b.clone());

        assert_eq!(a.id(), 0);
        assert_eq!(b.id(), 1);
        assert_eq!(loader.get_by(ContentType::Liquid)[0].id(), 0);
    }

    #[test]
    fn name_lookup() {
        let mut loader = ContentLoader::new();
        let a = make_item("copper");
        loader.handle_content(a.clone());
        assert_eq!(loader.by_name("copper").unwrap().id(), 0);
        assert_eq!(loader.get_by_name_as::<Item>(ContentType::Item, "copper").unwrap().name(), "copper");
        assert!(loader.get_by_name(ContentType::Liquid, "copper").is_none());
    }

    #[test]
    #[should_panic(expected = "same name")]
    fn duplicate_name_panics() {
        let mut loader = ContentLoader::new();
        loader.handle_content(make_item("dup"));
        loader.handle_content(make_item("dup"));
    }
}
