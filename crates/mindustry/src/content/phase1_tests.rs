//! End-to-end content registration test for Phase 1.
//!
//! Loads every ported content type through one [`ContentLoader`] the way
//! `Vars.content` would, and checks that ids stay per-type and stable.

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arc::graphics::Color;

    use crate::content::fx::Fx;
    use crate::content::items::Items;
    use crate::content::liquids::Liquids;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{Content, ContentLoader, ContentType, UnlockableContent};
    use crate::entities::BulletType;
    use crate::r#type::{CellLiquid, UnitType};
    use crate::world::{Block, Floor};

    #[test]
    fn all_content_types_register_with_stable_ids() {
        let mut loader = ContentLoader::new();

        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);

        let block = Arc::new(Block::new("test-block"));
        let floor = Arc::new(Floor::new("test-floor"));
        let unit = Arc::new(UnitType::new("test-unit"));
        let bullet = Arc::new(BulletType::new("test-bullet"));
        loader.handle_content(block.clone());
        loader.handle_content(floor.clone());
        loader.handle_content(unit.clone());
        loader.handle_content(bullet.clone());

        loader.init();

        // Per-type ids are independent and sequential.
        assert_eq!(items.copper.id(), 0);
        assert_eq!(items.dormant_cyst.id(), 21);
        assert_eq!(status.none.id(), 0);
        assert_eq!(status.dynamic.id(), 22);
        assert_eq!(liquids.water.id(), 0);
        assert_eq!(liquids.cyanogen.id(), 10);
        assert_eq!(block.id(), 0);
        assert_eq!(floor.id(), 1);
        assert_eq!(unit.id(), 0);
        assert_eq!(bullet.id(), 0);

        assert_eq!(loader.get_by(ContentType::Item).len(), 22);
        assert_eq!(loader.get_by(ContentType::Status).len(), 23);
        assert_eq!(loader.get_by(ContentType::Liquid).len(), 11);
        assert_eq!(loader.get_by(ContentType::Block).len(), 2);
        assert_eq!(loader.get_by(ContentType::Unit).len(), 1);
        assert_eq!(loader.get_by(ContentType::Bullet).len(), 1);

        // Name lookup works across types.
        assert_eq!(loader.by_name("copper").unwrap().id(), 0);
        assert_eq!(loader.get_by_name(ContentType::Block, "test-floor").unwrap().id(), 1);
        assert_eq!(loader.get_by_name(ContentType::Liquid, "water").unwrap().id(), 0);
        assert_eq!(loader.get_by_name(ContentType::Unit, "test-unit").unwrap().id(), 0);
    }

    #[test]
    fn content_overrides_and_hooks() {
        let mut loader = ContentLoader::new();
        let mut block = Block::new("wall");
        block.health = 1000;
        let block = Arc::new(block);
        loader.handle_content(block.clone());

        // `Content`/`MappableContent`/`UnlockableContent` are all usable on `dyn`.
        let any: &dyn Content = block.as_ref();
        assert_eq!(any.content_type(), ContentType::Block);
        assert!(any.is_removed() == false);
        assert_eq!(any.as_mappable().unwrap().name(), "wall");
        assert_eq!(any.content_string(), "block#0");

        // The loader calls `Content::init`/`load` without panicking.
        loader.init();
        loader.load();
        assert!(block.unlocked());
        assert!(!block.always_unlocked());

        // Effects are addressable by id and headless-safe.
        let none = Fx::none();
        assert!(none.at(0.0, 0.0) == ());
        assert!(!none.should_create());
    }

    #[test]
    fn neoplasm_is_a_cell_liquid_spreading_into_water() {
        let mut loader = ContentLoader::new();
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);

        let cell = liquids.neoplasm.cell.as_ref().expect("neoplasm is a CellLiquid");
        assert_eq!(cell.spread_target, Some(liquids.water.id()));
        assert_eq!(cell.color_from, Color::value_of("e8803f"));
        assert_eq!(cell.color_to, Color::value_of("8c1225"));

        assert_eq!(liquids.neoplasm.react(liquids.water.id(), 5.0), 5.0);
        assert_eq!(liquids.neoplasm.react(liquids.oil.id(), 5.0), 0.0);
        assert_eq!(liquids.water.react(liquids.neoplasm.id(), 5.0), 0.0);

        // `canStayOn`: water, oil, cryofluid and arkycite.
        assert!(liquids.neoplasm.can_stay_on(liquids.water.id()));
        assert!(liquids.neoplasm.can_stay_on(liquids.oil.id()));
        assert!(liquids.neoplasm.can_stay_on(liquids.cryofluid.id()));
        assert!(liquids.neoplasm.can_stay_on(liquids.arkycite.id()));
        assert!(!liquids.neoplasm.can_stay_on(liquids.slag.id()));

        let _ = CellLiquid::new(); // type is reachable from the public API
    }
}
