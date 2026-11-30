//! Mirrors `mindustry.world.Tiles`.
//!
//! Java allocates the tile array lazily and `fill()` creates the `Tile`
//! objects; Rust needs initialized elements, so [`Tiles::new`] fills with air
//! tiles immediately (`fill()` re-fills them).
//!
//! `Puddle`/`Fire` are not ported yet, so the `puddles`/`fires` arrays are
//! omitted with a TODO; nothing in the ported code uses them.

use std::sync::Arc;

use arc::math::geom::Point2;

use super::{Floor, Tile};

/// A tile container.
#[derive(Debug)]
pub struct Tiles {
    pub width: i32,
    pub height: i32,

    array: Vec<Tile>,
    air: Arc<Floor>,

    tmp_floor_state: Option<Vec<i64>>,
    tmp_block_state: Option<Vec<i64>>,
}

impl Tiles {
    /// Creates an empty `width`×`height` tile set full of air tiles.
    pub fn new(width: i32, height: i32, air: Arc<Floor>) -> Self {
        let mut tiles = Tiles {
            width,
            height,
            array: Vec::new(),
            air,
            tmp_floor_state: None,
            tmp_block_state: None,
        };
        tiles.fill();
        tiles
    }

    /// The air floor this set uses for defaults (Java `Blocks.air`).
    pub fn air(&self) -> &Arc<Floor> {
        &self.air
    }

    pub fn len(&self) -> usize {
        self.array.len()
    }

    pub fn is_empty(&self) -> bool {
        self.array.is_empty()
    }

    /// `Tiles.getTmpFloorState(int)`.
    pub fn get_tmp_floor_state(&self, pos: i32) -> i64 {
        self.tmp_floor_state.as_ref().map(|s| s[pos as usize]).unwrap_or(0)
    }

    /// `Tiles.setTmpFloorState(int, long)`.
    pub fn set_tmp_floor_state(&mut self, pos: i32, value: i64) {
        let len = self.array.len();
        let state = self.tmp_floor_state.get_or_insert_with(|| vec![0; len]);
        if state.len() != len {
            *state = vec![0; len];
        }
        state[pos as usize] = value;
    }

    /// `Tiles.getTmpBlockState(int)`.
    pub fn get_tmp_block_state(&self, pos: i32) -> i64 {
        self.tmp_block_state.as_ref().map(|s| s[pos as usize]).unwrap_or(0)
    }

    /// `Tiles.setTmpBlockState(int, long)`.
    pub fn set_tmp_block_state(&mut self, pos: i32, value: i64) {
        let len = self.array.len();
        let state = self.tmp_block_state.get_or_insert_with(|| vec![0; len]);
        if state.len() != len {
            *state = vec![0; len];
        }
        state[pos as usize] = value;
    }

    /// `Tiles.each(Intc2)`: every coordinate, column-major (`x` outer).
    pub fn each(&self, mut cons: impl FnMut(i32, i32)) {
        for x in 0..self.width {
            for y in 0..self.height {
                cons(x, y);
            }
        }
    }

    /// Fills this tile set with empty air tiles.
    pub fn fill(&mut self) {
        self.array.clear();
        self.array.reserve((self.width * self.height) as usize);
        for i in 0..(self.width * self.height) {
            let x = i % self.width;
            let y = i / self.width;
            self.array.push(Tile::new(x, y, &self.air));
        }
        self.tmp_floor_state = None;
        self.tmp_block_state = None;
    }

    /// Sets a tile at a position; does not range-check (`Tiles.set`).
    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        let i = (y * self.width + x) as usize;
        self.array[i] = tile;
    }

    /// Sets a tile at a raw array position (`Tiles.seti`).
    pub fn seti(&mut self, i: i32, tile: Tile) {
        self.array[i as usize] = tile;
    }

    /// Whether these coordinates are in bounds (`Tiles.in`).
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width && y >= 0 && y < self.height
    }

    /// A tile at the coordinates, or `None` when out of bounds (`Tiles.get`).
    pub fn get(&self, x: i32, y: i32) -> Option<&Tile> {
        if !self.in_bounds(x, y) {
            None
        } else {
            self.array.get((y * self.width + x) as usize)
        }
    }

    /// Mutable variant of [`Tiles::get`].
    pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut Tile> {
        if !self.in_bounds(x, y) {
            None
        } else {
            let i = (y * self.width + x) as usize;
            self.array.get_mut(i)
        }
    }

    /// A tile at the coordinates; panics when out of bounds (`Tiles.getn`).
    pub fn getn(&self, x: i32, y: i32) -> &Tile {
        self.get(x, y).unwrap_or_else(|| {
            panic!("{}, {} out of bounds: width={}, height={}", x, y, self.width, self.height)
        })
    }

    /// Mutable variant of [`Tiles::getn`].
    pub fn getn_mut(&mut self, x: i32, y: i32) -> &mut Tile {
        let (w, h) = (self.width, self.height);
        let i = if x < 0 || x >= w || y < 0 || y >= h {
            panic!("{}, {} out of bounds: width={}, height={}", x, y, w, h)
        } else {
            (y * w + x) as usize
        };
        &mut self.array[i]
    }

    /// A tile at the coordinates, clamped (`Tiles.getc`).
    pub fn getc(&self, x: i32, y: i32) -> &Tile {
        let x = x.clamp(0, self.width - 1);
        let y = y.clamp(0, self.height - 1);
        &self.array[(y * self.width + x) as usize]
    }

    /// Mutable variant of [`Tiles::getc`].
    pub fn getc_mut(&mut self, x: i32, y: i32) -> &mut Tile {
        let x = x.clamp(0, self.width - 1);
        let y = y.clamp(0, self.height - 1);
        let i = (y * self.width + x) as usize;
        &mut self.array[i]
    }

    /// A tile at an iteration index (`Tiles.geti`).
    pub fn geti(&self, idx: i32) -> &Tile {
        &self.array[idx as usize]
    }

    /// Mutable variant of [`Tiles::geti`].
    pub fn geti_mut(&mut self, idx: i32) -> &mut Tile {
        &mut self.array[idx as usize]
    }

    /// A tile at a packed position (`Tiles.getp`), not the same as `geti`.
    pub fn getp(&self, pos: i32) -> Option<&Tile> {
        self.get(Point2::x(pos), Point2::y(pos))
    }

    /// Mutable variant of [`Tiles::getp`].
    pub fn getp_mut(&mut self, pos: i32) -> Option<&mut Tile> {
        self.get_mut(Point2::x(pos), Point2::y(pos))
    }

    /// `Tiles.eachTile(Cons<Tile>)`.
    pub fn each_tile(&self, mut cons: impl FnMut(&Tile)) {
        for tile in &self.array {
            cons(tile);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tile> {
        self.array.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Tile> {
        self.array.iter_mut()
    }

    /// The raw backing array (used by world generation / save code).
    pub fn raw(&self) -> &[Tile] {
        &self.array
    }

    pub fn raw_mut(&mut self) -> &mut [Tile] {
        &mut self.array
    }
}

impl<'a> IntoIterator for &'a Tiles {
    type Item = &'a Tile;
    type IntoIter = std::slice::Iter<'a, Tile>;

    fn into_iter(self) -> Self::IntoIter {
        self.array.iter()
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
    fn new_fills_air_tiles() {
        let tiles = Tiles::new(4, 3, air());
        assert_eq!(tiles.len(), 12);
        for (i, tile) in tiles.iter().enumerate() {
            assert_eq!(tile.x as usize % 4, i % 4);
            assert_eq!(tile.y as usize, i / 4);
            assert!(tile.block().is_air());
        }
    }

    #[test]
    fn bounds_and_accessors() {
        let mut tiles = Tiles::new(4, 3, air());
        assert!(tiles.in_bounds(0, 0));
        assert!(tiles.in_bounds(3, 2));
        assert!(!tiles.in_bounds(-1, 0));
        assert!(!tiles.in_bounds(4, 0));
        assert!(!tiles.in_bounds(0, 3));
        assert!(tiles.get(4, 0).is_none());
        assert_eq!(tiles.getc(-5, 9).x, 0);
        assert_eq!(tiles.getc(-5, 9).y, 2);

        // set/get roundtrip by position and by index
        let mut t = Tile::new(1, 1, tiles.air());
        t.data = 9;
        tiles.set(1, 1, t);
        assert_eq!(tiles.getn(1, 1).data, 9);
        assert_eq!(tiles.geti(1 + 1 * 4).x, 1);

        tiles.getn_mut(2, 2).data = 3;
        assert_eq!(tiles.get(2, 2).unwrap().data, 3);

        tiles.getc_mut(99, 99).data = 1;
        assert_eq!(tiles.get(3, 2).unwrap().data, 1);
    }

    #[test]
    fn packed_positions() {
        let tiles = Tiles::new(8, 8, air());
        let pos = Point2::pack(5, 3);
        assert_eq!(tiles.getp(pos).unwrap().x, 5);
        assert_eq!(tiles.getp(pos).unwrap().y, 3);
        assert!(tiles.getp(Point2::pack(-1, 0)).is_none());
    }

    #[test]
    fn fill_resets_tiles() {
        let mut tiles = Tiles::new(2, 2, air());
        tiles.getn_mut(0, 0).data = 7;
        tiles.fill();
        assert_eq!(tiles.getn(0, 0).data, 0);
        assert_eq!(tiles.len(), 4);
    }

    #[test]
    fn temporary_states() {
        let mut tiles = Tiles::new(2, 2, air());
        assert_eq!(tiles.get_tmp_floor_state(0), 0);
        tiles.set_tmp_floor_state(1, 42);
        assert_eq!(tiles.get_tmp_floor_state(1), 42);
        assert_eq!(tiles.get_tmp_floor_state(0), 0);
        assert_eq!(tiles.get_tmp_block_state(3), 0);
        tiles.set_tmp_block_state(3, -1);
        assert_eq!(tiles.get_tmp_block_state(3), -1);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn getn_panics_out_of_bounds() {
        let tiles = Tiles::new(2, 2, air());
        tiles.getn(2, 0);
    }

    #[test]
    fn each_is_column_major() {
        let tiles = Tiles::new(2, 2, air());
        let mut coords = Vec::new();
        tiles.each(|x, y| coords.push((x, y)));
        assert_eq!(coords, vec![(0, 0), (0, 1), (1, 0), (1, 1)]);
    }
}