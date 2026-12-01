# BetterForests — agent guide

Read this page before the code. It is the map: where each behaviour lives, which data files
back it, and the two build quirks that cost the most time.

## What the mod is

A native Sunrise mod (Rust; the game build is pinned in `sunrise-mod.toml`, currently
`ba1f24e`) with two jobs:

1. **Configurable forest vegetation.** Five knobs in `config/better_forests.toml`, each in
   vanilla-worths; the mod declares biome modifiers that add shipped "unit" placed features
   (or remove vanilla's, at 0).
2. **Walk-through leaves.** A `collision_shape` block part answers an empty shape for every
   leaf block, so players and mobs pass through canopies; visuals are untouched.

## Repo map

| Path | Responsibility |
|---|---|
| `src/lib.rs` | crate map + wiring: config → trees → leaves → modifiers, block declarations and the leaf tint |
| `src/config.rs` | global knobs + the per-biome/type density matrix, TOML reader, tests |
| `src/worldgen.rs` | biome modifiers: global units, power-of-two tree/bush units, vanilla swaps |
| `src/region.rs` | the Temperate Broadleaf Forest biome region (areas, climate points, weight) |
| `src/trees/mod.rs` | shared plan → place pipeline (ground, spacing, explicit log axes, decay BFS, litter) + type registration |
| `src/trees/oak.rs` | `wide_canopy_oak`: canopy plan + config schema |
| `src/trees/birch.rs` | `columnar_birch`: crown plan + config schema |
| `src/trees/bell.rs` | `bell_canopy_oak`: the round bell-shaped temperate oak, including the ragged three-step crown and the lip-level collar |
| `src/trees/whitebeam.rs` | `whitebeam`: the low-split, 12-block whitebeam crown, with waists and side tufts + config schema |
| `src/trees/beech.rs` | `beech`: tall trunk, round-headed wide crown + config schema |
| `src/bushes.rs` | `leaf_bush`: 2–3- and 5–6-leaf ground clusters + config schema |
| `src/common.rs` | shared feature helpers: config ints, schema field, dirt-ground rule |
| `src/leaves.rs` | the passable-leaves part (tag + direct attachments) |
| `tools/generate_whitebeam_log.py` | reproducible 16×16 whitebeam log side/top texture generator (Pillow) |
| `tools/generate_branch_overlays.py` | oak/birch/whitebeam/beech twig overlays for branched leaves |
| `data/better_forests/loot_table/blocks/` | whitebeam/beech and branched-leaf drops |
| `assets/better_forests/` | whitebeam/beech/branched blockstates/models, leaf, bark and twig textures, names |
| `data/better_forests/worldgen/feature/` | configured features: custom types, selectors, composites |
| `data/better_forests/worldgen/placed_feature/` | placed wrappers: unit families + required mirrors |
| `docs/data.md` | data-file family map and the two data rules |
| `docs/textures.md` | texture design, seamless tiling and verification workflow |
| `docs/verification.md` | measured results + the offscreen test recipe |

## Mental model

- **Global knobs** (`grass`, `tall_grass`, `leaf_litter`, `fallen_trunks`) are vanilla-worths:
  their shipped unit placed features (`forest_unit_1..8`, `flower_unit_1..8`,
  `tall_unit_1..8`, `litter_unit_1..8`, `fallen_unit_1..100`) are copies of vanilla's
  placement at a fraction of its count. `0` removes vanilla's feature (except `tall_grass`,
  which vanilla does not place here).
- **The tree/bush matrix** is per biome and type, in **attempts per chunk** (0..=63): the
  sections `[forest]`, `[flower_forest]`, `[birch_forest]`, `[old_growth_birch_forest]` and
  `[temperate_broadleaf_forest]` each hold `oak_trees`, `birch_trees`, `whitebeam_trees`,
  `small_bushes`, `big_bushes`. The shipped units are **powers of two** (`oak_unit_1` …
  `oak_unit_32`), so `src/worldgen.rs` decomposes each value exactly with one modifier per set
  bit. Defaults: forest 8 oaks + 2 birches + 8 small + 4 big bushes, flower_forest 5 + 1, birch
  forests 10 birches, no bushes, temperate 8 + 2 + 2 whitebeam + 8 beech + 8 + 4.
- **The mod's own biome is introduced by a biome region.** `src/region.rs` declares
  `better_forests:temperate_broadleaf_forest` in the Overworld: the game splits the world into
  ~512-block areas, vanilla's layout is one region of weight 10, and this region (weight 10)
  owns about half of a new world's areas. Its points map deep ocean/ocean/coast to vanilla
  biomes and all inland climates to the new temperate biome. The biome is a copy of vanilla
  forest plus the mod's tree/bush row; a `lang` file names it, and vanilla's `is_forest` /
  `is_overworld` tags get it. Vanilla `minecraft:forest` itself is unchanged in vanilla areas
  — the id cannot be renamed in place.
- The game applies **all additions before all removals**; declaration order does not matter.
- **Tree swap:** vanilla's tree feature goes out of each of the five biomes (forest
  `trees_birch_and_oak_leaf_litter`, flower_forest `trees_flower_forest`, birch_forest
  `trees_birch`, old_growth_birch_forest `birch_tall`, and the mod's temperate copy); the custom
  oaks/birches/whitebeams go in by the matrix. Dappled forest, dark forest and pale garden keep
  their vanilla trees.
- **Trees are feature types, not data.** `wide_canopy_oak`, `columnar_birch`,
  `bell_canopy_oak`, `whitebeam` and `beech` implement `FeatureType::place`; the configured features
  only carry their config fields. The shared pipeline builds a plan (`logs`, `canopy`), runs a
  BFS for leaf-decay distance, then places logs → leaves (`persistent: true`) → litter. Logs
  carry an explicit axis, so the whitebeam's vertical branch stems keep upright bark. The BFS
  checks canopy membership through a `HashSet` (the wide bells have >1 000 leaf cells). The
  temperate biome's oak units use their own family (`temperate_oak_unit_*` →
  `temperate_oak_variants`); the whitebeam has its own family (`whitebeam_unit_*` →
  `whitebeam_tree`); the beech has `beech_unit_*` → `beech_tree`.
- **The whitebeam blocks are code declarations** in `src/lib.rs`: `better_forests:whitebeam_log`
  and `whitebeam_leaves` copy `minecraft:birch_log`/`birch_leaves`; the log uses its own light-
  brown bark/end-grain textures with short vertical relief and scattered green flecks, seamless
  along the trunk, and the leaves use the
  pale whitebeam texture under a darker green tint (`VanillaTint::Constant(0xFF4E6A37)`); the block declaration
  carries an empty collision shape **and** a direct `PassableLeaves` part (a code-declared
  block's client prediction did not follow the Part alone), so the leaves are walk-through like
  vanilla leaves. The block items, loot tables, mineable/log/leaves tags and names ship with
  them.
- **Branched leaves are a second leaf layer.** `place_tree_plan` can place
  `branched_{oak,birch,whitebeam}_leaves` on leaves within two blocks horizontally of a log;
  the chance is 62% in the lower third, 38% in the middle and 14% in the top. The block model
  draws the tinted leaf cube plus a slightly inflated, untinted branch overlay on all six
  faces. Each branched block has a `twig` enum property (0..3, default 0); worldgen sets it
  from the leaf position and the blockstate maps it to four model variants whose twig-overlay
  faces are UV-rotated 0/90/180/270 (the whole cube is not rotated; identical side textures
  make cube y rotations invisible). Vertical stacks cycle orientations; no extra textures. The variants
  have items and item models, so creative pick-block works; the tag/part keeps them passable
  and the loot tables drop the branched block with shears/silk touch, or 0–2 sticks on a
  normal break.
- **Textures are generated, not hand-painted.** The whitebeam log side/top come from
  `tools/generate_whitebeam_log.py`; the side must stay a seamless 16×16 tile with many small
  vertical strokes and no large recognisable patch. See [`docs/textures.md`](docs/textures.md)
  before editing a PNG by hand.
- **Leaf bushes are a third feature type.** `better_forests:leaf_bush` places a connected
  cluster of 2–3 (small) or 5–6 (big) persistent oak leaves on the ground; the matrix decides
  how many attempts each biome gets.
- **Worldgen loads once per run**: config edits and worldgen changes need a restart and a
  **new world** (existing chunks keep their trees).

## Two quirks that cost time

1. **`random_selector` resolves its children through the PLACED table** in this build. Every
   configured feature referenced by a `random_selector` needs a same-id placed wrapper beside
   it (all shipped selectors, variants and composites have one). Without it the integrated
   server refuses the world: `unknown feature reference …`.
2. **`--dev-mod` is not a valid test path.** It loads a native mod after the collision tables
   are marked (leaves keep collision) and skips the mod's worldgen. Test with the staged app
   (`target/sunrise-mod/run/app`, refreshed by `cargo sunrise-mod run`) and `sunrise-ctl`, or
   `. env.sh; run`.

## Commands

```sh
export PATH=/home/kilian/dev/Rust/sunrise-ws/tools/bin:$PATH
cargo sunrise-mod check    # API fit against the pinned build; after every edit
cargo test                 # config parser only, no game
cargo sunrise-mod build    # packs target/sunrise-mod/better_forests.smod
. env.sh; run --world W --creative
python3 tools/generate_whitebeam_log.py --preview target/texture-previews
python3 tools/generate_branch_overlays.py --preview target/texture-previews
```

The pinned build's game and prepared resources already exist in the workspace
(`mods/.resources/dev26.3`, made with the dev build's `sunrise-prepare`). Collision parts need
a build after upstream #5089/#5094 (2026-11-23): `ba1f24e` has it; the 2026-11-20 Nightly does
not.

## Invariants

- Every mod change bumps the last digit of `version` in `sunrise-mod.toml`.
- A global knob touches four places together: `config::Config` + `DEFAULTS`, the default-file
  text, the clamp in `read_config`, and the `worldgen` arm.
- A matrix row touches five places: `BiomeDensity` + `BIOME_DEFAULTS`, the default-file
  section, `read_config`'s field read, the `units(...)` call in `worldgen`, and the docs.
  Values above 63 clamp; the power units sum to 63.
- The biome region's layout is saved per world: changing `src/region.rs` (points or weight)
  needs a new world, or Edit World → **Use Installed Biome Regions** (servers:
  `adopt_installed = true`). Existing chunks keep their biomes.
- Leaves are placed `persistent: true` with the BFS `distance`; decay correctness depends on
  it. Bush leaves use `distance: 7` (the trees only place 1..6), which makes them countable.
- The mod namespace is `better_forests:`; owned ids are in `sunrise-mod.toml`.
- `src/trees/**` must not use `block_in_tag` in the decoration context (the pinned build
  answers false there); the ground check is by block name (`DIRT_GROUND`).

## Verify

`docs/verification.md` has the offscreen recipe and save-analysis commands. Fast checks: in a
new world, saved `minecraft:oak_leaves` and `birch_leaves` in forest and birch_forest must all
be `persistent=true`; a `persistent=false` one means a vanilla tree model leaked back in. Bush
leaves are the only oak leaves at `distance=7` (trees use 1..6), so count bushes on them.
