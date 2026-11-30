# Data files

Everything is under `data/better_forests/worldgen/` and loads at game startup; nothing here is
generated at runtime. `../AGENTS.md` explains the biome modifiers that point at these files.

## `feature/` — configured features

| File | What it is |
|---|---|
| `oak_variant_{short,medium,tall,giant}.json` | `better_forests:wide_canopy_oak` configs (trunk base/rand, canopy radius, skirt) |
| `oak_height_variants.json` | `minecraft:random_selector`: 25/40/25/10 over the four oaks; the `oak_trees` units' feature |
| `birch_variant_{short,medium,tall,giant}.json` | `better_forests:columnar_birch` configs (trunk base/rand, crown start/radius) |
| `birch_height_variants.json` | random selector over the four birches; the `birch_trees` units' feature |
| `temperate_oak_variant_{short,medium,tall,giant}.json` | the four temperate oaks: the forest variants one block taller |
| `temperate_oak_bell.json` | `better_forests:bell_canopy_oak`: the bell (trunk 16..19, mouth radius 7, bell height 9, ragged three-step crown above the flat cap and a collar starting at the lip) |
| `temperate_oak_variants.json` | random selector: 8% bell, then the four temperate oaks; the `temperate_oak` units' feature |
| `whitebeam_tree.json` | `better_forests:whitebeam` config (top 12, crown radius 4, split 2 + rand, 2 + rand branches) |
| `leaf_bush_small.json` | `better_forests:leaf_bush` with `min_leaves` 2, `max_leaves` 3 |
| `leaf_bush_big.json` | `better_forests:leaf_bush` with `min_leaves` 5, `max_leaves` 6 |
| `fallen_trunk.json` | fallen oak/birch selector used by the fallen units |
| `../biome/temperate_broadleaf_forest.json` | the mod's biome: a copy of vanilla forest with the mod's generation |

## `placed_feature/` — placed features

### Global knobs (vanilla-worth units)

| Family | Count | One unit is | Attached to |
|---|---|---|---|
| `forest_unit_N` | 8 | one `patch_grass_forest` shape | forest family |
| `flower_unit_N` | 8 | one `patch_grass_badlands` shape | flower forest |
| `tall_unit_N` | 8 | one tall-grass patch shape | forest family (+ flower forest) |
| `litter_unit_N` | 8 | one `patch_leaf_litter` shape | forest family (+ flower forest) |
| `fallen_unit_N` | 100 | a fifth of vanilla's fallen-tree rate | forest, flower forest |

### Tree/bush matrix (power-of-two attempts)

Each value in the config is attempts per chunk; the unit for bit `P` has `count: P`, so any
0..=63 decomposes exactly and each set bit is one biome modifier.

| Family | Files | One file is | Attached to |
|---|---|---|---|
| `oak_unit_{1,2,4,8,16,32}` | 6 | `P` oak attempts (oak selector) | forest, flower forest |
| `temperate_oak_unit_{1,2,4,8,16,32}` | 6 | `P` temperate oak attempts (temperate selector) | temperate broadleaf forest |
| `birch_unit_{1,2,4,8,16,32}` | 6 | `P` birch attempts (birch selector) | any matrix biome |
| `whitebeam_unit_{1,2,4,8,16,32}` | 6 | `P` whitebeam attempts (whitebeam placed feature) | any matrix biome |
| `small_bush_unit_{1,2,4,8,16,32}` | 6 | `P` small-bush attempts | any matrix biome |
| `big_bush_unit_{1,2,4,8,16,32}` | 6 | `P` big-bush attempts | any matrix biome |

Tree units anchor at `WORLD_SURFACE_WG`; bush units at `MOTION_BLOCKING_NO_LEAVES` and may
replace the floor's grass, ferns, flowers, mushrooms or leaf litter. The custom feature types
do their own ground/space checks.

### Whitebeam blocks and assets

`src/lib.rs` declares two code blocks, no files under `data/<id>/sunrise/`:

| Block | Template | Assets |
|---|---|---|
| `better_forests:whitebeam_log` | `minecraft:birch_log` | `blockstates/whitebeam_log.json`, `models/block/whitebeam_log{,_horizontal}.json`, `items/whitebeam_log.json`; light-brown seamless `whitebeam_log.png` side with short vertical relief + `whitebeam_log_top.png` end grain |
| `better_forests:whitebeam_leaves` | `minecraft:birch_leaves` | `blockstates/whitebeam_leaves.json`, `models/block/whitebeam_leaves.json`, `items/whitebeam_leaves.json` (constant tint); new 16×16 `textures/block/whitebeam_leaves.png` (pale small-leaf pattern) |

The leaves are tinted with `VanillaTint::Constant(0xFF55743C)` in `src/lib.rs` (a darker
whitebeam green), use the 16×16 `whitebeam_leaves.png` pattern, carry an empty
`collision_shapes` declaration (the code-declared block's client prediction did not follow the
Part alone), are in `data/minecraft/tags/block/leaves.json`, and are attached to
`PassableLeaves` directly, so they stay walk-through. The log joins `minecraft:logs` /
`logs_that_burn` and the `mineable/axe` tag; the leaves join `mineable/hoe`. Their drops are in
`data/better_forests/loot_table/blocks/whitebeam_{log,leaves}.json`.

### Mirrors

| Files | Why |
|---|---|
| `oak_height_variants`, `oak_variant_*` | placed mirrors of the oak selector/variants |
| `temperate_oak_variants`, `temperate_oak_variant_*`, `temperate_oak_bell` | placed mirrors of the temperate selector and its children |
| `birch_height_variants`, `birch_variant_*` | placed mirrors of the birch selector/variants |
| `whitebeam_tree` | placed mirror of the whitebeam feature (birch-sapling `would_survive` filter) |
| `fallen_oak`, `fallen_birch` | the 5:1 selector inside the fallen units |

## The mod's biome

`data/better_forests/worldgen/biome/temperate_broadleaf_forest.json` is a copy of vanilla
forest: climate, effects, mob spawns, carvers and ground vegetation. The matrix row
`[temperate_broadleaf_forest]` replaces its vanilla tree composite with the mod's custom
trees and bushes. `src/region.rs` introduces the biome through the Overworld's biome-region
layout (weight 10 against vanilla's 10).

- `assets/better_forests/lang/en_us.json` names it (`biome.better_forests.temperate_broadleaf_forest`).
- `data/minecraft/tags/worldgen/biome/is_forest.json` and `is_overworld.json` add it to
  vanilla's tags. Vanilla-namespace files are limited to tags (and atlases) by the package
  fence.

## Rules

1. **A `random_selector` child needs a placed mirror.** This build expands selector entries
   through the placed table; a configured feature referenced without a same-id placed wrapper
   fails the world load (`unknown feature reference …`). Mirrors carry a `would_survive`
   filter (oak or birch sapling).
2. **Global units are vanilla-worths; matrix units are powers of two.** A global knob chooses
   among its 8 (or 100) copies; a matrix value is decomposed into its set bits. Don't add a
   unit type without its six powers and the matching `worldgen::units(...)` call.
