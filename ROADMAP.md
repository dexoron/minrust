# Roadmap

Bottom-up port of Mindustry to Rust. Each phase depends on the previous one.

Legend: `[ ]` todo · `[~]` in progress · `[x]` done

## Phase 0 — Foundation (`arc` crate) — **DONE**
- [x] `arc.math`: `Mathf`, `Angles`, `Rand`, `Interp`, `Scaled`, `WindowedMean`
- [x] `arc.math.geom`: `Vec2`, `Rect`, `Point2`, `Geometry` (`overlap`, `d4/d8`,
      `circle`), `QuadTree`
      (more: `Vec3`, `Mat`, shapes)
- [x] `arc.struct`: `Seq`, `ObjectMap`, `ObjectSet`, `IntMap`, `IntSet`, `Bits`
      (more: `GridBits`, primitive arrays `IntSeq`/`FloatSeq`/...)
- [x] `arc.util`: `Time`, `Interval`, `ArcRuntimeException`, `pooling`
      (`Pool`/`Poolable`/`Pools`) (more: `Timer`, logging)
- [x] `arc` ECS base: `Entityc` lifecycle (`add`/`remove` guards, `afterRead`/
      `afterSync` hooks), `EntityGroup`, `EntityComp`, id allocation
- [x] `arc` IO: `Reads`/`Writes` (big-endian, Java `DataInput`/`DataOutput`
      semantics) + `mindustry::io::TypeIO` object protocol

## Phase 1 — Content type system (`mindustry.ctype`, `mindustry.type`) — **DONE**
- [x] `ctype::ContentType`
- [x] `ctype::Content`, `MappableContent`, `UnlockableContent` (as traits) + `ContentBase`
- [x] Content registry/loader (`ContentLoader`, analogue of `Vars.content`)
- [x] `type`: `Item`, `Liquid` (+ `CellLiquid`), `ItemStack`, `LiquidStack`,
      `Category`, `StatusEffect` (+ `StatusEntry`, transition handlers),
      `UnitType` (full simulation fields), `BulletType` (simulation subset)
- [x] `world::Block` + `world::Floor` (content data; drawing/networks TODO)
- [x] `entities::Effect` + `content::Fx` (headless no-ops; renderers TODO)
- [x] Content instances: `content::Items` (22), `content::Liquids` (11,
      neoplasm is a `CellLiquid` spreading into water), `content::StatusEffects`
      (23), all registered via `ContentLoader`
- [x] `Liquid.effect`/`particle_effect`/`vapor_effect`/`can_stay_on`/`react` wired

## Phase 2 — World
- [x] `world::Tile`, `world::Tiles`, `world::World` (tiles, floor/overlay data,
      block placement incl. multiblock proxies, `preChanged`/`changeBuild`,
      building arena, proximity, darkness, raycasts, map load/resize,
      `Blocks.air`) — rendering/indexer/events are TODO
- [x] `world::Block` + `world::Floor` (data + `init_block` defaults)
- [~] `world::Building` (create/remove, health/team/rotation, modules,
      proximity, base handlers; sleeping/UI/payloads/logic pending)
- [~] `world::Edges` (edges + inside edges + facing edge; pixel polygons for
      the renderer pending)
- [~] `world::blocks::power::PowerGraph` (producers/consumers/batteries,
      distribution, merging/reflow; updater entity pending)
- [~] Blocks: distribution (`Conveyor`, `Router`, `Junction`, `Sorter`,
      `OverflowGate`), ... porting in progress
- [x] `world::consumers`: `Consume` base + power/items/item-filter/liquid(s)
- [x] `world::DirectionalItemBuffer` / `world::ItemBuffer`
- [~] `world.modules`: `BlockModule`, `ItemModule` (counts, stack helpers,
      flow statistics) done; `LiquidModule`/`PowerModule`/... pending

## Phase 3 — Entities (Arc ECS mirror)
- [x] Base `Entityc` trait, `EntityComp`, `EntityGroup` (+ `next_id`/`check_next_id`)
- [x] Components: `PosComp`/`Posc`, `HealthComp`/`Healthc`, `RotComp`/`Rotc`,
      `VelComp`/`Velc`, `TeamComp`/`Teamc`, `TimerComp`/`Timerc`,
      `TimedComp`/`Timedc`, `TimedKillComp`/`TimedKillc`, `DamageComp`/`Damagec`,
      `StatusComp`/`Statusc` (apply/stack/transitions/update, dynamic effects),
      `ItemsComp`/`Itemsc`, `OwnerComp`/`Ownerc`, `HitboxComp`/`Hitboxc`,
      `PhysicsComp`/`Physicsc`
- [x] `entities::EntityCollisions`: tile sweep (`move`/`moveDelta`/`overlapsTile`)
      and swept-AABB `collide`; `Velc::move` consults `solidity()`
- [x] `arc.math.geom`: `Rect`, `Geometry.overlap`, `QuadTree`
- [x] `EntityGroup`: spatial quad tree (`new_spatial`/`add_spatial`/
      `update_physics`/`query_tree`) + `EntityCollisions::collide_group`
- [x] First real entity: `entities::Unit` (type defaults, update order, all
      ported components wired) + `entities::Groups` (`unit` spatial, `all`)
- [x] Second entity: `entities::Bullet` + `entities::BulletType` (movement,
      lifetime, pierce/sticky, `hitEntity` armor/lifesteal/knockback)
- [x] Cross-group collision: `EntityCollisions::collide_with_group` (bullets vs
      other teams' unit trees)
- [x] `game::Team` + `TeamRegistry` (256 teams, deterministic placeholders,
      palettes) and global `teams()`/`team(id)` accessors
- [ ] Remaining components (`entities::comp`, 49 total): `Unitc`,
      `Weaponsc`, `Shieldc`, `Builderc`, `Minerc`, ...
- [ ] Remaining entities: `Building`, `Puddle`, `Fire`, ...
- [ ] Entity groups: `build`, `player`, ... and per-team `TeamData` trees
- [ ] Bullet tile raycast / splash / frags / effects (`BulletType` visuals)
- [ ] Entity IO (`read`/`write`)

## Phase 4 — Game logic
- [ ] `game`: `Team`, `Rules`, `GameState`, `WaveSpawner`
- [ ] `type`: weapons, abilities, unit controllers
- [ ] `maps`: generators, planet/map logic

## Phase 5 — Serialization & networking
- [~] `io`: `TypeIO` object protocol (null/int/long/float/double/string/content/
      bool/byte[]/bool[]/int[]/object[]/Vec2/Team/Unit); `Point2`/`TechNode`/
      `Building`/`LAccess`/`UnitCommand` tags reserved
- [ ] `io`: `SaveIO`, `SaveVersion`, versions, `MapIO`, `JsonIO`
- [ ] `net`: packets, client/server

## Phase 6 — Assets & rendering
- [ ] Asset loading (`AssetManager` analogue)
- [ ] Rendering layer (headless → GPU)
- [ ] UI

## Phase 7 — Replacement assets & content
- [ ] Replace temporary Mindustry assets with original ones
