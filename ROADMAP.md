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

## Phase 2 — World — **DONE (simulation core)**
- [x] `world::Tile`, `world::Tiles`, `world::World` (tiles, floor/overlay data,
       block placement incl. multiblock proxies, `preChanged`/`changeBuild`,
       building arena, proximity, darkness, raycasts, map load/resize,
       `Blocks.air`) — renderer integration and world events remain TODO
- [x] `world::Block` + `world::Floor` (data + `init_block` defaults)
- [x] `world::Building` (create/remove/destroy, health/team/rotation, item /
      liquid / power modules, proximity, production efficiency, base handlers,
      `consume`, `canUnload`, placement hooks) — sleeping/UI/payloads/logic are
      TODO (not needed for headless simulation)
- [x] `world::Edges` (edges + inside edges + facing edge; pixel polygons for
      the renderer remain pending)
- [x] `world::blocks::power::PowerGraph` (producers/consumers/batteries,
      distribution, merging/reflow, battery charge/discharge, `transferPower`,
      headless `World::update_power_graphs` replacing the updater entity)
- [x] `world::consumers`: `Consume` base + power/items/item-filter/liquid(s)
- [x] `world::DirectionalItemBuffer` / `world::ItemBuffer`
- [x] `world.modules`: `BlockModule`, `ItemModule`, `LiquidModule`,
      `PowerModule`
- [x] Virtual dispatch for block overrides (`BuildData` + `dispatch.rs`):
      accept/handle/removeStack, accept/handle liquid, `getLiquidDestination`,
      proximity/placement hooks, per-block `updateTile`

### Ported block families
- [x] Distribution: `Conveyor`, `Router`, `Junction`, `Sorter`,
      `OverflowGate`, `Unloader`
- [x] Production: `GenericCrafter`, `Drill`, `Pump`, `SolidPump`
- [x] Power: `PowerGenerator`, `SolarGenerator`, `ThermalGenerator`,
      `ConsumeGenerator`, `NuclearReactor`, `ImpactReactor`, `Battery`,
      `PowerNode` (autolink/link/unlink), `PowerDiode`, `PowerSource`,
      `PowerVoid`
- [x] Storage: `StorageBlock`, `CoreBlock` (minimal), `Unloader`
- [x] Liquid: `LiquidBlock`, `Conduit`, `LiquidRouter`, `LiquidJunction`
- [x] Defense: `Wall`
- [x] Sandbox: `ItemSource`, `ItemVoid`, `LiquidSource`, `LiquidVoid`
      (plus `PowerSource`/`PowerVoid`)
- [x] `content::Blocks` registers `air` + the ported blocks in Java
      declaration order (`Blocks::load(loader, &items, &liquids)`)

### Block content backlog (not simulation-core; depends on Phase 3/4)
- [ ] Remaining distribution: item/liquid bridges, `Duct` family,
      `StackConveyor`/`StackRouter`, `MassDriver`
- [ ] Turrets (`Turret`/`ItemTurret`/`PowerTurret`/`LiquidTurret`, ...) —
      needs unit targeting + full ammo/bullet visuals
- [ ] Unit blocks (`UnitFactory`, `Reconstructor`, `UnitAssembler`, ...) —
      needs `UnitType` spawning
- [ ] Payload and logic blocks
- [ ] Remaining crafters/drills/heat blocks beyond the ported subset

## Phase 3 — Entities (Arc ECS mirror) — **DONE (headless simulation core)**
- [x] Base `Entityc` trait, `EntityComp`, `EntityGroup` (+ `next_id`/`check_next_id`)
- [x] Components: `PosComp`/`Posc`, `HealthComp`/`Healthc`, `RotComp`/`Rotc`,
      `VelComp`/`Velc`, `TeamComp`/`Teamc`, `TimerComp`/`Timerc`,
      `TimedComp`/`Timedc`, `TimedKillComp`/`TimedKillc`, `DamageComp`/`Damagec`,
      `StatusComp`/`Statusc` (apply/stack/transitions/update, dynamic effects),
      `ShieldComp`/`Shieldc` (damage absorption and shield fade),
      `Unitc` (shared elevation, targetability and unit-type queries),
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
- [x] Core shared component interfaces required by the headless entities:
      `Unitc`, `Shieldc`, status/health/damage/physics/timing/item/owner
      components. Controller, weapon, builder and miner components remain a
      Phase 4 gameplay backlog because their world/player systems do not exist.
- [x] Headless `Puddle` and timed `Fire` entities, plus typed groups and update
      lifecycle. Render integration, nearby-unit effects and block ignition
      remain TODO.
- [x] Entity groups for all currently ported entity kinds (`unit`, `bullet`,
      `puddle`, `fire`) with spatial unit/bullet indexing.
- [x] Bullet movement/collision/lifetime/pierce/sticky simulation and swept
      entity collision. Tile raycast, splash, frags and visual effects remain
      TODO until the corresponding world/effect systems are expanded.
- [x] Stable `TypeIO` entity-id/team protocol for the ported entities;
      complete object snapshots (`read`/`write`) remain part of Phase 5 save and
      network serialization.

## Phase 4 — Game logic — **DONE (headless simulation core)**
- [x] `game`: existing `Team` registry plus `Rules`, `GameState` clock/status,
      wave timing and deterministic `WaveSpawner` unit creation
- [x] `type`: headless `Weapon` firing, `Ability` update hook and
      `UnitController` update hook (`IdleController` default)
- [x] `maps`: `MapGenerator` interface and deterministic `EmptyGenerator`
      floor generation
- [x] Tests cover game clock/wave transitions, wave spawning, weapon bullet
      creation and map generation

### Phase 4 backlog outside the headless core
- [ ] Full campaign/sector/planet rules and objectives
- [ ] Concrete weapon families, targeting, abilities and AI controllers
- [ ] Procedural map generators, schematics and map file loading
- [ ] Full audiovisual and playable-frontend integration (prototype rendering
      and UI are covered by Phase 6)

## Phase 5 — Serialization & networking
- [~] `io`: `TypeIO` object protocol (null/int/long/float/double/string/content/
      bool/byte[]/bool[]/int[]/object[]/Vec2/Point2/Team/Unit); `TechNode`/
      `Building`/`LAccess`/`UnitCommand` tags reserved
- [~] `io`: versioned headless `SaveIO`/`SaveVersion` container, tile-level
      `MapIO` and dependency-free `JsonIO` values/parser
- [~] `net`: deterministic packet framing and incremental stream decoder;
      client/server transport and lifecycle remain TODO

## Phase 6 — Assets & rendering
- [x] Synchronous asset registry/loader for in-memory and rooted file assets
- [x] Headless rendering commands, `WorldRenderer`, CPU RGBA/PPM backend and
      camera/viewport support
- [x] Backend-neutral UI widget tree, commands and pointer hit-testing
- [~] Linux/X11 `minrust-demo` window with prototype HUD, buttons and a clock;
      map rendering, build selection, hover-cell feedback and delete mode;
      rotation control, real building update ticks and demo reset added; real frame
      presentation, robust input mapping and playable game loop remain TODO

## Phase 7 — Replacement assets & content
- [~] Document current reference asset provenance and replacement contract in
      `assets/REPLACEMENT_MANIFEST.md`; no replacement set is present yet
- [ ] Replace temporary Mindustry assets with an independently licensed set
