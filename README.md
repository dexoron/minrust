# minrust

A gradual, logic-preserving Rust port of [Mindustry](https://github.com/Anuken/Mindustry).

> **Status:** early work-in-progress, published at
> <https://github.com/dexoron/minrust>. Ported bottom-up; see `ROADMAP.md`.

## What this is

Mindustry is a Java game built on the [Arc](https://github.com/Anuken/Arc) framework
and libGDX (~186k lines of Java). This repository re-implements it in Rust
**bottom-up**, mirroring the original package/module structure so that each Java
file has an obvious Rust counterpart and behavior can be compared 1:1.

### Design decisions

1. **Headless core first.** We port the simulation/logic layers (math, ECS,
   content, world, game logic) as a pure Rust core. A backend-neutral prototype
   graphics/UI layer now exists, but the executable/window/GPU frontend is not
   implemented yet.
2. **Mirror Arc's component system manually.** Arc generates entity interfaces
   (`Posc`, `Healthc`, ...) from `@Component` classes via an annotation
   processor. Here, components become structs and the generated interfaces become
   traits, assembled by hand (and, later, by macros).
3. **Assets are GPL-3.** The repository currently reuses Mindustry's original
   assets under `assets/` (GPL-3, with attribution). They are meant to be
   replaced by original assets over time; see `assets/NOTICE.md`.

## Workspace layout

```
crates/
  arc/         Rust port of the Arc framework core (arc.math, arc.struct, arc.util, ...)
  mindustry/   Rust port of the Mindustry game core (ctype, content, world, ...)
assets/        temporary game assets (from Mindustry, GPL-3) — to be replaced
```

### Naming notes

* `arc.struct` → `arc::structs` (`struct` is a Rust keyword).
* `mindustry.type` → `mindustry::r#type` (`type` is a Rust keyword); the
  directory is still named `type/`.
* Java overloads that differ only by arity/type get distinct names in Rust
  (e.g. `Mathf.clamp`/`clamp01`, `Vec2.set`/`set_xy`,
  `Color::pack_rgba8888`/`Color::rgba8888`).

### Content system notes

* Mindustry's `Content`/`MappableContent`/`UnlockableContent` classes become
  Rust traits; their mutable fields (`id`, `removed`, `unlocked`) live in a
  shared `ContentBase` (or atomics) so content can be held as `Arc<dyn Content>`
  and still be `Send + Sync`.
* Registration is explicit via `ContentLoader::handle_content` instead of the
  Java constructor side effects into `Vars.content`.
* One-time field normalization that Java performs in `Content.init()` (e.g.
  `Liquid.init()` for gases) is exposed as an inherent `&mut self` method called
  before the object is shared (`Liquid::setup`, `UnitType::setup`), since the
  `Content::init` trait method takes `&self`.

### Phase status

The repository is currently a library workspace, not a playable game binary.
There is no `main.rs`, window backend, input loop or `cargo run` target yet.
The available graphics prototype can build render commands, rasterize them to
RGBA/PPM and construct backend-neutral UI commands; it cannot open a game
window or accept gameplay input. Run `cargo build` and `cargo test` to verify
the current port.

Phase 0 (Arc foundation), Phase 1 (content type system) and the Phase 2 world
simulation core are complete: `ctype`, all `type` classes (`Item`,
`Liquid`/`CellLiquid`, `ItemStack`, `LiquidStack`, `Category`, `StatusEffect`,
`UnitType`, `BulletType`), `world::Block`/`Floor`, the tile/building world with
proximity and power graphs, and a broad set of block families (distribution,
production, power, storage, liquid, walls, sandbox) are ported and registered
through `ContentLoader`. See `ROADMAP.md` for the remaining block backlog and
the next phase.

## Building

```sh
cargo build
cargo test
```

### Prototype window demo (Linux/X11)

The workspace includes a minimal `minrust-demo` executable. It opens an X11
window, builds a headless world and shows an interactive prototype HUD. This
is not yet the playable Mindustry game, but the window already has Pause/
Resume, Step tick and Reset buttons. The right-side build panel selects a
conveyor or junction, then clicking the map places the selected block.
The map also shows a hover-cell outline; the `Delete` button switches to
removal mode for clearing tiles. `Rotate [R]` cycles block rotation before
placement.
The simulation clock and `Step tick` now call the real world building update
dispatch. `Reset` restores the initial demo map as well as the tick counter.

```sh
cargo run -p minrust-demo
```

It requires a running X11 display and the system `libX11` development/runtime
library. Wayland-only sessions need an XWayland compatibility display for this
first prototype.

## License

The port is GPL-3.0-or-later, matching upstream Mindustry/Arc.
The bundled assets are from Mindustry and are GPL-3.
