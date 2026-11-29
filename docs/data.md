# Data files

Everything is under `data/better_forests/worldgen/` and loads at game startup; nothing here is
generated at runtime. `../AGENTS.md` explains the biome modifiers that point at these files.

## `feature/` — configured features

| File | What it is |
|---|---|
| `oak_variant_{short,medium,tall,giant}.json` | `better_forests:wide_canopy_oak` configs (trunk base/rand, canopy radius, skirt) |
| `oak_height_variants.json` | `minecraft:random_selector`: 25/40/25/10 over the four oaks |
| `birch_variant_{short,medium,tall,giant}.json` | `better_forests:columnar_birch` configs (trunk base/rand, crown start/radius) |
| `birch_height_variants.json` | random selector over the four birches |
| `trees_birch_and_tall_oak.json` | forest composite: 20% birch selector, default oak selector |
| `trees_flower_forest_tall_oak.json` | flower-forest composite (same mix) |
| `fallen_trunk.json` | fallen oak/birch selector used by the fallen units |
| `leaf_bush_small.json` | `better_forests:leaf_bush` with `min_leaves` 2, `max_leaves` 3 |
| `leaf_bush_big.json` | `better_forests:leaf_bush` with `min_leaves` 5, `max_leaves` 6 |

## `placed_feature/` — placed features

| Family | Count | One unit is | Attached to |
|---|---|---|---|
| `forest_unit_N` | 8 | one `patch_grass_forest` shape | forest family |
| `flower_unit_N` | 8 | one `patch_grass_badlands` shape | flower forest |
| `tall_unit_N` | 8 | one tall-grass patch shape | forest family (+ flower forest) |
| `litter_unit_N` | 8 | one `patch_leaf_litter` shape | forest family (+ flower forest) |
| `oak_unit_N` | 40 | a fifth of vanilla's forest tree attempts | forest |
| `oak_flower_unit_N` | 40 | a fifth of vanilla's flower-forest attempts | flower forest |
| `fallen_unit_N` | 100 | a fifth of vanilla's fallen-tree rate | forest, flower forest |

The non-unit files are the placed mirrors and the two birch-forest swaps:

| File | What it is |
|---|---|
| `oak_height_variants`, `oak_variant_*` | placed mirrors of the oak selector/variants |
| `birch_height_variants`, `birch_variant_*` | placed mirrors of the birch selector/variants |
| `trees_birch_and_tall_oak`, `trees_flower_forest_tall_oak` | placed mirrors of the two composites |
| `birch_forest_trees` | custom birches at vanilla's `trees_birch` placement (birch_forest) |
| `old_growth_birch_trees` | custom birches at vanilla's `birch_tall` placement (old_growth_birch_forest) |
| `fallen_oak`, `fallen_birch` | the 5:1 selector inside the fallen units |
| `small_bush_patch`, `big_bush_patch` | leaf bushes on the forest floor: count 8 small + 4 big per chunk, `minecraft:forest` only |

## Rules

1. **A `random_selector` child needs a placed mirror.** This build expands selector entries
   through the placed table; a configured feature referenced without a same-id placed wrapper
   fails the world load (`unknown feature reference …`). Mirrors carry a `would_survive`
   filter (oak or birch sapling).
2. **A unit is vanilla's placement at a fraction of its count.** Knobs choose among shipped
   units, so the highest shipped unit bounds the knob (`config::UNITS`, `OAK_UNITS`,
   `FALLEN_UNITS`). Adding a knob means adding its unit family.
