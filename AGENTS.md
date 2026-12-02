# AGENTS.md

## What this repo is

A **bottom-up, behavior-preserving Rust port of Mindustry** (Java + Arc + libGDX),
not a rewrite. Java source is the spec: when in doubt, match upstream behavior
exactly rather than "improving" it. `README.md` and `ROADMAP.md` describe scope and
progress.

The two reference checkouts live **outside** the repo and are not tracked:
`../mindustry-ref` (Mindustry) and `../Arc` (framework). Re-clone them if missing.

## Commands

Rust was installed with rustup `--no-modify-path`; `~/.cargo/bin` is on PATH only
for login shells. If `cargo` is "not found", prefix:
`export PATH="$HOME/.cargo/bin:$PATH"`.

```sh
cargo build
cargo test
cargo test -p arc <filter>          # e.g. cargo test -p arc math::rand
cargo test -p mindustry <filter>    # e.g. cargo test -p mindustry game::team
```

No `rustfmt.toml`/`clippy.toml`/CI. `cargo fmt` and `cargo clippy` are available.

## Workspace / module mapping

- `crates/arc` — port of Arc core (`arc.math`, `arc.struct`, `arc.util`, ...).
  It is currently dependency-free (std only); keep it that way unless there's a
  strong reason.
- `crates/mindustry` — game core; depends only on `arc`.

Mirror the Java package path in the Rust module tree, and start each ported file
with `//! Mirrors <java.fqcn>` (this convention is used everywhere).

Keyword renames (do **not** "fix" these):
- `arc.struct` → `arc::structs`
- `mindustry.type` → `mindustry::r#type` (dir stays `type/`)
- `mindustry.game` → `mindustry::game` (normal)

Rust has no overloading: split Java overloads into distinct names, e.g.
`Mathf::clamp`/`clamp01`, `Vec2::set`/`set_xy`,
`Color::pack_rgba8888`/`Color::rgba8888`, `Liquid::init` → `Liquid::setup`.

## Porting rules that are easy to get wrong

- **Do not replace Arc math with std equivalents.** `Mathf` intentionally uses a
  sin lookup table and an approximated `atan2`; `Vec2::angle()` calls
  `Mathf::atan2(x, y)` in that unusual order. Preserve it.
- Java `long` overflow/shifts are wrapping/logical. `Rand` (xorshift128+) relies on
  this; use `wrapping_*` and `((x as u64) >> n)`.
- Tile coords use `VARS_TILESIZE = 8` and **`Mathf::round` (Java `Math.round`)**,
  e.g. `toTile(-20) == -2`, not `floor`.
- Keep `#[cfg(test)] mod tests` next to the code and test real behavior
  (the suite is the main correctness signal).
- When a dependency isn't ported yet, add a documented `TODO`/stub rather than
  silently changing behavior (existing stubs: `net.client()` treated as false,
  collision solidity, `Effect`/`Fx`, `CellLiquid.update`, `Statusc::status_floor`
  (no world yet), building sleeping/rendering/AI (see World / tiles)).

## ECS pattern (critical)

Arc merges `@Component` classes into flat entity classes via an annotation
processor. The Rust mirror is:

- component **interfaces** (`Posc`, `Healthc`, `Velc`, `Teamc`, ...) are traits and
  hold the component **logic as provided methods**;
- component **data** is a plain struct (`PosComp`, `HealthComp`, ...) with public
  fields;
- an entity struct implements the traits by exposing field accessors only;
- cross-component logic (e.g. `HealthComp::kill()` calling `remove()`) lives in the
  trait via `Entityc` supertraits, not in the component struct.

Component trait names end in `c` (Java's generated interfaces). Use
`EntityGroup<T>` for id-based storage; `EntityGroup::add` calls `entity.add()`.
Entity ids come from `EntityGroup::next_id()`.

Pitfall: an inherent method with the same name as a trait method (e.g. an inherent
`init`) can lose to the trait method in method resolution. Use distinct names
(`Liquid::setup`) or qualify the call. Java `update()` overrides are split the same
way (`update_timed`, `update_items`, `update_statuses`).

Java code that passes `self` *and* a `&mut` element of a `Seq` field (transition
handlers, status updates) does not translate directly: take the element out with
`Seq::remove`, call through the reborrowed `self`, then `insert` it back at the same
index so multiplier accumulation order is preserved.

`StatusEntry.effect` is `Option<Arc<StatusEffect>>` (Java's nullable field). The
`StatusEffects.none/boss/dynamic` statics are passed in explicitly as
`StatusRefs`; never hardcode their content ids.

`Unit` composes the ported component structs and implements their traits. Watch
out for duplicate method names across supertraits (`Healthc::damage` vs
`StatusUnit::damage`): qualify with `<Trait>::method(self, ...)` inside impls.
`EntityComp` is data-only — use `Entityc::add/remove` on the entity, not on the
struct. `EntityGroup::remove_by_id` does not clear the entity's `added` flag
(Java behaves the same); call `Entityc::remove` for that.

`EntityGroup` can be spatial (`EntityGroup::new_spatial(bounds)`). Java's tree
stores live `Hitboxc` references; this port stores `RectObject { rect, id }`
proxies because the group owns its entities, so resolve candidates with
`get_by_id` / `query_tree` + `index_of_id`. Use `pair_mut(a, b)` when both sides
of a collision need `&mut`.

`Hitboxc::collision` takes `&mut dyn Hitboxc` (Java's `instanceof`), and the
optional hooks `healthc_mut` / `collision_team` / `is_unit` /
`collision_check_target` stand in for `instanceof Healthc/Teamc/Unit`. `impulse`
is named `hit_impulse` to avoid clashing with `Physicsc::impulse`.

## Content system

- Registration is **explicit**: `ContentLoader::handle_content(arc.clone())`; there
  is no global `Vars.content`. Content is shared as `Arc<dyn Content>` and kept
  `Send + Sync` via `ContentBase`/atomics/`Mutex`.
- Mutable state that Java fills during `init()` is either behind `Mutex`
  (`StatusEffect` affinities/transitions) or applied by an inherent `&mut self`
  method **before** wrapping in `Arc` (`Liquid::setup`, `UnitType::setup`), because the
  `Content::init(&self)` trait method cannot mutate.
- **Content load order == ids** (save/network stable). Never reorder the bodies of
  `content::Items::load`, `Liquids::load`, `StatusEffects::load`,
  `Blocks::load`.
- Global registries mirror Java statics via `LazyLock`: `game::teams()`,
  `game::team(id)` (`Team.get` wraps the id through `u8`, like `(byte)id`).
- `Mathf`'s global RNG is a `thread_local`; use `Mathf::rand_do(|r| ...)` and the
  `Mathf::random*` helpers.

## World / tiles

- **No `Vars.world`**: `Tile` stores the tile state and pure queries; any method
  that reaches into neighbors/buildings (`setBlock`, `getLinkedTiles`, `nearby`,
  darkness, raycasts) lives on `world::World` (Java `mindustry.core.World`, kept
  under `world`). Call `world.set_block(x, y, block, team, rotation)` instead of
  `tile.setBlock(...)`.
- `Tiles::new(width, height, air)` / `World::new(width, height, air)` take the
  air floor explicitly (no global `Blocks.air`). `content::Blocks::load`
  registers `air` **first** so `Block::is_air()` (`id == 0`) matches Java.
- `Floor.block` is `Arc<Block>` and is shared with the tiles that use it (Java
  `Floor extends Block`). Configure the block before `Arc`-ing, or use
  `Floor::from_block`/`Floor::block_mut`.
- `Block::init_block(&mut self)` mirrors the size-dependent part of Java
  `init()`/`afterPatch()` (`offset`, `sizeOffset`, default `health`); call it
  after configuring a block, before sharing it.
- Buildings live in a world-owned arena and `Tile.build` is an
  `Option<BuildId>` (`u32` index), not a reference. `World::building`/`build`
  resolve it; never index the arena directly. Placement mirrors
  `Tile.setBlock`/`preChanged`/`changeBuild`/`changed`, including multiblock
  proxies and proximity. `Building` implements the component traits
  (`Posc`/`Teamc`/`Healthc`/`Timerc`) and keeps `BuildingComp` logic as inherent
  methods; world-touching operations (`update_proximity`, `destroy_building`,
  `power_*`) are `impl World` in the same crate. `Tile::solid/team/is_center`
  cannot resolve a building without the arena, so use `World::solid`,
  `World::tile_team`, `World::is_center`.
- Consumers are `Arc<dyn Consume>` stored on `Block`. `Block::init_block()` calls
  `init_consumers()`, which fills `optional_consumers`/`non_optional_consumers`/
  `update_consumers`, applies each consumer, and refreshes `cons_power`. Add
  consumers **before** `init_block()`; re-run `init_consumers()` if added later.
  `World::update_buildings()` calls `Building::update_building()` (consumption +
  timers) before the per-block `updateTile` equivalent, mirroring
  `BuildingComp.update()`.
- `content::Blocks::load(loader, &items, &liquids)` registers `air` first and
  then the ported blocks in Java declaration order. Items/status/liquids must be
  loaded **before** blocks (content ids are per-type, so this does not affect
  block ids). New blocks go into the correct Java position; never append them
  at the end. `Blocks::get(name)` looks a block up in the registry.
- Per-block building state lives in `world::blocks::data::BuildData`; Java
  virtual overrides are dispatched in `world/blocks/dispatch.rs`
  (`building_accept_item`, `building_handle_item`, `building_remove_stack`,
  `building_accept_liquid`, `building_handle_liquid`,
  `building_liquid_destination`, `building_on_proximity_update`,
  `building_placed`, and the `update_buildings` loop). Do not call
  `Building::accept_item` directly when the block may override it.
- `Building::should_consume()` / `consume_trigger_valid()` dispatch on
  `BuildData` in `building.rs` because they only need the building's own state.
- Block families live in `world/blocks/{distribution,production,power,storage,
  liquid,defense,sandbox}`. Constructors (`conveyor`, `generic_crafter`,
  `power_node`, ...) return a configured `Block`; registration configures
  health/capacity/consumers and calls `init_block`.
- Timer slots: `Block::init_block` assigns `timer_dump = timers; timers += 1`.
  A block that needs a second interval (conduit flow, reactor fuel) sets
  `timers = 1` **before** `init_block`, leaving slot 0 free and `timer_dump`
  in slot 1. Intervals are per-`Building` (`timer.timer`).
- Generators use `Building::production_efficiency` (default 1.0, ramped from 0
  by `updateTile`); `get_power_production()` returns
  `enabled ? power_production * production_efficiency : 0`, except sandbox
  `PowerSource` (`is_power_source`) which ignores the efficiency.
- Power nodes link through `PowerModule.links` (packed tile positions) and
  `World::node_autolink` runs from `building_placed`. `Floor.heat` is the only
  ported attribute (`Attribute.heat` stub); the full attribute map is TODO.
  Flags (`optional`/`booster`/`update`) live in `ConsumeBase`; `multiplier` is a
  `fn(&Building) -> f32` so consumers stay `Send + Sync`.
- Per-block building state (`Java` inner-class fields) lives in
  `world::blocks::data::BuildData`, created by `Block::data_factory`. Java virtual
  overrides (`acceptItem`, `handleItem`, `removeStack`, `updateTile`, ...) are
  dispatched by `World::building_accept_item`/`building_handle_item`/
  `building_remove_stack` and the `update_buildings()` loop
  (`world/blocks/dispatch.rs`). Do **not** call `Building::accept_item` directly
  from transfer/block code when the target block can override it.
- `World::update_buildings()` is the headless `Groups.build` update loop; it
  skips blocks with `update == false`.
- Item timestamps (`DirectionalItemBuffer`/`ItemBuffer`) use a packed
  `(item, time)` long; the exact `@Struct` bit layout is a documented
  save-format TODO.
- `PowerGraph`s also live in a world arena (`World::graphs`) and reference
  buildings by `BuildId`; `PowerModule.graph` is an `Option<u32>` graph index.
  The graph algorithms are `impl World` methods in `world::blocks::power::graph`.
  The `PowerGraphUpdater` entity is replaced by `World::update_power_graphs`.
- `Tile`/`Tiles`/`World` use `isize`-free `i16` tile coords, Java `Math.round`
  for `toTile`, and `Point2::pack` for packed positions.

## Assets / license

`assets/` is copied from Mindustry (GPL-3, ~62 MB, committed on purpose) and will
be replaced later; see `assets/NOTICE.md`. Do not regenerate or delete it.

## Git / publishing

Local branch is `main`; the GitHub repo is public and its default branch is
`master` (previously force-replaced with this port's history). After each work
block, commit and push to **both**:

```sh
git push origin main:master
git push origin main:main
```
