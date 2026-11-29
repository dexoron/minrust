//! Mirrors `mindustry.ctype.ContentType`.
//!
//! The Java enum's ordinal is part of the save/network format, so the variant
//! order here must never be rearranged.

/// Do not rearrange, ever!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ContentType {
    Item,
    Block,
    MechUnused,
    Bullet,
    Liquid,
    Status,
    Unit,
    Weather,
    EffectUnused,
    Sector,
    LoadoutUnused,
    TypeidUnused,
    Error,
    Planet,
    AmmoUnused,
    Team,
    UnitCommand,
    UnitStance,
}

impl ContentType {
    /// All variants in ordinal order (mirrors `ContentType.all`).
    pub const ALL: [ContentType; 18] = [
        ContentType::Item,
        ContentType::Block,
        ContentType::MechUnused,
        ContentType::Bullet,
        ContentType::Liquid,
        ContentType::Status,
        ContentType::Unit,
        ContentType::Weather,
        ContentType::EffectUnused,
        ContentType::Sector,
        ContentType::LoadoutUnused,
        ContentType::TypeidUnused,
        ContentType::Error,
        ContentType::Planet,
        ContentType::AmmoUnused,
        ContentType::Team,
        ContentType::UnitCommand,
        ContentType::UnitStance,
    ];

    pub fn all() -> &'static [ContentType] {
        &Self::ALL
    }

    /// The ordinal (matches the Java enum ordinal).
    pub fn ordinal(self) -> u8 {
        self as u8
    }

    /// The Java enum name (used for localized names / `toString`).
    pub fn java_name(self) -> &'static str {
        match self {
            ContentType::Item => "item",
            ContentType::Block => "block",
            ContentType::MechUnused => "mech_UNUSED",
            ContentType::Bullet => "bullet",
            ContentType::Liquid => "liquid",
            ContentType::Status => "status",
            ContentType::Unit => "unit",
            ContentType::Weather => "weather",
            ContentType::EffectUnused => "effect_UNUSED",
            ContentType::Sector => "sector",
            ContentType::LoadoutUnused => "loadout_UNUSED",
            ContentType::TypeidUnused => "typeid_UNUSED",
            ContentType::Error => "error",
            ContentType::Planet => "planet",
            ContentType::AmmoUnused => "ammo_UNUSED",
            ContentType::Team => "team",
            ContentType::UnitCommand => "unitCommand",
            ContentType::UnitStance => "unitStance",
        }
    }

    /// The folder name used for this content type, or `"unused"`.
    pub fn folder_name(self) -> &'static str {
        match self {
            ContentType::Item => "items",
            ContentType::Block => "blocks",
            ContentType::Bullet => "bullets",
            ContentType::Liquid => "liquids",
            ContentType::Status => "statuses",
            ContentType::Unit => "units",
            ContentType::Weather => "weather",
            ContentType::Sector => "sectors",
            ContentType::Planet => "planets",
            ContentType::Team => "teams",
            ContentType::UnitCommand => "unitCommands",
            ContentType::UnitStance => "unitStances",
            _ => "unused",
        }
    }

    /// Whether this content type is a placeholder that is never actually used.
    pub fn is_unused(self) -> bool {
        matches!(
            self,
            ContentType::MechUnused
                | ContentType::EffectUnused
                | ContentType::LoadoutUnused
                | ContentType::TypeidUnused
                | ContentType::AmmoUnused
        ) || self == ContentType::Error
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinals_are_stable() {
        assert_eq!(ContentType::Item.ordinal(), 0);
        assert_eq!(ContentType::Block.ordinal(), 1);
        assert_eq!(ContentType::UnitStance.ordinal(), 17);
    }

    #[test]
    fn all_matches_ordinals() {
        for (i, ct) in ContentType::all().iter().enumerate() {
            assert_eq!(ct.ordinal() as usize, i);
        }
    }

    #[test]
    fn folder_names() {
        assert_eq!(ContentType::Item.folder_name(), "items");
        assert_eq!(ContentType::Unit.folder_name(), "units");
        assert_eq!(ContentType::MechUnused.folder_name(), "unused");
    }
}
