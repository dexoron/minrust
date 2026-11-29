//! Mirrors `mindustry.type.Category`.

/// Content category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Category {
    /// Offensive turrets.
    Turret,
    /// Blocks that produce raw resources, such as drills.
    Production,
    /// Blocks that move items around.
    Distribution,
    /// Blocks that move liquids around.
    Liquid,
    /// Blocks that generate or transport power.
    Power,
    /// Walls and other defensive structures.
    Defense,
    /// Blocks that craft things.
    Crafting,
    /// Blocks that create units.
    Units,
    /// Things for storage or passive effects.
    Effect,
    /// Blocks related to logic.
    Logic,
}

impl Category {
    pub const ALL: [Category; 10] = [
        Category::Turret,
        Category::Production,
        Category::Distribution,
        Category::Liquid,
        Category::Power,
        Category::Defense,
        Category::Crafting,
        Category::Units,
        Category::Effect,
        Category::Logic,
    ];

    pub fn all() -> &'static [Category] {
        &Self::ALL
    }

    pub fn ordinal(self) -> u8 {
        self as u8
    }

    pub fn prev(self) -> Category {
        let all = Self::ALL;
        all[(self.ordinal() as usize + all.len() - 1) % all.len()]
    }

    pub fn next(self) -> Category {
        let all = Self::ALL;
        all[(self.ordinal() as usize + 1) % all.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_around() {
        assert_eq!(Category::Turret.prev(), Category::Logic);
        assert_eq!(Category::Logic.next(), Category::Turret);
    }
}
