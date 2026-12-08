# BetterForests

> Working on the code? Start with [AGENTS.md](AGENTS.md) — it maps the modules and data files
> in one page. Data families are in [docs/data.md](docs/data.md); measurements and the
> offscreen test recipe are in [docs/verification.md](docs/verification.md); texture design and
> the reproducible bark generator are in [docs/textures.md](docs/textures.md).

A Sunrise **native mod** that makes the vegetation generating in forest biomes configurable, with
global knobs and a per-biome, per-type tree/bush density matrix in one config file, read at
registration — and makes all leaf blocks passable: the player and the mobs walk and fall
straight through any canopy, which keeps its look (a block part on the `minecraft:leaves` tag
answers the leaves' collision shape empty). Needs a game build whose block parts answer
collision queries — upstream #5089/#5094, landed 2026-11-23 and present in the pinned dev
build; the 2026-11-20 Nightly predates it. Verified with a controlled fall on the pinned build,
with the mod installed the normal way (at startup): a player teleported eight blocks above a
canopy column lands on the terrain below, not on the leaves.

## Config

`config/better_forests.toml` in the game folder (created with these defaults on first run):

```toml
# Global vegetation, in vanilla-worths:
# grass: the short-grass patches. 1 is vanilla, 4 the default, 9 the highest, 0 removes them.
grass = 4

# tall_grass: extra two-block tall-grass patches; vanilla gives forests none,
# so 0 is vanilla and 8 the highest.
tall_grass = 6

# leaf_litter: the leaf-litter patch. 1 is vanilla, 9 the highest, 0 removes it.
leaf_litter = 0

# fallen_trunks: the dead trunks on the forest floor, in fifths of vanilla's rare rate:
# 5 is vanilla, 0 removes them, 100 is twenty times vanilla.
fallen_trunks = 5

# Per biome and type: attempts per chunk (0..=63; 0 turns the type off).
# Each attempt picks a random column and the type's ground/space check decides
# whether it grows. The vanilla forest mix is roughly forest 8 oaks + 2 birches,
# flower_forest 5 + 1, birch forests 10 birches. The mod's forest bushes are
# 8 small + 4 big; the temperate biome adds two whitebeam and eight beech attempts.

[forest]
oak_trees = 8
birch_trees = 2
whitebeam_trees = 0
beech_trees = 0
small_bushes = 8
big_bushes = 4

[flower_forest]
oak_trees = 5
birch_trees = 1
whitebeam_trees = 0
beech_trees = 0
small_bushes = 0
big_bushes = 0

[birch_forest]
oak_trees = 0
birch_trees = 10
whitebeam_trees = 0
beech_trees = 0
small_bushes = 0
big_bushes = 0

[old_growth_birch_forest]
oak_trees = 0
birch_trees = 10
whitebeam_trees = 0
beech_trees = 0
small_bushes = 0
big_bushes = 0

[temperate_broadleaf_forest]
oak_trees = 8
birch_trees = 2
whitebeam_trees = 2
beech_trees = 8
small_bushes = 8
big_bushes = 4
```

Global values are clamped to what the package ships; matrix values to 0..=63. An unreadable
file warns and uses the defaults. Worldgen data loads once per game run, before any world
opens, so changed values take effect the next time the game starts (and only in new worlds) —
the same trade NeoForge's worldgen configs make. A global knob of 0 removes the vanilla placed
feature instead of adding units (`tall_grass` excepted: vanilla places none in these biomes).
The matrix sections are independent: a biome can have any mix of oaks, birches, whitebeams and
bushes.

## How it works

Vanilla's forest vegetation places through placed features in the `vegetal_decoration` step:

| Vanilla feature | Where | Shape |
|---|---|---|
| `patch_grass_forest` | forest, birch_forest, old_growth_birch_forest, dappled_forest, dark_forest, pale_garden | 2 anchors × 32 attempts |
| `patch_grass_badlands` | flower_forest | 1 anchor × 32 |
| `patch_leaf_litter` | dark_forest (forest's litter comes from its tree feature) | 2 × 32, air + grass block below |
| tall grass | — | none in these biomes |

The mod ships 8 "unit" copies of each shape (`data/better_forests/worldgen/placed_feature/{forest,flower,tall,litter}_unit_N.json`)
and its `register` hook declares one `declare_biome_modifier` per unit used, attaching
`grass − 1` / `tall_grass` / `leaf_litter − 1` units beside vanilla's own patches. A knob of m
makes m × vanilla's attempts; at the vanilla value (1, or 0 for `tall_grass`) nothing is declared
and the game generates vanilla exactly; at 0 the vanilla patch is taken out instead. The tree
and bush matrix does not use vanilla-worth units: its values are **attempts per chunk**, and its
shipped units are **powers of two** (`oak_unit_1` … `oak_unit_32`), so the code decomposes any
0..=63 into one modifier per set bit.

**The custom tree types** (`register_feature_type`): the standing forest trees are not vanilla's
`minecraft:tree` at all. `better_forests:wide_canopy_oak` grows a 1-wide vanilla oak trunk under
a custom canopy: wide filled discs straddling the trunk top, a rounded ragged underside instead
of a flat bottom, and a sparse leaf skirt hugging the trunk below the widest layers.
`better_forests:columnar_birch` grows a very long straight birch trunk under an airy column
that starts three or four blocks above the ground and runs up the trunk. The lowest layer is a
small ring, the next and the two top layers narrow to radius 2, the body keeps a three-block
radius, and rim cells drop out by chance — a silver birch's column, a little wider now. A
ragged 3×3 cap above the trunk covers the top logs (the centre leaf is always there).

**The beech**: `better_forests:beech` is the temperate biome's tall, round-headed beech. A
13–17-block trunk clears 6–8 blocks before the crown; the crown follows a sine profile out to
radius 5 (9 wide), with two levels of spreading branch arms and a ragged 3×3 top cap. Its
`beech_log` uses smooth dark-brown bark and dark end grain; `beech_leaves` uses a dense
16×16 pattern of alternating toothed, parallel-veined leaves under a shiny green tint. The
244/256-opaque leaf tile wraps and has no transparent edge pixels, so it tiles seamlessly in
every direction. It defaults to **8 attempts per chunk**, more than birch's two.

`better_forests:whitebeam` is
the temperate biome's compact whitebeam: a 12-block crown whose leaves start 2–3 blocks up,
around a trunk that forks at that height into two or three stems (some arms reach two blocks
out). The crown is a ragged cylinder around 9 wide with a narrower 7-wide base, occasional
waists, two or three side tufts, a ragged 7-wide shoulder, and a ragged leaf cap at the top
that covers the stem tops; the lower trunk stays bare and the fork shows through the open
underside. Its `whitebeam_log` and `whitebeam_leaves` are new blocks copying vanilla birch
behaviour: the log has its own light-brown bark and end-grain textures — short vertical
birch-like relief, scattered slightly greener flecks and square end-grain rings, built to tile seamlessly
along the trunk — while the leaves keep the dedicated 16×16 pale small-leaf texture under a
darker whitebeam-green tint. The leaves also carry an empty collision shape and the
passable part. Vanilla's under-tree litter is re-implemented in all
types (the vanilla `place_on_ground` decorator belongs to `minecraft:tree`). The oaks and
birches ship four height variants as configured features, differing only in their config JSON:
the oaks in `trunk_base`, `trunk_rand`, `canopy_radius`, `skirt`; the birches in `trunk_base`,
`trunk_rand`, `crown_start`, `crown_radius`; the whitebeam ships one config (`top`,
`crown_radius`, `split_base`/`split_rand`, `branches`/`branch_rand`); the beech ships one
(`trunk_base`/`trunk_rand`, `crown_start`/`crown_start_rand`, `crown_radius`). Two pinned-build quirks
shaped the code: `block_in_tag` answers false for everything in the decoration context, so the
ground check goes by block name over the dirt tag's members; and a blocked trunk log is
skipped, not fatal — an early return would strip every later tree in the dense forest of its
canopy.

**The temperate oaks**: the `temperate_broadleaf_forest` biome has its own oak selector. Its
four wide-canopy variants are the forest bands one block taller (trunk bases 7/9/11/13), plus a
frequent bell (`better_forests:bell_canopy_oak`, 8% of oaks): a 16..19 straight trunk under a
round bell crown — an open ring lip at the bottom, an elliptical shoulder to a flat two-layer
cap, then a ragged three-step crown (radius 3 → 2 → 1) where the trunk meets the crown, so the
top does not end in a hard disc. Below the lip, a matching three-step collar gathers leaves
around the trunk, starting at the lip itself so it meets the one-block step where the canopy
closes over the mouth; the underside is rounded instead of a flat ring. Four short branch logs
sit two layers above the lip, hidden under the closed layer over the mouth, so the wide rim
stays within the leaf-decay bound. The collar surrounds the trunk, which continues below it.
The forest, flower forest and birch forests keep the original oak and birch selectors.

**Branched leaves**: all custom tree types turn a fraction of their inner, lower
leaves into a new variant (`branched_oak_leaves`, `branched_birch_leaves`,
`branched_whitebeam_leaves`). The block keeps the normal leaf tint and adds an untinted,
subtle twig overlay on all six faces, coloured between the log and the leaves. Each branched leaf has a
`twig` property (0..3) set at worldgen from its position, and the blockstate maps those values
to four model variants whose twig-overlay UVs are rotated 0/90/180/270. Vertical stacks
therefore cycle orientations instead of sharing one, with no extra textures. The variants are pickable items and drop 0–2 sticks on normal breaks (shears/silk yield the leaf block). Placement favours leaves within two blocks of a
trunk/branch and the bottom two-thirds of the crown (62% / 38% / 14% by height band), so the
little branches are frequent and visible without covering the upper crown.

**Fallen trunks**: the composites carry none any more — the `fallen_trunks` knob owns them.
Each of its 100 shipped units is a copy of a fallen-trunk placed feature (a 5:1 oak:birch
random selector over vanilla's `fallen_oak_tree` / `fallen_birch_tree`) whose count is a
weighted draw that fires 3% of the time — one fifth of vanilla's rare rate — so 5 units make
vanilla's frequency and 100 make twenty times it. The units attach only to forest and
flower_forest, where vanilla's fallen trunks generated. Their heightmap is
`MOTION_BLOCKING_NO_LEAVES`, not vanilla's `OCEAN_FLOOR`: the units run after the tree units in
the step, and leaves block motion, so on a floor that is already ~60% canopy the ocean-floor
heightmap anchors at the canopy top — a trap vanilla never falls into, because its fallen
draws share one stream with the trees (the odds of hitting a column a previous draw already
grew are negligible) and because a standing tree's own dirt check refuses a canopy anchor
while a fallen trunk has no such check.

**Height variation**: the oaks are a `random_selector` over four straight-trunk bands — short
6..8 (25%), medium 8..10 (40%), tall 10..12 (25%) and giant 12..14 (10%); the birches over
10..12, 12..15, 15..18 and 18..22 at the same selection chances. A forest mixes heights the way
the measured histogram shows (peak at the medium band, a giant in roughly one tree in ten).
Both forest and flower_forest use the same variant pools; the temperate biome uses its own
taller pool (above). The types place only custom tree models — no vanilla tree model is placed
by them.

**Decay control**: a filled circular disc keeps corner leaves whose leaf-graph distance to a
log exceeds six — vanilla's decay bound — and they shed on the first random ticks (measured
20.7% of canopy leaves in the first cut, against vanilla's own 4.8%). The type now grows four
branch arms (vanilla fancy-oak style, oak_log at `axis: x`/`z`, length 3) into the canopy's
mid layers, computes the leaf-graph distances exactly over the tree's own plan (a BFS from
the trunk and arms through the canopy cells), places each leaf at its true distance, and —
the belt over the suspenders — grows the canopy leaves `persistent: true`, so the canopy
stands exactly as generated, for good. The distance still matters for the look: the dropped
far cells are what keep the rim ragged.

**Leaf bushes**: `better_forests:leaf_bush` is a third feature type: a connected cluster of
persistent oak leaves sitting on the ground — 2..3 leaves for a small bush (a pair or an L),
5..6 for a big one (a 2×2 patch with one or two leaves above). The matrix gives every biome its
own `small_bushes` / `big_bushes` attempts (defaults: forest 8 + 4, flower_forest and the birch
forests 0, the temperate biome 8 + 4), at `MOTION_BLOCKING_NO_LEAVES` (leaf-proof, so they sit
under the custom canopies); a bush may take the place of floor plants or leaf litter. Bushes
place no logs; every leaf is passable like any other.

The trees and bushes are a swap per biome: vanilla's tree feature goes out of each of the five
matrix biomes (forest `trees_birch_and_oak_leaf_litter`, flower_forest `trees_flower_forest`,
birch_forest `trees_birch`, old_growth_birch_forest `birch_tall`, and the mod's temperate copy),
and the configured oak, birch, whitebeam, small-bush and big-bush attempts go in — no vanilla
tree stands beside a custom one. The default matrix reproduces the old mix (forest 8 oaks + 2
birches, flower_forest 5 + 1, birch forests 10 birches, forest 8 + 4 bushes) and gives the
temperate biome 8 oaks + 2 birches + 2 whitebeam + 8 beech + 8 + 4 bushes. Dappled forest, dark forest and
pale garden keep their own vanilla trees: the matrix does not cover those biomes (their grass
and litter knobs still apply).

The units are data files because the mod API declares biome modifiers but not placed features, so
the config chooses among the units the package ships, not arbitrary features. For the matrix the
shipped units are powers of two, so every integer 0..=63 is reachable exactly.

## Biomes and regions

Vanilla's biome ids cannot be renamed in place, so the first ecoregion is a **new biome**,
`better_forests:temperate_broadleaf_forest`, introduced through a **biome region**. The
Overworld is split into areas of about 512 blocks; each area belongs to one region, and the
region's own climate points choose its biomes. Vanilla's layout is a region of weight 10 and
the mod's first region also weighs 10, so it owns about half of a new world's areas. Inside
those areas the points are deliberately coarse: deep ocean, ocean and coast stay vanilla, and
every inland climate is the new temperate forest. Vanilla `minecraft:forest` remains in the
vanilla-owned areas — raise the region's weight (in `src/region.rs`) to make the ecoregion
more common, or use the same pattern for the next regions.

The new biome is a copy of vanilla forest (climate, effects, spawns, carvers, ground
vegetation) with the mod's matrix row `[temperate_broadleaf_forest]`, its own display name
("Temperate Broadleaf Forest"), and membership in vanilla's `is_forest` and `is_overworld`
biome tags. A world saves the region layout it was made with: changing the region later needs
a new world, or Edit World → **Use Installed Biome Regions** (servers:
`adopt_installed = true`). Chunks that already exist keep their biomes.

## Verification

Measurements and the reproducible offscreen test recipe live in
[docs/verification.md](docs/verification.md). In short: a new seed-7 world was counted from its
saved regions, and a controlled fall proves leaf pass-through (the player lands on the terrain
below a canopy, not on the leaves).

## Try it

Source the mod's `env.sh` for two helpers:

```sh
. env.sh
run --world Test --creative   # build + launch with the mod; args go to the game
conf                          # open the game folder's config/ in the file explorer
```

`run` echoes the mod's version first; the game's **Mods** screen shows the same, so you can always
tell which build you are playing. **Every change to the mod bumps the last digit of `version` in
`sunrise-mod.toml`** — that is the convention for knowing you have the correct one.

Without the helpers:

```sh
cargo sunrise-mod build    # compile + pack target/sunrise-mod/better_forests.smod
cargo sunrise-mod run --resources <prepared folder> -- <game args>   # build + play
cargo sunrise-mod check    # after every edit
cargo test                 # the config parser, without the game
```

Unattended tests run the game **offscreen** (no window, no focus, no cursor grab) through the
control socket. The tool stages a ready install under `target/sunrise-mod/run/app` (refreshed by
`run`); launch that executable, not `--dev-mod`:

```sh
sunrise-ctl launch --world W --seed 7 --creative --offscreen --wait \
    --game target/sunrise-mod/run/app/sunrise-client --resources <prepared folder>
sunrise-ctl state            # the player's position and more
sunrise-ctl command "tp @s X Y Z"
sunrise-ctl quit
```

`--dev-mod` is not a valid test path for this mod: it loads the mod after the collision tables
are marked, so the leaves' part never dispatches, and it does not apply the mod's worldgen.
