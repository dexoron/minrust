//! Mirrors `mindustry.world.Tile`.
//!
//! Java's `Tile` methods reach into the global `Vars.world` (multiblock
//! placement, neighbors, buildings, events, renderer). This port has no
//! globals, so:
//!
//! * [`Tile`] holds the tile state and the methods that only need that state;
//! * methods that touch neighboring tiles or buildings (placement, multiblock
//!   proxies, proximity, link enumeration) live on
//!   [`World`](crate::world::World);
//! * rendering/event hooks (`recache`, `Events.fire`) are headless no-ops.
//!
//! `Tile.build` stores a [`BuildId`](super::BuildId) into the world's building
//! arena (Java stores a live `Building` reference). Methods that need to
//! resolve it (`team`, `isCenter`, `centerX/Y`, `solid`'s `checkSolid` branch)
//! live on [`World`](crate::world::World) because they need the arena.

use std::sync::Arc;

use arc::math::geom::{Rect, Vec2};

use crate::ctype::{Content, MappableContent};
use crate::game::Team;
use crate::VARS_TILESIZE;

use super::{Block, Floor};

/// A tile in the world grid.
#[derive(Debug)]
pub struct Tile {
    /// Extra block data; only saved when `Block.save_data` (`Tile.data`).
    pub data: i8,
    /// Extra floor data (`Tile.floorData`).
    pub floor_data: i8,
    /// Extra overlay data (`Tile.overlayData`).
    pub overlay_data: i8,
    /// Extra block data, like `data` but 4 bytes wide (`Tile.extraData`).
    pub extra_data: i32,

    /// Tile entity id (`Tile.build`); resolved through
    /// [`World::building`](super::World::building).
    pub build: Option<super::BuildId>,

    pub x: i16,
    pub y: i16,

    block: Arc<Block>,
    floor: Arc<Floor>,
    overlay: Arc<Floor>,

    /// Whether this tile is currently being changed (`Tile.changing`).
    pub changing: bool,
}

impl Tile {
    /// Creates an air tile (`new Tile(x, y)`), sharing `air` for all slots.
    pub fn new(x: i32, y: i32, air: &Arc<Floor>) -> Self {
        Tile {
            data: 0,
            floor_data: 0,
            overlay_data: 0,
            extra_data: 0,
            build: None,
            x: x as i16,
            y: y as i16,
            block: air.block.clone(),
            floor: air.clone(),
            overlay: air.clone(),
            changing: false,
        }
    }

    /// `new Tile(x, y, floor, overlay, wall)`; the wall is the given block.
    pub fn with_block(
        x: i32,
        y: i32,
        floor: Arc<Floor>,
        overlay: Arc<Floor>,
        block: Arc<Block>,
    ) -> Self {
        Tile {
            data: 0,
            floor_data: 0,
            overlay_data: 0,
            extra_data: 0,
            build: None,
            x: x as i16,
            y: y as i16,
            block,
            floor,
            overlay,
            changing: false,
        }
    }

    /// Returns this tile's position as a packed point (`Tile.pos()`).
    pub fn pos(&self) -> i32 {
        arc::math::geom::Point2::pack(self.x as i32, self.y as i32)
    }

    /// `Tile.array()`: `x + y * width` for width*height arrays.
    pub fn array(&self, width: i32) -> i32 {
        self.x as i32 + self.y as i32 * width
    }

    /// `Tile.relativeTo(Tile)`.
    pub fn relative_to_tile(&self, tile: &Tile) -> i8 {
        self.relative_to(tile.x as i32, tile.y as i32)
    }

    /// `Tile.relativeTo(int, int)`: relative rotation, `-1` when not adjacent.
    pub fn relative_to(&self, cx: i32, cy: i32) -> i8 {
        Tile::relative_to_xy(self.x as i32, self.y as i32, cx, cy)
    }

    /// Static `Tile.relativeTo(int, int, int, int)`.
    pub fn relative_to_xy(x: i32, y: i32, cx: i32, cy: i32) -> i8 {
        if x == cx && y == cy - 1 {
            1
        } else if x == cx && y == cy + 1 {
            3
        } else if x == cx - 1 && y == cy {
            0
        } else if x == cx + 1 && y == cy {
            2
        } else {
            -1
        }
    }

    /// Static `Tile.relativeTo(float, float, float, float)`.
    pub fn relative_to_f32(x: f32, y: f32, cx: f32, cy: f32) -> i32 {
        if (x - cx).abs() > (y - cy).abs() {
            if x <= cx - 1.0 {
                return 0;
            }
            if x >= cx + 1.0 {
                return 2;
            }
        } else {
            if y <= cy - 1.0 {
                return 1;
            }
            if y >= cy + 1.0 {
                return 3;
            }
        }
        -1
    }

    /// `Tile.absoluteRelativeTo(int, int)`; needs `block.size`.
    pub fn absolute_relative_to(&self, cx: i32, cy: i32) -> i8 {
        let x = self.x as f32;
        let y = self.y as f32;
        let cx = cx as f32;
        let cy = cy as f32;

        if self.block.size % 2 == 1 {
            if (x - cx).abs() > (y - cy).abs() {
                if x <= cx - 1.0 {
                    return 0;
                }
                if x >= cx + 1.0 {
                    return 2;
                }
            } else {
                if y <= cy - 1.0 {
                    return 1;
                }
                if y >= cy + 1.0 {
                    return 3;
                }
            }
        } else {
            if (x - cx + 0.5).abs() > (y - cy + 0.5).abs() {
                if x + 0.5 <= cx - 1.0 {
                    return 0;
                }
                if x + 0.5 >= cx + 1.0 {
                    return 2;
                }
            } else {
                if y + 0.5 <= cy - 1.0 {
                    return 1;
                }
                if y + 0.5 >= cy + 1.0 {
                    return 3;
                }
            }
        }
        -1
    }

    /// `Tile.getFlammability()`.
    ///
    /// The building branch (`build.items`/`build.liquids`) needs the building
    /// arena; for now only the floor part is implemented.
    pub fn get_flammability(&self) -> f32 {
        if self.block.is_air() {
            self.floor
                .liquid_drop
                .as_ref()
                .map(|l| l.flammability)
                .unwrap_or(0.0)
        } else if self.build.is_some() {
            // TODO(building): item/liquid flammability sums.
            0.0
        } else {
            0.0
        }
    }

    /// `Tile.worldx()`.
    pub fn worldx(&self) -> f32 {
        self.x as f32 * VARS_TILESIZE
    }

    /// `Tile.worldy()`.
    pub fn worldy(&self) -> f32 {
        self.y as f32 * VARS_TILESIZE
    }

    /// `Tile.drawx()` (misleading for non-center tiles, as upstream notes).
    pub fn drawx(&self) -> f32 {
        self.block.offset + self.worldx()
    }

    /// `Tile.drawy()`.
    pub fn drawy(&self) -> f32 {
        self.block.offset + self.worldy()
    }

    /// `Tile.isDarkened()`.
    pub fn is_darkened(&self) -> bool {
        self.block.is_darkened()
    }

    pub fn floor(&self) -> &Arc<Floor> {
        &self.floor
    }

    pub fn block(&self) -> &Arc<Block> {
        &self.block
    }

    pub fn overlay(&self) -> &Arc<Floor> {
        &self.overlay
    }

    /// Internal: data patches set the block reference directly
    /// (`Tile.updateBlockReference`).
    pub fn update_block_reference(&mut self, block: Arc<Block>) {
        self.block = block;
    }

    /// `Tile.team()`.
    ///
    /// TODO(building): use [`World::tile_team`](super::World::tile_team) —
    /// resolving the building needs the world's building arena, which `Tile`
    /// does not hold.
    pub fn team(&self) -> &Arc<Team> {
        crate::game::team(0)
    }

    /// `Tile.setTeam(Team)` — needs the building arena (TODO).
    pub fn set_team(&mut self, _team: Arc<Team>) {}

    /// `Tile.isCenter()` — the building-aware version is
    /// [`World::is_center`](super::World::is_center).
    pub fn is_center(&self) -> bool {
        self.build.is_none()
    }

    pub fn center_x(&self) -> i32 {
        self.x as i32
    }

    pub fn center_y(&self) -> i32 {
        self.y as i32
    }

    pub fn get_team_id(&self) -> i32 {
        self.team().id
    }

    /// Assigns the floor (`Tile.setFloor`); rendering/event hooks are headless
    /// no-ops here, but `Floor.floorChanged` is preserved.
    pub fn set_floor(&mut self, type_: Arc<Floor>) {
        if Arc::ptr_eq(&self.floor, &type_) {
            return;
        }
        let prev = std::mem::replace(&mut self.floor, type_);
        // `recache()`, pathfinder and `Events.fire(floorChange)` are headless
        // no-ops in this port.
        if !Arc::ptr_eq(&self.floor, &prev) {
            self.floor.floor_changed(self);
        }
    }

    /// `Tile.setOverlay(Block)`; building proximity hooks are TODO.
    pub fn set_overlay(&mut self, block: Arc<Floor>) {
        if Arc::ptr_eq(&self.overlay, &block) {
            return;
        }
        self.overlay = block;
    }

    /// `Tile.setOverlayQuiet(Block)`.
    pub fn set_overlay_quiet(&mut self, block: Arc<Floor>) {
        self.overlay = block;
    }

    /// Whether this tile can be walked through (`Tile.passable()`).
    ///
    /// The `build.checkSolid()` branch needs `Building` (TODO).
    pub fn passable(&self) -> bool {
        !((self.floor.block.solid && (self.block.is_air() || self.block.solidifes))
            || (self.block.solid && (!self.block.destructible && !self.block.update)))
    }

    /// `Tile.synthetic()`.
    pub fn synthetic(&self) -> bool {
        self.block.update || self.block.destructible
    }

    /// Whether this tile is solid (`Tile.solid()`).
    ///
    /// The `build.checkSolid()` branch needs the building arena; use
    /// [`World::solid`](super::World::solid) for the full check.
    pub fn solid(&self) -> bool {
        self.block.solid || self.floor.block.solid
    }

    /// `Tile.breakable()`.
    pub fn breakable(&self) -> bool {
        self.block.destructible || self.block.breakable || self.block.update
    }

    /// `Tile.dangerous()`.
    pub fn dangerous(&self) -> bool {
        !self.block.solid && (self.floor.is_deep() || self.floor.damages())
    }

    /// `Tile.isDeep()`.
    pub fn is_deep(&self) -> bool {
        self.block.is_air() && self.floor.is_deep()
    }

    /// `Tile.getHitbox(Rect)`.
    pub fn get_hitbox<'a>(&self, rect: &'a mut Rect) -> &'a mut Rect {
        rect.set_centered_wh(
            self.drawx(),
            self.drawy(),
            (self.block.size as f32) * VARS_TILESIZE,
            (self.block.size as f32) * VARS_TILESIZE,
        )
    }

    /// `Tile.getBounds(Rect)`.
    pub fn get_bounds<'a>(&self, rect: &'a mut Rect) -> &'a mut Rect {
        rect.set(
            self.worldx() - VARS_TILESIZE / 2.0,
            self.worldy() - VARS_TILESIZE / 2.0,
            VARS_TILESIZE,
            VARS_TILESIZE,
        )
    }

    /// `Tile.nearby(Point2)` — needs the world, so it takes the tile grid.
    pub fn nearby<'a>(&self, world: &'a super::World, dx: i32, dy: i32) -> Option<&'a Tile> {
        world.tile(self.x as i32 + dx, self.y as i32 + dy)
    }

    /// `Tile.nearby(int rotation)`.
    pub fn nearby_rot<'a>(&self, world: &'a super::World, rotation: i32) -> Option<&'a Tile> {
        match rotation {
            0 => world.tile(self.x as i32 + 1, self.y as i32),
            1 => world.tile(self.x as i32, self.y as i32 + 1),
            2 => world.tile(self.x as i32 - 1, self.y as i32),
            3 => world.tile(self.x as i32, self.y as i32 - 1),
            _ => None,
        }
    }

    /// `Tile.drop()`: the item this tile drops.
    pub fn drop(&self) -> Option<Arc<crate::r#type::Item>> {
        if self.overlay.block.is_air() || self.overlay.block.item_drop.is_none() {
            self.floor.block.item_drop.clone()
        } else {
            self.overlay.block.item_drop.clone()
        }
    }

    /// `Tile.wallDrop()`.
    pub fn wall_drop(&self) -> Option<Arc<crate::r#type::Item>> {
        if !self.block.solid {
            return None;
        }
        if self.block.item_drop.is_some() {
            self.block.item_drop.clone()
        } else if self.overlay.wall_ore && !self.block.synthetic() {
            self.overlay.block.item_drop.clone()
        } else {
            None
        }
    }

    /// `Tile.shouldSaveData()`.
    pub fn should_save_data(&self) -> bool {
        self.floor.block.save_data || self.overlay.block.save_data || self.block.save_data
    }

    /// `Tile.staticDarkness()`.
    pub fn static_darkness(&self) -> i32 {
        if self.block.solid && self.block.fills_tile && !self.block.synthetic() {
            self.data as i32
        } else {
            0
        }
    }

    /// `Tile.legSolid()`.
    pub fn leg_solid(&self) -> bool {
        self.static_darkness() >= 2 || (self.floor.block.solid && self.block.is_air())
    }

    /// `Tile.adjacentTo(Tile)`.
    pub fn adjacent_to(&self, tile: &Tile) -> bool {
        self.relative_to_tile(tile) != -1
    }

    /// `Tile.overlayID()`.
    pub fn overlay_id(&self) -> i16 {
        self.overlay.id()
    }

    /// `Tile.blockID()`.
    pub fn block_id(&self) -> i16 {
        self.block.id()
    }

    /// `Tile.floorID()`.
    pub fn floor_id(&self) -> i16 {
        self.floor.id()
    }

    /// `Tile.getPackedData()`: `PackedTileData.get(extraData, data, floorData,
    /// overlayData)`, laid out by the `@Struct` processor as `int extraData`
    /// (bits 0..32), then the three bytes (32..40, 40..48, 48..56) in a long.
    pub fn get_packed_data(&self) -> i64 {
        Tile::pack_data(self.extra_data, self.data, self.floor_data, self.overlay_data)
    }

    /// `Tile.setPackedData(long)`.
    pub fn set_packed_data(&mut self, packed: i64) {
        let (extra, data, floor, overlay) = Tile::unpack_data(packed);
        self.extra_data = extra;
        self.data = data;
        self.floor_data = floor;
        self.overlay_data = overlay;
    }

    /// `PackedTileData.get`.
    pub fn pack_data(extra: i32, data: i8, floor: i8, overlay: i8) -> i64 {
        ((extra as i64) & 0xFFFF_FFFF)
            | ((data as u8 as i64) << 32)
            | ((floor as u8 as i64) << 40)
            | ((overlay as u8 as i64) << 48)
    }

    /// `PackedTileData.{extraData,data,floorData,overlayData}`.
    pub fn unpack_data(packed: i64) -> (i32, i8, i8, i8) {
        (
            packed as i32,
            ((packed as u64 >> 32) & 0xFF) as u8 as i8,
            ((packed as u64 >> 40) & 0xFF) as u8 as i8,
            ((packed as u64 >> 48) & 0xFF) as u8 as i8,
        )
    }

    /// `Tile.worldx`/`worldy` as a point (Java `getX()`/`getY()`).
    pub fn get_x(&self) -> f32 {
        self.drawx()
    }

    pub fn get_y(&self) -> f32 {
        self.drawy()
    }

    /// Replaces the block slot directly (used by [`World`](crate::world::World)
    /// for multiblock proxies).
    pub(crate) fn set_block_arc(&mut self, block: Arc<Block>) {
        self.block = block;
    }

    /// Radius used by `Tile.circle` (Java's `Geometry.circle` loop).
    pub fn circle(&self, world: &super::World, radius: i32, cons: &mut impl FnMut(&Tile)) {
        arc::math::geom::circle_bounded(
            self.x as i32,
            self.y as i32,
            world.width(),
            world.height(),
            radius,
            &mut |x, y| {
                if let Some(tile) = world.tile(x, y) {
                    cons(tile);
                }
            },
        );
    }

    /// `Tile.getX()` (Position).
    pub fn pos_vec(&self) -> Vec2 {
        Vec2::new(self.get_x(), self.get_y())
    }
}

impl arc::math::geom::Position for Tile {
    fn get_x(&self) -> f32 {
        Tile::get_x(self)
    }
    fn get_y(&self) -> f32 {
        Tile::get_y(self)
    }
}

impl arc::math::geom::QuadTreeObject for Tile {
    fn hitbox(&self, out: &mut Rect) {
        self.get_hitbox(out);
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{}:{}[{},{}] entity={}",
            self.floor.name(),
            self.block.name,
            self.overlay.name(),
            self.x,
            self.y,
            match self.build {
                Some(id) => format!("Building#{id}"),
                None => "null".to_string(),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Floor;

    fn air() -> Arc<Floor> {
        Arc::new(Floor::new("air"))
    }

    #[test]
    fn new_tile_is_air() {
        let air = air();
        let t = Tile::new(3, 4, &air);
        assert_eq!(t.x, 3);
        assert_eq!(t.y, 4);
        assert!(t.block().is_air());
        assert!(Arc::ptr_eq(t.floor(), &air));
        assert!(Arc::ptr_eq(t.overlay(), &air));
        assert!(t.passable());
        assert!(!t.solid());
        assert!(!t.breakable());
        assert!(!t.is_deep());
        assert!(t.is_center());
        assert_eq!(t.team().id, 0);
    }

    #[test]
    fn coordinates_and_packing() {
        let air = air();
        let t = Tile::new(-20, 7, &air);
        assert_eq!(t.pos(), arc::math::geom::Point2::pack(-20, 7));
        assert_eq!(t.array(100), -20 + 7 * 100);
        assert_eq!(t.worldx(), -160.0);
        assert_eq!(t.worldy(), 56.0);
    }

    #[test]
    fn relative_to_matches_java_order() {
        let air = air();
        let c = Tile::new(0, 0, &air);
        // (x, y-1) -> 1, (x, y+1) -> 3, (x-1, y) -> 0, (x+1, y) -> 2
        assert_eq!(Tile::new(0, -1, &air).relative_to_tile(&c), 1);
        assert_eq!(Tile::new(0, 1, &air).relative_to_tile(&c), 3);
        assert_eq!(Tile::new(-1, 0, &air).relative_to_tile(&c), 0);
        assert_eq!(Tile::new(1, 0, &air).relative_to_tile(&c), 2);
        assert_eq!(Tile::new(2, 2, &air).relative_to_tile(&c), -1);
        // static float version
        assert_eq!(Tile::relative_to_f32(0.0, -1.5, 0.0, 0.0), 1);
        assert_eq!(Tile::relative_to_f32(-1.5, 0.0, 0.0, 0.0), 0);
        assert_eq!(Tile::relative_to_f32(0.2, 0.2, 0.0, 0.0), -1);
    }

    #[test]
    fn absolute_relative_to_uses_block_size() {
        let air = air();
        let mut wall = Block::new("wall");
        wall.size = 2;
        let t = Tile::with_block(0, 0, air.clone(), air.clone(), Arc::new(wall));
        // size 2 uses the +0.5 offsets; same-center point is not directional.
        assert_eq!(t.absolute_relative_to(0, 0), -1);
        assert_eq!(t.absolute_relative_to(2, 0), 0);
        assert_eq!(t.absolute_relative_to(0, 2), 1);
    }

    #[test]
    fn floors_overlays_and_solidity() {
        let air = air();

        let mut stone_block = Block::new("stone");
        stone_block.solid = true;
        stone_block.breakable = true;
        let stone = Arc::new(Floor::from_block(stone_block));

        let mut water = Floor::new("water");
        water.is_liquid = true;
        water.drown_time = 30.0;
        let water = Arc::new(water);

        let mut t = Tile::new(1, 1, &air);
        assert!(t.passable());
        t.set_floor(stone.clone());
        assert!(Arc::ptr_eq(t.floor(), &stone));
        assert!(t.solid());
        // a solid floor makes air above it non-passable, but not "deep"
        assert!(!t.passable());
        assert!(!t.is_deep());
        // `dangerous()` is `!block.solid && (floor deep || floor damages)`.
        assert!(!t.dangerous());
        t.set_floor(water.clone());
        assert!(!t.solid());
        assert!(t.is_deep());
        assert!(t.dangerous());
        t.set_overlay(stone.clone());
        assert_eq!(t.overlay_id(), stone.id());

        t.set_overlay_quiet(air.clone());
        assert!(Arc::ptr_eq(t.overlay(), &air));
    }

    #[test]
    fn drop_and_wall_drop() {
        let air = air();
        let mut ore = Floor::new("ore");
        ore.wall_ore = true;
        let ore = Arc::new(ore);

        let t = Tile::new(0, 0, &air);
        assert!(t.drop().is_none());
        assert!(t.wall_drop().is_none());

        let mut wall_block = Block::new("wall");
        wall_block.solid = true;
        let wall = Arc::new(wall_block);
        let mut t2 = Tile::with_block(0, 0, air.clone(), ore.clone(), wall);
        assert!(t2.wall_drop().is_none()); // wall has no drop and overlay isn't an ore item
        t2.overlay = ore.clone();
        assert!(t2.wall_drop().is_none()); // ore has no item_drop set
    }

    #[test]
    fn packed_data_roundtrip() {
        let air = air();
        let mut t = Tile::new(0, 0, &air);
        t.extra_data = -123456;
        t.data = -5;
        t.floor_data = 7;
        t.overlay_data = -128;

        let packed = t.get_packed_data();
        let mut other = Tile::new(0, 0, &air);
        other.set_packed_data(packed);
        assert_eq!(other.extra_data, -123456);
        assert_eq!(other.data, -5);
        assert_eq!(other.floor_data, 7);
        assert_eq!(other.overlay_data, -128);
    }

    #[test]
    fn darkness_and_legs() {
        let air = air();
        let mut wall_block = Block::new("wall");
        wall_block.solid = true;
        wall_block.fills_tile = true;
        wall_block.cache_layer = crate::graphics::CacheLayer::Walls;
        let wall = Arc::new(wall_block);

        let mut t = Tile::with_block(0, 0, air.clone(), air.clone(), wall);
        assert!(t.is_darkened());
        t.data = 3;
        assert_eq!(t.static_darkness(), 3);
        assert!(t.leg_solid());
        assert!(!t.synthetic());
    }

    #[test]
    fn hitbox_and_bounds() {
        let air = air();
        let t = Tile::new(2, 3, &air);
        let mut rect = Rect::default();
        t.get_hitbox(&mut rect);
        assert_eq!((rect.width, rect.height), (8.0, 8.0));
        assert_eq!((rect.x, rect.y), (12.0, 20.0));
        t.get_bounds(&mut rect);
        assert_eq!((rect.x, rect.y), (12.0, 20.0));
        assert_eq!((rect.width, rect.height), (8.0, 8.0));
    }
}