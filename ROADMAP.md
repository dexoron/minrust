# Roadmap

Bottom-up port of Mindustry to Rust. Each phase depends on the previous one.

Legend: `[ ]` todo · `[~]` in progress · `[x]` done

## Phase 0 — Foundation (`arc` crate)
- [x] `arc.math`: `Mathf`, `Angles`, `Rand`, `Interp`, `Scaled`, `WindowedMean`
- [x] `arc.math.geom`: `Vec2`, `Rect`, `Geometry.overlap`, `QuadTree`
      (more: `Vec3`, `Mat`, shapes)
- [x] `arc.struct`: `Seq`, `ObjectMap`, `ObjectSet`, `IntMap`, `IntSet`, `Bits`
      (more: `GridBits`, primitive arrays `IntSeq`/`FloatSeq`/...)
- [x] `arc.util`: `Time`, `Interval`, `ArcRuntimeException`
      (more: `Timer`, pooling, logging)
- [ ] `arc` ECS base: `EntityComponent`, `Entityc`, component lifecycle
- [ ] `arc` IO: `Reads`/`Writes` streams, `TypeIO`

## Phase 1 — Content type system (`mindustry.ctype`, `mindustry.type`)
- [x] `ctype::ContentType`
- [x] `ctype::Content`, `MappableContent`, `UnlockableContent` (as traits) + `ContentBase`
- [x] Content registry/loader (`ContentLoader`, analogue of `Vars.content`)
- [~] `type`: `Item`, `Liquid`, `ItemStack`, `LiquidStack`, `Category`,
      `StatusEffect` (+ `StatusEntry`, transition handlers), partial `UnitType`;
      `Block`, full `UnitType`, `BulletType` still todo- [x] Content instances: `content::Items` (22 items), `content::Liquids` (11 liquids),
      `content::StatusEffects` (23 effects) registered via `ContentLoader`;
      `Liquid.effect` wired; `Effect`/`Fx`/`CellLiquid` pending

## Phase 2 — World
- [ ] `world::Tile`, `world::Tiles`, `world::World`, `world::Block`
- [ ] Blocks: distribution, production, power, defense, storage, logic, ...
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
- [ ] `io`: save/load types, versions
- [ ] `net`: packets, client/server

## Phase 6 — Assets & rendering
- [ ] Asset loading (`AssetManager` analogue)
- [ ] Rendering layer (headless → GPU)
- [ ] UI

## Phase 7 — Replacement assets & content
- [ ] Replace temporary Mindustry assets with original ones
