//! Mirrors `mindustry.content.Liquids`.

use std::sync::Arc;

use arc::graphics::Color;

use crate::content::status_effects::StatusEffects;
use crate::ctype::ContentLoader;
use crate::r#type::Liquid;

/// All base-game liquids. Load order (and therefore liquid id) matches
/// `Liquids.load()`.
///
/// TODO: `effect` (StatusEffect) and the `CellLiquid` behaviour of `neoplasm`
/// (`update`, `spreadTarget`, `canStayOn`) are not wired up yet; they depend on
/// the not-yet-ported StatusEffect/Effect/Puddle types. The liquid properties
/// below are complete.
pub struct Liquids {
    pub water: Arc<Liquid>,
    pub slag: Arc<Liquid>,
    pub oil: Arc<Liquid>,
    pub cryofluid: Arc<Liquid>,
    pub arkycite: Arc<Liquid>,
    pub gallium: Arc<Liquid>,
    pub neoplasm: Arc<Liquid>,
    pub ozone: Arc<Liquid>,
    pub hydrogen: Arc<Liquid>,
    pub nitrogen: Arc<Liquid>,
    pub cyanogen: Arc<Liquid>,
}

impl Liquids {
    pub fn load(loader: &mut ContentLoader, status: &StatusEffects) -> Self {
        let water = make(loader, "water", "596ab8", false, |l| {
            l.heat_capacity = 0.4;
            l.boil_point = 0.5;
            l.gas_color = Color::grays(0.9);
            l.always_unlocked = true;
            l.effect = Some(status.wet.clone());
        });
        let slag = make(loader, "slag", "ffa166", false, |l| {
            l.temperature = 1.0;
            l.viscosity = 0.7;
            l.light_color = with_alpha("f0511d", 0.4);
            l.effect = Some(status.melting.clone());
        });
        let oil = make(loader, "oil", "313131", false, |l| {
            l.viscosity = 0.75;
            l.flammability = 1.2;
            l.explosiveness = 1.2;
            l.heat_capacity = 0.7;
            l.bar_color = Some(Color::value_of("6b675f"));
            l.boil_point = 0.65;
            l.gas_color = Color::grays(0.4);
            l.effect = Some(status.tarred.clone());
        });
        let cryofluid = make(loader, "cryofluid", "6ecdec", false, |l| {
            l.heat_capacity = 0.9;
            l.temperature = 0.25;
            l.light_color = with_alpha("0097f5", 0.2);
            l.boil_point = 0.55;
            l.gas_color = Color::value_of("c1e8f5");
            l.effect = Some(status.freezing.clone());
        });
        let neoplasm = make(loader, "neoplasm", "c33e2b", false, |l| {
            l.heat_capacity = 0.4;
            l.temperature = 0.54;
            l.viscosity = 0.85;
            l.flammability = 0.0;
            l.cap_puddles = false;
            l.move_through_blocks = true;
            l.incinerable = false;
            l.block_reactive = false;
        });
        let arkycite = make(loader, "arkycite", "84a94b", false, |l| {
            l.flammability = 0.4;
            l.viscosity = 0.7;
        });
        let gallium = make(loader, "gallium", "9a9dbf", false, |l| {
            l.coolant = false;
            l.hidden = true;
        });
        let ozone = make(loader, "ozone", "fc81dd", true, |l| {
            l.bar_color = Some(Color::value_of("d699f0"));
            l.explosiveness = 1.0;
            l.flammability = 1.0;
        });
        let hydrogen = make(loader, "hydrogen", "9eabf7", true, |l| {
            l.flammability = 1.0;
        });
        let nitrogen = make(loader, "nitrogen", "efe3ff", true, |_| {});
        let cyanogen = make(loader, "cyanogen", "89e8b6", true, |l| {
            l.flammability = 2.0;
        });

        Liquids {
            water,
            slag,
            oil,
            cryofluid,
            arkycite,
            gallium,
            neoplasm,
            ozone,
            hydrogen,
            nitrogen,
            cyanogen,
        }
    }
}

fn with_alpha(hex: &str, a: f32) -> Color {
    let mut c = Color::value_of(hex);
    c.a = a;
    c
}

fn make(
    loader: &mut ContentLoader,
    name: &str,
    color: &str,
    gas: bool,
    config: impl FnOnce(&mut Liquid),
) -> Arc<Liquid> {
    let mut liquid = Liquid::new(name, Color::value_of(color));
    liquid.gas = gas;
    config(&mut liquid);
    liquid.setup();
    let liquid = Arc::new(liquid);
    loader.handle_content(liquid.clone());
    liquid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::status_effects::StatusEffects;
    use crate::ctype::{Content, ContentType};

    fn load_all(loader: &mut ContentLoader) -> Liquids {
        let status = StatusEffects::load(loader);
        Liquids::load(loader, &status)
    }

    #[test]
    fn liquids_load_in_order() {
        let mut loader = ContentLoader::new();
        let liquids = load_all(&mut loader);
        assert_eq!(liquids.water.id(), 0);
        assert_eq!(liquids.slag.id(), 1);
        assert_eq!(liquids.oil.id(), 2);
        assert_eq!(liquids.cyanogen.id(), 10);
        // 23 status effects + 11 liquids
        assert_eq!(loader.get_by(ContentType::Liquid).len(), 11);
    }

    #[test]
    fn gas_liquids_are_configured() {
        let mut loader = ContentLoader::new();
        let liquids = load_all(&mut loader);
        assert!(liquids.ozone.gas);
        assert_eq!(liquids.ozone.boil_point, -1.0);
        assert!((liquids.ozone.color.a - 0.6).abs() < 1e-6);
        assert_eq!(liquids.ozone.bar_color.unwrap(), Color::value_of("d699f0"));
        assert!(!liquids.water.gas);
        assert_eq!(liquids.water.boil_point, 0.5);
    }

    #[test]
    fn liquids_reference_status_effects() {
        let mut loader = ContentLoader::new();
        let liquids = load_all(&mut loader);
        assert_eq!(liquids.water.effect.as_ref().unwrap().name, "wet");
        assert_eq!(liquids.slag.effect.as_ref().unwrap().name, "melting");
        assert_eq!(liquids.oil.effect.as_ref().unwrap().name, "tarred");
        assert_eq!(liquids.cryofluid.effect.as_ref().unwrap().name, "freezing");
        assert!(liquids.ozone.effect.is_none());
    }
}
