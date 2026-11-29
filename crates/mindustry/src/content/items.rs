//! Mirrors `mindustry.content.Items`.

use std::sync::Arc;

use arc::graphics::Color;

use crate::ctype::{Content, ContentLoader};
use crate::r#type::Item;

/// All base-game items. Fields mirror the Java static fields; load order
/// (and therefore item id) matches `Items.load()`.
pub struct Items {
    pub scrap: Arc<Item>,
    pub copper: Arc<Item>,
    pub lead: Arc<Item>,
    pub graphite: Arc<Item>,
    pub coal: Arc<Item>,
    pub titanium: Arc<Item>,
    pub thorium: Arc<Item>,
    pub silicon: Arc<Item>,
    pub plastanium: Arc<Item>,
    pub phase_fabric: Arc<Item>,
    pub surge_alloy: Arc<Item>,
    pub spore_pod: Arc<Item>,
    pub sand: Arc<Item>,
    pub blast_compound: Arc<Item>,
    pub pyratite: Arc<Item>,
    pub metaglass: Arc<Item>,
    pub beryllium: Arc<Item>,
    pub tungsten: Arc<Item>,
    pub oxide: Arc<Item>,
    pub carbide: Arc<Item>,
    pub fissile_matter: Arc<Item>,
    pub dormant_cyst: Arc<Item>,

    pub serpulo_items: Vec<Arc<Item>>,
    pub erekir_items: Vec<Arc<Item>>,
    pub erekir_only_items: Vec<Arc<Item>>,
}

impl Items {
    /// Creates all base items (mirrors `Items.load()`).
    pub fn load(loader: &mut ContentLoader) -> Self {
        let copper = make(loader, "copper", "d99d73", |i| {
            i.hardness = 1;
            i.cost = 0.5;
            i.always_unlocked = true;
        });
        let lead = make(loader, "lead", "8c7fa9", |i| {
            i.hardness = 1;
            i.cost = 0.7;
        });
        let metaglass = make(loader, "metaglass", "ebeef5", |i| {
            i.cost = 1.5;
        });
        let graphite = make(loader, "graphite", "b2c6d2", |i| {
            i.cost = 1.0;
        });
        let sand = make(loader, "sand", "f7cba4", |i| {
            i.low_priority = true;
            i.buildable = false;
            i.always_unlocked = true;
        });
        let coal = make(loader, "coal", "272727", |i| {
            i.explosiveness = 0.2;
            i.flammability = 1.0;
            i.hardness = 2;
            i.buildable = false;
        });
        let titanium = make(loader, "titanium", "8da1e3", |i| {
            i.hardness = 3;
            i.cost = 1.0;
        });
        let thorium = make(loader, "thorium", "f9a3c7", |i| {
            i.explosiveness = 0.2;
            i.hardness = 4;
            i.radioactivity = 1.0;
            i.cost = 1.1;
            i.health_scaling = 0.2;
        });
        let scrap = make(loader, "scrap", "777777", |i| {
            i.cost = 0.5;
        });
        let silicon = make(loader, "silicon", "53565c", |i| {
            i.cost = 0.8;
        });
        let plastanium = make(loader, "plastanium", "cbd97f", |i| {
            i.flammability = 0.1;
            i.explosiveness = 0.2;
            i.cost = 1.3;
            i.health_scaling = 0.1;
        });
        let phase_fabric = make(loader, "phase-fabric", "f4ba6e", |i| {
            i.cost = 1.3;
            i.radioactivity = 0.6;
            i.health_scaling = 0.25;
        });
        let surge_alloy = make(loader, "surge-alloy", "f3e979", |i| {
            i.cost = 1.2;
            i.charge = 0.75;
            i.health_scaling = 0.25;
        });
        let spore_pod = make(loader, "spore-pod", "7457ce", |i| {
            i.flammability = 1.15;
            i.buildable = false;
        });
        let blast_compound = make(loader, "blast-compound", "ff795e", |i| {
            i.flammability = 0.4;
            i.explosiveness = 1.2;
            i.buildable = false;
        });
        let pyratite = make(loader, "pyratite", "ffaa5f", |i| {
            i.flammability = 1.4;
            i.explosiveness = 0.4;
            i.buildable = false;
        });
        let beryllium = make(loader, "beryllium", "3a8f64", |i| {
            i.hardness = 3;
            i.cost = 1.2;
            i.health_scaling = 0.6;
        });
        let tungsten = make(loader, "tungsten", "768a9a", |i| {
            i.hardness = 5;
            i.cost = 1.5;
            i.health_scaling = 0.8;
        });
        let oxide = make(loader, "oxide", "e4ffd6", |i| {
            i.cost = 1.2;
            i.health_scaling = 0.5;
        });
        let carbide = make(loader, "carbide", "89769a", |i| {
            i.cost = 1.4;
            i.health_scaling = 1.1;
        });
        let fissile_matter = make(loader, "fissile-matter", "5e988d", |i| {
            i.radioactivity = 1.5;
            i.hidden = true;
        });
        let dormant_cyst = make(loader, "dormant-cyst", "df824d", |i| {
            i.flammability = 0.1;
            i.hidden = true;
        });

        let serpulo_items = vec![
            scrap.clone(),
            copper.clone(),
            lead.clone(),
            graphite.clone(),
            coal.clone(),
            titanium.clone(),
            thorium.clone(),
            silicon.clone(),
            plastanium.clone(),
            phase_fabric.clone(),
            surge_alloy.clone(),
            spore_pod.clone(),
            sand.clone(),
            blast_compound.clone(),
            pyratite.clone(),
            metaglass.clone(),
        ];

        let erekir_items = vec![
            graphite.clone(),
            thorium.clone(),
            silicon.clone(),
            phase_fabric.clone(),
            surge_alloy.clone(),
            sand.clone(),
            beryllium.clone(),
            tungsten.clone(),
            oxide.clone(),
            carbide.clone(),
            fissile_matter.clone(),
            dormant_cyst.clone(),
        ];

        // erekirItems minus serpuloItems (by id)
        let erekir_only_items = erekir_items
            .iter()
            .filter(|e| !serpulo_items.iter().any(|s| s.id() == e.id()))
            .cloned()
            .collect();

        Items {
            scrap,
            copper,
            lead,
            graphite,
            coal,
            titanium,
            thorium,
            silicon,
            plastanium,
            phase_fabric,
            surge_alloy,
            spore_pod,
            sand,
            blast_compound,
            pyratite,
            metaglass,
            beryllium,
            tungsten,
            oxide,
            carbide,
            fissile_matter,
            dormant_cyst,
            serpulo_items,
            erekir_items,
            erekir_only_items,
        }
    }
}

fn make(loader: &mut ContentLoader, name: &str, color: &str, config: impl FnOnce(&mut Item)) -> Arc<Item> {
    let mut item = Item::new(name, Color::value_of(color));
    config(&mut item);
    let item = Arc::new(item);
    loader.handle_content(item.clone());
    item
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::{Content, ContentType};

    #[test]
    fn items_load_with_stable_ids() {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        assert_eq!(items.copper.id(), 0);
        assert_eq!(items.lead.id(), 1);
        assert_eq!(items.metaglass.id(), 2);
        assert_eq!(items.dormant_cyst.id(), 21);
        assert_eq!(loader.get_by(ContentType::Item).len(), 22);
    }

    #[test]
    fn item_properties_are_applied() {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        assert_eq!(items.copper.color, Color::value_of("d99d73"));
        assert_eq!(items.copper.hardness, 1);
        assert!(items.copper.always_unlocked);
        assert!(!items.sand.buildable);
        assert!(items.sand.always_unlocked);
        assert!(items.coal.buildable == false);
        assert_eq!(items.thorium.radioactivity, 1.0);
        assert!(items.fissile_matter.hidden);
    }

    #[test]
    fn planet_item_lists() {
        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        assert_eq!(items.serpulo_items.len(), 16);
        assert_eq!(items.erekir_items.len(), 12);
        assert_eq!(items.erekir_only_items.len(), 6);
        assert!(items.erekir_only_items.iter().any(|i| i.name == "beryllium"));
        assert!(!items.erekir_only_items.iter().any(|i| i.name == "graphite"));
    }
}
