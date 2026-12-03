# Replacement asset manifest

This file is the handoff contract for Phase 7 asset replacement.

## Current tree

| Path | Origin | License | Status |
| --- | --- | --- | --- |
| `assets/**` | Mindustry `core/assets` from the upstream repository | GPL-3.0 | temporary reference assets |

The current tree is intentionally kept byte-for-byte as imported. Do not
regenerate, optimize, rename, or delete these files as part of normal Rust port
development. See [`NOTICE.md`](NOTICE.md) for attribution and licensing.

## Replacement contract

A future replacement asset set must:

1. be supplied as a separate import/change, not silently mixed with the
   reference tree;
2. document its source, copyright holder and license in this file and in a
   matching notice file;
3. preserve the relative paths consumed by the asset loader, or include an
   explicit path mapping;
4. include a complete-file check before the old tree is removed; and
5. be tested with the headless `AssetManager` and render smoke tests.

No replacement set is currently present. This manifest therefore does not
change the contents or licensing of the existing assets.
