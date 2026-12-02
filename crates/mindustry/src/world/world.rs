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
//! * `endMapLoad` does not resize `Groups`;
//! * `addDarkness` is fully ported.
//!
//! Buildings live in a world-owned arena (`Tile::build` is a [`BuildId`]);
//! placement mirrors `Tile.setBlock`/`preChanged`/`changeBuild`/`changed`,
//! including multiblock proxies and proximity. Power graphs live in a
//! world-owned arena and refer to buildings by id (see
//! [`world::blocks::power`](super::blocks::power)).

use std::collections::HashSet;
use std::sync::Arc;

use arc::math::Mathf;
use arc::math::geom::{Point2, Rect};

use crate::game::Team;
use crate::r#type::{Item, Liquid};
use crate::VARS_TILESIZE;

use super::blocks::power::PowerGraph;
use super::building::Building;
use super::edges::edges;
use super::modules::PowerModule;
use super::{Block, BuildId, Floor, Tile, Tiles};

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

    /// Buildings, indexed by [`BuildId`]; `None` slots are free.
    pub(crate) buildings: Vec<Option<Building>>,
    pub(crate) free_buildings: Vec<usize>,
    /// Item catalog used when creating `ItemModule`s.
    pub(crate) item_catalog: Arc<Vec<Arc<Item>>>,
    /// Liquid catalog used when creating `LiquidModule`s.
    pub(crate) liquid_catalog: Arc<Vec<Arc<Liquid>>>,
    /// Power graph arena.
    pub(crate) graphs: Vec<PowerGraph>,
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
            buildings: Vec::new(),
            free_buildings: Vec::new(),
            item_catalog: Arc::new(Vec::new()),
            liquid_catalog: Arc::new(Vec::new()),
            graphs: Vec::new(),
        }
    }

    /// Installs the item/liquid catalogs used to create building modules.
    pub fn set_catalogs(
        &mut self,
        items: Arc<Vec<Arc<Item>>>,
        liquids: Arc<Vec<Arc<Liquid>>>,
    ) {
        self.item_catalog = items;
        self.liquid_catalog = liquids;
    }

    pub fn item_catalog(&self) -> &Arc<Vec<Arc<Item>>> {
        &self.item_catalog
    }

    pub fn liquid_catalog(&self) -> &Arc<Vec<Arc<Liquid>>> {
        &self.liquid_catalog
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
        match self.tile(x, y) {
            Some(t) => {
                t.solid()
                    || t.build
                        .and_then(|id| self.building(id))
                        .map(|b| b.check_solid())
                        .unwrap_or(false)
            }
            None => true,
        }
    }

    /// `Tile.team()` — the building's team, or `Team.derelict`.
    pub fn tile_team(&self, x: i32, y: i32) -> Arc<Team> {
        self.build(x, y)
            .map(|b| b.team.team.clone())
            .unwrap_or_else(|| crate::game::team(0).clone())
    }

    /// `Tile.isCenter()`.
    pub fn is_center(&self, x: i32, y: i32) -> bool {
        match self.build(x, y) {
            Some(b) => b.tile_x as i32 == x && b.tile_y as i32 == y,
            None => true,
        }
    }

    /// `Tile.centerX()`/`Tile.centerY()`.
    pub fn center_tile(&self, x: i32, y: i32) -> (i32, i32) {
        self.build(x, y)
            .map(|b| (b.tile_x as i32, b.tile_y as i32))
            .unwrap_or((x, y))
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

    /// The building id on a tile (Java `World.build(int, int)`).
    pub fn build_id(&self, x: i32, y: i32) -> Option<BuildId> {
        self.tile(x, y).and_then(|t| t.build)
    }

    /// `World.build(int pos)`.
    pub fn build_id_pos(&self, pos: i32) -> Option<BuildId> {
        self.tile_pos(pos).and_then(|t| t.build)
    }

    /// `World.tileBuilding(int, int)`.
    pub fn tile_building(&self, x: i32, y: i32) -> Option<&Tile> {
        self.tile(x, y)
    }

    /// `World.buildWorld(float, float)`.
    pub fn build_world(&self, x: f32, y: f32) -> Option<BuildId> {
        self.build_id(Mathf::round(x / VARS_TILESIZE), Mathf::round(y / VARS_TILESIZE))
    }

    // --- buildings --------------------------------------------------------

    /// Resolves a [`BuildId`] to its building (`Groups.build` lookup).
    pub fn building(&self, id: BuildId) -> Option<&Building> {
        self.buildings.get(id as usize).and_then(|b| b.as_ref())
    }

    /// Mutable [`World::building`].
    pub fn building_mut(&mut self, id: BuildId) -> Option<&mut Building> {
        self.buildings.get_mut(id as usize).and_then(|b| b.as_mut())
    }

    /// `world.build(int, int)`.
    pub fn build(&self, x: i32, y: i32) -> Option<&Building> {
        self.build_id(x, y).and_then(|id| self.building(id))
    }

    /// Mutable [`World::build`].
    pub fn build_mut(&mut self, x: i32, y: i32) -> Option<&mut Building> {
        let id = self.build_id(x, y)?;
        self.building_mut(id)
    }

    /// `world.build(int pos)`.
    pub fn build_pos(&self, pos: i32) -> Option<&Building> {
        self.build_id_pos(pos).and_then(|id| self.building(id))
    }

    /// All live buildings, in arena order.
    pub fn each_building(&self) -> impl Iterator<Item = &Building> {
        self.buildings.iter().filter_map(|b| b.as_ref())
    }

    /// Number of allocated building slots (including free ones).
    pub fn building_slots(&self) -> usize {
        self.buildings.len()
    }

    fn alloc_building_slot(&mut self) -> usize {
        if let Some(i) = self.free_buildings.pop() {
            i
        } else {
            self.buildings.push(None);
            self.buildings.len() - 1
        }
    }

    /// Creates a building at a tile and registers it (Java `Block.newBuilding()`
    /// + `Building.init`). Does not run proximity; [`World::set_block`] does.
    pub fn spawn_building(
        &mut self,
        x: i32,
        y: i32,
        block: Arc<Block>,
        team: Arc<Team>,
        rotation: i32,
    ) -> BuildId {
        let id = self.alloc_building_slot() as BuildId;
        let mut building = Building::create(
            id,
            block.clone(),
            team,
            x,
            y,
            rotation,
            self.item_catalog.clone(),
            self.liquid_catalog.clone(),
        );

        if block.has_power {
            let graph = self.new_power_graph();
            let mut power = PowerModule::new();
            power.graph = Some(graph);
            building.power = Some(power);
        }

        self.buildings[id as usize] = Some(building);

        if block.has_power {
            let graph = self.building(id).unwrap().power.as_ref().unwrap().graph.unwrap();
            self.power_add(graph, id);
            self.power_check_add(graph);
        }

        // `init(tile, team, block.update && !state.isEditor(), rotation)`.
        if block.update {
            crate::entities::comp::Entityc::add(self.building_mut(id).unwrap());
        }
        self.building_mut(id).unwrap().check_allow_update();

        id
    }

    /// Removes a building from the arena, proximity and power graph.
    pub fn remove_building(&mut self, id: BuildId) {
        if self.building(id).is_none() {
            return;
        }

        self.building_mut(id).unwrap().on_removed();
        self.remove_from_proximity(id);

        self.buildings[id as usize] = None;
        self.free_buildings.push(id as usize);
    }

    /// `BuildingComp.destroy()`: kills the building and clears its tile.
    pub fn destroy_building(&mut self, id: BuildId) {
        let Some((x, y, dead)) = self
            .building(id)
            .map(|b| (b.tile_x as i32, b.tile_y as i32, b.dead))
        else {
            return;
        };
        if !dead {
            self.building_mut(id).unwrap().killed();
        }
        self.set_air(x, y);
    }

    /// `BuildingComp.add()`/`remove()` via the entity trait.
    pub fn add_building_to_group(&mut self, id: BuildId) {
        if let Some(b) = self.building_mut(id) {
            crate::entities::comp::Entityc::add(b);
        }
    }

    /// `BuildingComp.remove()` via the entity trait.
    pub fn remove_building_from_group(&mut self, id: BuildId) {
        if let Some(b) = self.building_mut(id) {
            crate::entities::comp::Entityc::remove(b);
        }
    }

    /// `BuildingComp.nearby(int dx, int dy)`.
    pub fn build_nearby(&self, id: BuildId, dx: i32, dy: i32) -> Option<BuildId> {
        let b = self.building(id)?;
        self.build_id(b.tile_x as i32 + dx, b.tile_y as i32 + dy)
    }

    /// `BuildingComp.front()`/`back()`/`left()`/`right()`.
    pub fn build_side(&self, id: BuildId, rotation_offset: i32) -> Option<BuildId> {
        let b = self.building(id)?;
        let trns = b.block.size / 2 + 1;
        let d = arc::math::geom::d4(Mathf::mod_i(b.rotation + rotation_offset, 4));
        self.build_nearby(id, d.x * trns, d.y * trns)
    }

    // --- proximity --------------------------------------------------------

    /// Buildings sharing an edge with `id` (same team), including duplicates
    /// removed, in `Edges` order.
    pub(crate) fn edge_buildings(&self, id: BuildId) -> Vec<BuildId> {
        let Some(b) = self.building(id) else {
            return Vec::new();
        };
        let (tx, ty) = (b.tile_x as i32, b.tile_y as i32);
        let team = b.team.team.id;
        let mut set = HashSet::new();
        let mut out = Vec::new();
        for p in edges(b.block.size) {
            if let Some(other) = self.build(tx + p.x, ty + p.y) {
                if other.team.team.id == team && set.insert(other.id) {
                    out.push(other.id);
                }
            }
        }
        out
    }

    /// `BuildingComp.updateProximity()`.
    pub fn update_proximity(&mut self, id: BuildId) {
        let nearby = self.edge_buildings(id);

        for &other in &nearby {
            if let Some(o) = self.building_mut(other) {
                if !o.proximity.contains(&id) {
                    o.proximity.push(id);
                }
            }
        }

        if let Some(b) = self.building_mut(id) {
            b.proximity.clear();
            b.proximity.extend_from_slice(&nearby);
            b.on_proximity_added();
            b.on_proximity_update();
        }

        for &other in &nearby {
            if let Some(o) = self.building_mut(other) {
                o.on_proximity_update();
            }
            self.building_on_proximity_update(other);
        }

        self.building_on_proximity_update(id);
        self.update_power_graph_connections(id);
    }

    /// `BuildingComp.updatePowerGraph()`.
    pub fn update_power_graph_connections(&mut self, id: BuildId) {
        let Some(graph) = self.power_graph_of(id) else {
            return;
        };
        for other in self.power_get_connections(id) {
            if let Some(other_graph) = self.power_graph_of(other) {
                self.power_add_graph(other_graph, graph);
            }
        }
    }

    /// `BuildingComp.removeFromProximity()`.
    pub fn remove_from_proximity(&mut self, id: BuildId) {
        // `onProximityRemoved()` calls `powerGraphRemoved()` when powered.
        if self.building(id).map(|b| b.power.is_some()).unwrap_or(false) {
            self.power_graph_removed(id);
        }
        self.building_mut(id).unwrap().on_proximity_removed();
        let nearby = self.edge_buildings(id);

        for &other in &nearby {
            if let Some(o) = self.building_mut(other) {
                o.proximity.retain(|&p| p != id);
                o.on_proximity_update();
            }
        }

        if let Some(b) = self.building_mut(id) {
            b.proximity.clear();
        }
    }

    /// `BuildingComp.powerGraphRemoved()`.
    pub fn power_graph_removed(&mut self, id: BuildId) {
        let involved = {
            let Some(b) = self.building(id) else {
                return;
            };
            let Some(power) = &b.power else {
                return;
            };
            power.links.clone()
        };
        let pos = self.building(id).unwrap().tile_pos();

        self.power_remove(id);

        for link in involved {
            if let Some(other_id) = self.build_id_pos(link) {
                if let Some(power) =
                    self.building_mut(other_id).and_then(|b| b.power.as_mut())
                {
                    power.links.retain(|&l| l != pos);
                }
            }
        }
        if let Some(b) = self.building_mut(id) {
            if let Some(p) = &mut b.power {
                p.links.clear();
            }
        }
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
        let ids: Vec<BuildId> = self.tiles.iter().filter_map(|t| t.build).collect();
        let mut seen = HashSet::new();
        for id in ids {
            if seen.insert(id) {
                self.remove_building(id);
            }
        }
        for tile in self.tiles.iter_mut() {
            tile.build = None;
        }
        self.buildings.clear();
        self.free_buildings.clear();
        self.graphs.clear();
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
    /// TODO(groups/legacy): legacy block removal, `Groups.resize` and the
    /// `WorldLoad*Event`s happen here in Java.
    pub fn end_map_load(&mut self) {
        let ids: Vec<BuildId> = self.tiles.iter().filter_map(|t| t.build).collect();
        let mut seen = HashSet::new();
        for id in ids {
            if seen.insert(id) {
                self.update_proximity(id);
            }
        }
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

    /// Mirrors `Tile.setBlock(Block, Team, int)` (including
    /// `preChanged`/`changeBuild`/`changed`). The building team-assignment is
    /// included; `Block.forceTeam` is not ported.
    pub fn set_block(&mut self, x: i32, y: i32, block: Arc<Block>, team: Arc<Team>, rotation: i32) {
        if !self.tiles.in_bounds(x, y) {
            return;
        }
        let rotation = Mathf::mod_i(rotation, 4);

        // Static blocks recache in Java (renderer); headless no-op.

        self.tiles.getn_mut(x, y).changing = true;

        self.pre_changed(x, y);

        self.tiles.getn_mut(x, y).set_block_arc(block.clone());

        self.change_build(x, y, block.clone(), team, rotation);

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
                            self.set_block(worldx, worldy, air, crate::game::team(0).clone(), 0);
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

        self.changed(x, y);
        self.tiles.getn_mut(x, y).changing = false;
        block.block_changed(self.tiles.getn(x, y));
        if let Some(id) = self.tiles.getn(x, y).build {
            self.building_placed(id);
        }
    }

    /// `Tile.preChanged()` — removes the old building's proximity/power state
    /// and clears multiblock proxies.
    fn pre_changed(&mut self, x: i32, y: i32) {
        let Some(id) = self.tiles.getn(x, y).build else {
            return;
        };

        // Only the center building gets `onRemoved`/proximity removal.
        self.building_mut(id).unwrap().on_removed();
        self.remove_from_proximity(id);

        let (is_multiblock, size) = {
            let b = self.building(id).unwrap();
            (b.block.is_multiblock(), b.block.size)
        };

        if is_multiblock {
            let (cx, cy) = {
                let b = self.building(id).unwrap();
                (b.tile_x as i32, b.tile_y as i32)
            };
            let offset = -(size - 1) / 2;
            for dx in 0..size {
                for dy in 0..size {
                    let ox = cx + dx + offset;
                    let oy = cy + dy + offset;
                    if ox == x && oy == y {
                        continue;
                    }
                    if let Some(other) = self.tiles.get_mut(ox, oy) {
                        // `other.firePreChanged()` and `fireChanged()` are
                        // event no-ops here.
                        other.build = None;
                        other.update_block_reference(self.air.block.clone());
                    }
                }
            }
        }
    }

    /// `Tile.changeBuild(Team, Prov, int)`.
    fn change_build(
        &mut self,
        x: i32,
        y: i32,
        block: Arc<Block>,
        team: Arc<Team>,
        rotation: i32,
    ) {
        if let Some(old) = self.tiles.getn(x, y).build {
            let size = self.building(old).map(|b| b.block.size).unwrap_or(1);
            self.free_building(old);
            self.tiles.getn_mut(x, y).build = None;

            // Update edge entities' proximity, since a multiblock was removed.
            let mut set = HashSet::new();
            for p in edges(size) {
                if let Some(other) = self.build(x + p.x, y + p.y) {
                    set.insert(other.id);
                }
            }
            for other in set {
                self.update_proximity(other);
            }
        }

        if block.has_building() {
            let id = self.spawn_building(x, y, block, team, rotation);
            self.tiles.getn_mut(x, y).build = Some(id);
        }
    }

    /// Frees a building slot without running proximity/power teardown (already
    /// done by [`World::pre_changed`]); mirrors the entity part of
    /// `BuildingComp.remove()`.
    fn free_building(&mut self, id: BuildId) {
        if let Some(b) = self.building_mut(id) {
            crate::entities::comp::Entityc::remove(b);
        }
        if (id as usize) < self.buildings.len() {
            self.buildings[id as usize] = None;
            self.free_buildings.push(id as usize);
        }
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

    /// `Tile.changed()` including the `TileChangeEvent` counter.
    fn changed(&mut self, x: i32, y: i32) {
        if !self.generating {
            if let Some(id) = self.tiles.getn(x, y).build {
                self.update_proximity(id);
            } else {
                let mut ids = Vec::new();
                for p in arc::math::geom::D4 {
                    if let Some(other) = self.build(x + p.x, y + p.y) {
                        if !self.tiles.getn(other.tile_x as i32, other.tile_y as i32).changing {
                            ids.push(other.id);
                        }
                    }
                }
                for id in ids {
                    self.building_mut(id).unwrap().on_proximity_update();
                }
            }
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
    use crate::entities::comp::{Entityc, Healthc};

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

    fn build_world() -> World {
        use crate::content::items::Items;
        use crate::content::liquids::Liquids;
        use crate::content::status_effects::StatusEffects;
        use crate::ctype::ContentLoader;

        let mut loader = ContentLoader::new();
        let items = Items::load(&mut loader);
        let status = StatusEffects::load(&mut loader);
        let liquids = Liquids::load(&mut loader, &status);

        let mut w = world(8, 8);
        w.set_catalogs(
            Arc::new(vec![items.copper.clone(), items.lead.clone()]),
            Arc::new(vec![liquids.water.clone()]),
        );
        w
    }

    fn updatable(name: &str) -> Arc<Block> {
        let mut b = Block::new(name);
        b.update = true;
        b.has_items = true;
        b.item_capacity = 5;
        b.init_block();
        Arc::new(b)
    }

    #[test]
    fn placement_creates_building() {
        let mut w = build_world();
        let team = crate::game::team(2).clone();
        w.set_block(3, 4, updatable("machine"), team.clone(), 3);

        let id = w.build_id(3, 4).unwrap();
        let b = w.building(id).unwrap();
        assert_eq!(b.block.name, "machine");
        assert_eq!(b.team.team.id, 2);
        assert_eq!(b.rotation, 3);
        assert_eq!(b.health.health, 40.0);
        assert_eq!(b.health.max_health, 40.0);
        assert!(b.items.is_some());
        assert_eq!(b.tile_x, 3);
        assert_eq!(b.tile_y, 4);
        assert!(b.is_added());
        assert!(b.enabled);

        assert!(w.is_center(3, 4));
        assert_eq!(w.center_tile(3, 4), (3, 4));
        assert_eq!(w.tile_team(3, 4).id, 2);
        assert_eq!(w.build(3, 4).unwrap().id, id);
        assert_eq!(w.build_pos(Point2::pack(3, 4)).unwrap().id, id);
        assert_eq!(w.build_world(24.0, 32.0), Some(id));
        assert_eq!(w.each_building().count(), 1);
    }

    #[test]
    fn multiblock_proxies_share_building() {
        let mut w = build_world();
        let team = crate::game::team(2).clone();
        let mut big = Block::new("big");
        big.size = 3;
        big.update = true;
        big.init_block();
        w.set_block(4, 4, Arc::new(big), team, 0);

        let id = w.build_id(4, 4).unwrap();
        for x in 3..=5 {
            for y in 3..=5 {
                assert_eq!(w.build_id(x, y), Some(id));
            }
        }
        // Only the center tile reports itself as center.
        assert!(w.is_center(4, 4));
        assert!(!w.is_center(3, 3));
        assert_eq!(w.center_tile(3, 3), (4, 4));
        assert_eq!(w.each_building().count(), 1);
    }

    #[test]
    fn proximity_tracks_adjacent_same_team_buildings() {
        let mut w = build_world();
        let team = crate::game::team(2).clone();
        w.set_block(1, 1, updatable("a"), team.clone(), 0);
        w.set_block(2, 1, updatable("b"), team.clone(), 0);
        w.set_block(4, 4, updatable("c"), crate::game::team(3).clone(), 0);

        let a = w.build_id(1, 1).unwrap();
        let b = w.build_id(2, 1).unwrap();
        let c = w.build_id(4, 4).unwrap();

        assert_eq!(w.building(a).unwrap().proximity, vec![b]);
        assert_eq!(w.building(b).unwrap().proximity, vec![a]);
        // Different team: never in proximity.
        assert!(w.building(c).unwrap().proximity.is_empty());

        // Replacing `b` with air removes it from `a`'s proximity.
        w.set_block(2, 1, w.air().block.clone(), team, 0);
        assert!(w.building(b).is_none());
        assert!(w.building(a).unwrap().proximity.is_empty());
        assert_eq!(w.tile(2, 1).unwrap().build, None);
    }

    #[test]
    fn destroying_a_building_clears_the_tile() {
        let mut w = build_world();
        let team = crate::game::team(2).clone();
        w.set_block(1, 1, updatable("machine"), team, 0);
        let id = w.build_id(1, 1).unwrap();

        w.building_mut(id).unwrap().damage(100.0);
        assert!(w.building(id).unwrap().dead);

        w.destroy_building(id);
        assert!(w.building(id).is_none());
        assert!(w.tile(1, 1).unwrap().block().is_air());
        assert_eq!(w.build_id(1, 1), None);
    }

    #[test]
    fn solid_includes_building_check_solid() {
        let mut w = build_world();
        let team = crate::game::team(2).clone();
        w.set_block(1, 1, updatable("machine"), team, 0);
        // Base `checkSolid()` is false, so the building is not solid.
        assert!(!w.solid(1, 1));

        let mut wall = Block::new("wall");
        wall.solid = true;
        w.set_block(2, 2, Arc::new(wall), crate::game::team(2).clone(), 0);
        assert!(w.solid(2, 2));
    }
}