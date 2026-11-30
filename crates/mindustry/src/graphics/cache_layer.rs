//! Mirrors `mindustry.graphics.CacheLayer` (headless subset).
//!
//! Java keeps these as mutable statics assigned ids by [`CacheLayer::init`];
//! here they are an enum with the same order, so `id()` matches upstream.

/// Cache layers, in `CacheLayer.init()` order (the default `normal` layer is
/// index 7, `walls` 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CacheLayer {
    Water,
    Mud,
    Tar,
    Slag,
    Arkycite,
    Cryofluid,
    Space,
    Normal,
    Walls,
}

impl CacheLayer {
    /// Every layer, in id order.
    pub const ALL: [CacheLayer; 9] = [
        CacheLayer::Water,
        CacheLayer::Mud,
        CacheLayer::Tar,
        CacheLayer::Slag,
        CacheLayer::Arkycite,
        CacheLayer::Cryofluid,
        CacheLayer::Space,
        CacheLayer::Normal,
        CacheLayer::Walls,
    ];

    /// Mirrors the mutable `id` field.
    pub fn id(self) -> i32 {
        match self {
            CacheLayer::Water => 0,
            CacheLayer::Mud => 1,
            CacheLayer::Tar => 2,
            CacheLayer::Slag => 3,
            CacheLayer::Arkycite => 4,
            CacheLayer::Cryofluid => 5,
            CacheLayer::Space => 6,
            CacheLayer::Normal => 7,
            CacheLayer::Walls => 8,
        }
    }

    /// Whether this layer renders a liquid shader (`shader != null` in Java).
    pub fn is_liquid(self) -> bool {
        !matches!(self, CacheLayer::Space | CacheLayer::Normal | CacheLayer::Walls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_java_order() {
        for (i, layer) in CacheLayer::ALL.into_iter().enumerate() {
            assert_eq!(layer.id(), i as i32);
        }
        assert_eq!(CacheLayer::Normal.id(), 7);
        assert_eq!(CacheLayer::Walls.id(), 8);
        assert!(CacheLayer::Water.is_liquid());
        assert!(!CacheLayer::Space.is_liquid());
        assert!(!CacheLayer::Walls.is_liquid());
    }
}