//! Mirrors `mindustry.core.World` (Java package `mindustry.core`; this port
//! keeps it under `world` next to [`Tiles`]/[`Tile`], like `ContentLoader`
//! lives under `ctype`).
//!
//! `Rules`/`GameState`/`map`/`Sector` are not ported yet, so the parts that
//! depend on them are documented TODOs:
//!
//! * `isInMapArea` only checks tile bounds (no `limitMapArea` rect);
//! * `getDarkness` implements the tile-data part only (no border/sector
//!   blending);
//! * `endMapLoad` does not resize `Groups` or update building proximity;
//! * `addDarkness` is fully ported.
//!
//! Buildings are not ported: `Tile.build` is always `None`, so placement only
//! assigns block references (including multiblock proxies) and skips the
//! `changeBuild`/proximity machinery. That machinery is a documented TODO for
//! the `Building` port.

use std::sync::Arc;

use arc::math::Mathf;
use arc::math::geom::{Point2, Rect};

use crate::game::Team;
use crate::VARS_TILESIZE;

use super::{Block, Floor, Tile, Tiles};

/// Mirrors `Vars.finalWorldBounds`.
pub const FINAL_WORLD_BOUNDS: f32 = 250.0;
/// Mirrors `Vars.darkRadius`.
pub const DARK_RADIUS: i32 = 4;

/// A world holder (tiles + change counters + map-load state).
#[derive(Debug)]
pub struct World {
    pub tiles: Tiles,

    /// Number of tile changes in this session (`World.tileChanges`, starts at 1).
    pub tile_changes: i32,
    /// Number of floor changes in this session (`World.floorChanges`, starts at 1).
    pub floor_changes: i32,

    generating: bool,
    invalid_map: bool,

    air: Arc<Floor>,
}

impl World {
    /// Creates a world of the given size, filled with `air`.
    pub fn new(width: i32, height: i32, air: Arc<Floor>) -> Self {
        World {
            tiles: Tiles::new(width, height, air.clone()),
            tile_changes: 1,
            floor_changes: 1,
            generating: false,
            invalid_map: false,
            air,
        }
    }

    /// The air floor used for empty tiles / out-of-bounds lookups.
    pub fn air(&self) -> &Arc<Floor> {
        &self.air
    }

    pub fn is_invalid_map(&self) -> bool {
        self.invalid_map
    }

    // --- grid queries -----------------------------------------------------

    /// `World.solid(int, int)`: out-of-bounds counts as solid.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).map(|t| t.solid()).unwrap_or(true)
    }

    /// `World.passable(int, int)`.
    pub fn passable(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).map(|t| t.passable()).unwrap_or(false)
    }

    /// `World.wallSolid(int, int)`.
    pub fn wall_solid(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).map(|t| t.block().solid).unwrap_or(true)
    }

    /// `World.wallSolidFull(int, int)`.
    pub fn wall_solid_full(&self, x: i32, y: i32) -> bool {
        self.tile(x, y)
            .map(|t| t.block().solid && t.block().fills_tile)
            .unwrap_or(true)
    }

    /// `World.isAccessible(int, int)`.
    pub fn is_accessible(&self, x: i32, y: i32) -> bool {
        !self.wall_solid(x, y - 1)
            || !self.wall_solid(x, y + 1)
            || !self.wall_solid(x - 1, y)
            || !self.wall_solid(x + 1, y)
    }

    pub fn width(&self) -> i32 {
        self.tiles.width
    }

    pub fn height(&self) -> i32 {
        self.tiles.height
    }

    /// `World.unitWidth()` — width in world units.
    pub fn unit_width(&self) -> i32 {
        self.width() * VARS_TILESIZE as i32
    }

    /// `World.unitHeight()` — height in world units.
    pub fn unit_height(&self) -> i32 {
        self.height() * VARS_TILESIZE as i32
    }

    /// `World.floor(int, int)`; out of bounds returns air's floor.
    pub fn floor(&self, x: i32, y: i32) -> Arc<Floor> {
        self.tile(x, y).map(|t| t.floor().clone()).unwrap_or_else(|| self.air.clone())
    }

    /// `World.floorWorld(float, float)`.
    pub fn floor_world(&self, x: f32, y: f32) -> Arc<Floor> {
        self.tile_world(x, y)
            .map(|t| t.floor().clone())
            .unwrap_or_else(|| self.air.clone())
    }

    /// `World.tile(int pos)`.
    pub fn tile_pos(&self, pos: i32) -> Option<&Tile> {
        self.tile(Point2::x(pos), Point2::y(pos))
    }

    /// `World.tile(int, int)`.
    pub fn tile(&self, x: i32, y: i32) -> Option<&Tile> {
        self.tiles.get(x, y)
    }

    /// Mutable [`World::tile`].
    pub fn tile_mut(&mut self, x: i32, y: i32) -> Option<&mut Tile> {
        self.tiles.get_mut(x, y)
    }

    /// `World.rawTile(int, int)` — panics out of bounds.
    pub fn raw_tile(&self, x: i32, y: i32) -> &Tile {
        self.tiles.getn(x, y)
    }

    /// `World.tileWorld(float, float)`.
    pub fn tile_world(&self, x: f32, y: f32) -> Option<&Tile> {
        self.tile(Mathf::round(x / VARS_TILESIZE), Mathf::round(y / VARS_TILESIZE))
    }

    /// The building id on a tile (Java `World.build(int, int)`); buildings are
    /// not ported, so this is the forward-reference id.
    pub fn build_id(&self, x: i32, y: i32) -> Option<i32> {
        self.tile(x, y).and_then(|t| t.build)
    }

    /// `World.build(int pos)`.
    pub fn build_id_pos(&self, pos: i32) -> Option<i32> {
        self.tile_pos(pos).and_then(|t| t.build)
    }

    /// `World.tileBuilding(int, int)`.
    pub fn tile_building(&self, x: i32, y: i32) -> Option<&Tile> {
        self.tile(x, y)
    }

    /// `World.buildWorld(float, float)`.
    pub fn build_world(&self, x: f32, y: f32) -> Option<i32> {
        self.build_id(Mathf::round(x / VARS_TILESIZE), Mathf::round(y / VARS_TILESIZE))
    }

    /// `World.conv(float)`: world → tile coordinates.
    pub fn conv(coord: f32) -> f32 {
        coord / VARS_TILESIZE
    }

    /// `World.unconv(float)`: tile → world coordinates.
    pub fn unconv(coord: f32) -> f32 {
        coord * VARS_TILESIZE
    }

    /// `World.toTile(float)` — uses Java `Math.round` semantics.
    pub fn to_tile(coord: f32) -> i32 {
        Mathf::round(coord / VARS_TILESIZE)
    }

    /// `World.packArray(int, int)`.
    pub fn pack_array(&self, x: i32, y: i32) -> i32 {
        x + y * self.tiles.width
    }

    /// `World.getQuadBounds(Rect)`.
    pub fn get_quad_bounds<'a>(&self, out: &'a mut Rect) -> &'a mut Rect {
        out.set(
            -FINAL_WORLD_BOUNDS,
            -FINAL_WORLD_BOUNDS,
            self.width() as f32 * VARS_TILESIZE + FINAL_WORLD_BOUNDS * 2.0,
            self.height() as f32 * VARS_TILESIZE + FINAL_WORLD_BOUNDS * 2.0,
        )
    }

    /// `World.isInMapArea(int, int)`.
    ///
    /// TODO(rules): the `limitMapArea` rectangle (`state.rules`) is not ported.
    pub fn is_in_map_area(&self, x: i32, y: i32) -> bool {
        self.tiles.in_bounds(x, y)
    }

    // --- map lifecycle ----------------------------------------------------

    /// `World.clearBuildings()` (no buildings yet).
    pub fn clear_buildings(&mut self) {
        for tile in self.tiles.iter_mut() {
            tile.build = None;
        }
    }

    /// `World.resize(int, int)`; only use when loading saves.
    pub fn resize(&mut self, width: i32, height: i32) {
        self.clear_buildings();
        if self.tiles.width != width || self.tiles.height != height {
            self.tiles = Tiles::new(width, height, self.air.clone());
        }
    }

    /// `World.beginMapLoad()`: tile events are suppressed until `endMapLoad`.
    pub fn begin_map_load(&mut self) {
        self.generating = true;
    }

    /// `World.endMapLoad()`.
    ///
    /// TODO(building/groups): legacy block removal, building proximity updates
    /// and `Groups.resize` happen here in Java.
    pub fn end_map_load(&mut self) {
        self.add_darkness();
        self.generating = false;
    }

    pub fn set_generating(&mut self, generating: bool) {
        self.generating = generating;
    }

    pub fn is_generating(&self) -> bool {
        self.generating
    }

    /// `World.loadGenerator(int, int, Cons<Tiles>)`.
    pub fn load_generator(&mut self, width: i32, height: i32, generator: impl FnOnce(&mut Tiles)) {
        self.begin_map_load();
        self.resize(width, height);
        generator(&mut self.tiles);
        self.end_map_load();
    }

    // --- mutation ---------------------------------------------------------

    /// Mirrors `Tile.setBlock(Block, Team, int)`.
    ///
    /// TODO(building): `preChanged`, `changeBuild`, building team assignment
    /// and proximity updates.
    pub fn set_block(&mut self, x: i32, y: i32, block: Arc<Block>, team: Arc<Team>, rotation: i32) {
        if !self.tiles.in_bounds(x, y) {
            return;
        }
        // TODO(building): `rotation` is stored on the building.
        let _ = rotation;

        // Static blocks recache in Java (renderer); headless no-op.

        self.tiles.getn_mut(x, y).changing = true;
        self.tiles.getn_mut(x, y).set_block_arc(block.clone());

        if block.is_multiblock() {
            let size = block.size;
            let offset = -(size - 1) / 2;

            // Two passes: first clears, second assigns proxies.
            for pass in 0..2 {
                for dx in 0..size {
                    for dy in 0..size {
                        let worldx = dx + offset + x;
                        let worldy = dy + offset + y;
                        if worldx == x && worldy == y {
                            continue;
                        }
                        if !self.tiles.in_bounds(worldx, worldy) {
                            continue;
                        }

                        if pass == 0 {
                            // `other.setBlock(Blocks.air)`
                            let air = self.air.block.clone();
                            self.set_block(worldx, worldy, air, team.clone(), 0);
                        } else {
                            let build = self.tiles.getn(x, y).build;
                            let other = self.tiles.getn_mut(worldx, worldy);
                            other.set_block_arc(block.clone());
                            other.build = build;
                        }
                    }
                }
            }
        }

        self.tiles.getn_mut(x, y).changing = false;
        self.changed(x, y);
        block.block_changed(self.tiles.getn(x, y));
    }

    /// Sets a tile's block to air (`Tile.setAir`).
    pub fn set_air(&mut self, x: i32, y: i32) {
        let air = self.air.block.clone();
        let team = crate::game::team(0).clone();
        self.set_block(x, y, air, team, 0);
    }

    /// Removes the block from a tile (`Tile.remove`).
    pub fn remove(&mut self, x: i32, y: i32) {
        self.set_air(x, y);
    }

    /// Mirrors `Tile.setFloor`.
    pub fn set_floor(&mut self, x: i32, y: i32, floor: Arc<Floor>) {
        if let Some(tile) = self.tiles.get_mut(x, y) {
            tile.set_floor(floor);
            if !self.generating {
                self.floor_changes += 1;
            }
        }
    }

    /// Mirrors `Tile.setOverlay`.
    pub fn set_overlay(&mut self, x: i32, y: i32, overlay: Arc<Floor>) {
        if let Some(tile) = self.tiles.get_mut(x, y) {
            tile.set_overlay(overlay);
        }
    }

    /// Number of times tiles changed, used by polling blocks (`tileChanges`).
    fn changed(&mut self, _x: i32, _y: i32) {
        if !self.generating {
            self.tile_changes += 1;
        }
    }

    /// `Tile.getLinkedTiles` for a multiblock of `block` placed at `(x, y)`.
    pub fn linked_tiles(&self, x: i32, y: i32, block: &Block) -> Vec<&Tile> {
        let mut out = Vec::new();
        if block.is_multiblock() {
            let size = block.size;
            let o = block.size_offset;
            for dx in 0..size {
                for dy in 0..size {
                    if let Some(tile) = self.tile(x + dx + o, y + dy + o) {
                        out.push(tile);
                    }
                }
            }
        } else if let Some(tile) = self.tile(x, y) {
            out.push(tile);
        }
        out
    }

    // --- darkness ---------------------------------------------------------

    /// `World.addDarkness(Tiles)`.
    pub fn add_darkness(&mut self) {
        let width = self.tiles.width;
        let len = self.tiles.len();
        let mut dark = vec![0i8; len];
        let mut write_buffer = vec![0i8; len];
        let dark_iterations = DARK_RADIUS as i8;

        for i in 0..len {
            if self.tiles.geti(i as i32).is_darkened() {
                dark[i] = dark_iterations;
            }
        }

        for _ in 0..dark_iterations {
            for tile in self.tiles.iter() {
                let idx = (tile.y as i32 * width + tile.x as i32) as usize;
                let mut min = false;
                for point in arc::math::geom::D4 {
                    let new_x = tile.x as i32 + point.x;
                    let new_y = tile.y as i32 + point.y;
                    if self.tiles.in_bounds(new_x, new_y) {
                        let nidx = (new_y * width + new_x) as usize;
                        if dark[nidx] < dark[idx] {
                            min = true;
                            break;
                        }
                    }
                }
                write_buffer[idx] = (dark[idx] as i32 - Mathf::num(min)) .max(0) as i8;
            }
            dark.copy_from_slice(&write_buffer);
        }

        let height = self.tiles.height;
        for tile in self.tiles.iter_mut() {
            let idx = (tile.y as i32 * width + tile.x as i32) as usize;

            if tile.is_darkened() {
                tile.data = dark[idx];
            }

            if dark[idx] as i32 == DARK_RADIUS {
                let mut full = true;
                for p in arc::math::geom::D4 {
                    let px = p.x + tile.x as i32;
                    let py = p.y + tile.y as i32;
                    if px >= 0 && px < width && py >= 0 && py < height {
                        let nidx = (py * width + px) as usize;
                        if !(tile.is_darkened() && dark[nidx] as i32 == 4) {
                            full = false;
                            break;
                        }
                    }
                }
                if full {
                    tile.data = (DARK_RADIUS + 1) as i8;
                }
            }
        }
    }

    /// `World.getWallDarkness(Tile)`.
    pub fn get_wall_darkness(&self, tile: &Tile) -> i8 {
        if tile.is_darkened() {
            let mut min_dst = DARK_RADIUS + 1;
            for cx in (tile.x as i32 - DARK_RADIUS)..=(tile.x as i32 + DARK_RADIUS) {
                for cy in (tile.y as i32 - DARK_RADIUS)..=(tile.y as i32 + DARK_RADIUS) {
                    if self.tiles.in_bounds(cx, cy) && !self.raw_tile(cx, cy).is_darkened() {
                        min_dst = min_dst.min((cx - tile.x as i32).abs() + (cy - tile.y as i32).abs());
                    }
                }
            }
            (min_dst - 1).max(0) as i8
        } else {
            0
        }
    }

    /// `World.getDarkness(int, int)` — the tile-data part only.
    ///
    /// TODO(rules/sector): border darkness and sector circle blending use
    /// `Rules`/`Sector`, which are not ported yet.
    pub fn get_darkness(&self, x: i32, y: i32) -> f32 {
        if let Some(tile) = self.tile(x, y) {
            if tile.is_darkened() {
                return tile.data as f32;
            }
        }
        0.0
    }

    // --- raycasts ---------------------------------------------------------

    /// `World.raycastEachWorld(float, float, float, float, Raycaster)`.
    pub fn raycast_each_world(
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        cons: &mut impl FnMut(i32, i32) -> bool,
    ) {
        World::raycast_each(
            World::to_tile(x0),
            World::to_tile(y0),
            World::to_tile(x1),
            World::to_tile(y1),
            cons,
        )
    }

    /// `World.raycastEach(int, int, int, int, Raycaster)`.
    pub fn raycast_each(
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        cons: &mut impl FnMut(i32, i32) -> bool,
    ) {
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx - dy;

        loop {
            if cons(x, y) {
                break;
            }
            if x == x2 && y == y2 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// `World.raycastEachNoDiagonalWorld(float, float, float, float, Raycaster)`.
    pub fn raycast_each_no_diagonal_world(
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        cons: &mut impl FnMut(i32, i32) -> bool,
    ) {
        World::raycast_each_no_diagonal(
            World::to_tile(x0),
            World::to_tile(y0),
            World::to_tile(x1),
            World::to_tile(y1),
            cons,
        )
    }

    /// `World.raycastEachNoDiagonal(int, int, int, int, Raycaster)`.
    pub fn raycast_each_no_diagonal(
        start_x: i32,
        start_y: i32,
        end_x: i32,
        end_y: i32,
        cons: &mut impl FnMut(i32, i32) -> bool,
    ) {
        let mut x = start_x;
        let mut y = start_y;
        let x_dist = (end_x - x).abs();
        let y_dist = -(end_y - y).abs();
        let x_step = if x < end_x { 1 } else { -1 };
        let y_step = if y < end_y { 1 } else { -1 };
        let mut error = x_dist + y_dist;

        loop {
            if cons(x, y) || (x == end_x && y == end_y) {
                break;
            }

            if 2 * error - y_dist > x_dist - 2 * error {
                error += y_dist;
                x += x_step;
            } else {
                error += x_dist;
                y += y_step;
            }
        }
    }

    /// `World.raycast(int, int, int, int, Raycaster)`; returns whether `cons`
    /// ever returned true.
    pub fn raycast(
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        cons: &mut impl FnMut(i32, i32) -> bool,
    ) -> bool {
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx - dy;

        loop {
            if cons(x, y) {
                return true;
            }
            if x == x2 && y == y2 {
                return false;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ctype::{Content, MappableContent};

    fn air() -> Arc<Floor> {
        Arc::new(Floor::new("air"))
    }

    fn world(w: i32, h: i32) -> World {
        World::new(w, h, air())
    }

    #[test]
    fn conversions_match_java_rounding() {
        // Java `Math.round(coord / tilesize)`; -20 / 8 = -2.5 -> -2.
        assert_eq!(World::to_tile(-20.0), -2);
        assert_eq!(World::to_tile(20.0), 3); // 2.5 -> 3
        assert_eq!(World::to_tile(3.9), 0);
        assert_eq!(World::conv(16.0), 2.0);
        assert_eq!(World::unconv(2.0), 16.0);
    }

    #[test]
    fn tile_lookups_and_solidity() {
        let mut w = world(4, 4);
        assert_eq!(w.width(), 4);
        assert_eq!(w.unit_width(), 32);
        assert_eq!(w.pack_array(1, 2), 9);
        assert!(!w.solid(0, 0));
        assert!(w.solid(-1, 0)); // out of bounds is solid
        assert!(w.passable(0, 0));
        assert!(!w.passable(-1, 0));

        let mut wall_block = Block::new("wall");
        wall_block.solid = true;
        let wall = Arc::new(wall_block);
        let team = crate::game::team(0).clone();
        w.set_block(1, 1, wall, team, 0);
        assert!(w.solid(1, 1));
        assert!(w.wall_solid(1, 1));
        assert!(w.wall_solid_full(1, 1));
        assert!(!w.passable(1, 1));
        assert_eq!(w.tile(1, 1).unwrap().block_id(), w.tile(1, 1).unwrap().block().id());
        assert_eq!(w.tile_changes, 2);
    }

    #[test]
    fn multiblock_places_proxies() {
        let mut w = world(8, 8);
        let mut big = Block::new("big");
        big.size = 3;
        let big = Arc::new(big);

        let team = crate::game::team(0).clone();
        w.set_block(4, 4, big.clone(), team, 0);

        // size 3 -> covers (3..5); every tile references the same block.
        for x in 3..=5 {
            for y in 3..=5 {
                assert_eq!(w.tile(x, y).unwrap().block().name, "big");
            }
        }
        assert_eq!(w.linked_tiles(4, 4, &big).len(), 9);

        // removing clears all covered tiles
        w.remove(4, 4);
        for x in 3..=5 {
            for y in 3..=5 {
                assert!(w.tile(x, y).unwrap().block().is_air());
            }
        }
    }

    #[test]
    fn floors_and_overlays() {
        let mut w = world(4, 4);
        let mut water = Floor::new("water");
        water.is_liquid = true;
        water.drown_time = 10.0;
        let water = Arc::new(water);
        w.set_floor(2, 2, water.clone());
        assert_eq!(w.floor(2, 2).id(), water.id());
        assert!(w.tile(2, 2).unwrap().is_deep());
        assert_eq!(w.floor(-1, -1).name(), "air");
        assert_eq!(w.floor_world(17.0, 17.0).id(), water.id());
        assert_eq!(w.floor_changes, 2);
    }

    #[test]
    fn map_load_suppresses_counters_and_darkens() {
        let mut w = world(15, 15);
        let mut wall_block = Block::new("wall");
        wall_block.solid = true;
        wall_block.cache_layer = crate::graphics::CacheLayer::Walls;
        let wall = Arc::new(wall_block);
        let team = crate::game::team(0).clone();

        w.begin_map_load();
        // A large solid region: tiles >= darkRadius+2 from the edge stay fully
        // dark (`darkRadius + 1`), edge tiles decay to 0.
        for x in 1..=13 {
            for y in 1..=13 {
                w.set_block(x, y, wall.clone(), team.clone(), 0);
            }
        }
        w.set_floor(1, 1, Arc::new(Floor::new("stone")));
        assert_eq!(w.tile_changes, 1);
        assert_eq!(w.floor_changes, 1);
        w.end_map_load();
        assert!(!w.is_generating());

        assert_eq!(w.tile(7, 7).unwrap().data, 5);
        assert_eq!(w.get_darkness(7, 7), 5.0);
        assert_eq!(w.tile(1, 1).unwrap().data, 0);
        assert_eq!(w.get_darkness(0, 0), 0.0);
        // The search window is only `darkRadius` wide; when no non-darkened
        // tile is found, the result is `darkRadius` (5 - 1).
        assert_eq!(w.get_wall_darkness(w.tile(7, 7).unwrap()), 4);
    }

    #[test]
    fn quad_bounds_and_map_area() {
        let w = world(10, 12);
        let mut rect = Rect::default();
        w.get_quad_bounds(&mut rect);
        assert_eq!(rect.x, -FINAL_WORLD_BOUNDS);
        assert_eq!(rect.width, 10.0 * 8.0 + FINAL_WORLD_BOUNDS * 2.0);
        assert!(w.is_in_map_area(0, 0));
        assert!(!w.is_in_map_area(10, 0));
    }

    #[test]
    fn raycast_visits_expected_tiles() {
        let mut visited = Vec::new();
        let found = World::raycast(0, 0, 3, 3, &mut |x, y| {
            visited.push((x, y));
            false
        });
        assert!(!found);
        assert_eq!(visited.first(), Some(&(0, 0)));
        assert_eq!(visited.last(), Some(&(3, 3)));
        assert!(visited.contains(&(2, 2)));

        let mut each = Vec::new();
        World::raycast_each(0, 0, 2, 2, &mut |x, y| {
            each.push((x, y));
            false
        });
        assert_eq!(each, vec![(0, 0), (1, 1), (2, 2)]);

        // stops when the closure returns true
        let mut count = 0;
        let found = World::raycast(0, 0, 5, 0, &mut |x, _y| {
            count += 1;
            x == 2
        });
        assert!(found);
        assert_eq!(count, 3);
    }

    #[test]
    fn no_diagonal_raycast_moves_axis_aligned() {
        let mut visited = Vec::new();
        World::raycast_each_no_diagonal(0, 0, 2, 2, &mut |x, y| {
            visited.push((x, y));
            false
        });
        assert_eq!(visited.first(), Some(&(0, 0)));
        assert_eq!(visited.last(), Some(&(2, 2)));
        // every step changes only one axis
        for pair in visited.windows(2) {
            let dx = (pair[1].0 - pair[0].0).abs();
            let dy = (pair[1].1 - pair[0].1).abs();
            assert_eq!(dx + dy, 1);
        }
    }

    #[test]
    fn load_generator_fills_tiles() {
        let mut w = world(0, 0);
        let stone = Arc::new(Floor::new("stone"));
        let air_block = w.air().block.clone();
        w.load_generator(3, 3, move |tiles| {
            for x in 0..3 {
                for y in 0..3 {
                    tiles.getn_mut(x, y).set_floor(stone.clone());
                }
            }
            let _ = &air_block;
        });
        assert_eq!(w.width(), 3);
        assert_eq!(w.floor(0, 0).name(), "stone");
    }
}