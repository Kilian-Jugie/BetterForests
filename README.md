# BetterForests

A Sunrise **native mod** that makes the vegetation generating in forest biomes configurable, with
knobs in one config file, read at registration — and makes all leaf blocks passable: the player
and the mobs walk and fall straight through any canopy, which keeps its look (a block part on
the `minecraft:leaves` tag answers the leaves' collision shape empty). Needs a game build whose
block parts answer collision queries — upstream #5089/#5094, landed 2026-11-23 and present in the
pinned dev build; the 2026-11-20 Nightly predates it. Verified with a controlled fall on the
pinned build, with the mod installed the normal way (at startup): a player teleported eight
blocks above a canopy column lands on the terrain below, not on the leaves.

## Config

`config/better_forests.toml` in the game folder (created with these defaults on first run):

```toml
# How much of each vegetation generates in forest biomes, in units of vanilla's own
# placement shapes. Worldgen data loads once per run, so changes apply the next start.
# grass: the short-grass patches. 1 is vanilla, 4 the default, 9 the highest,
# 0 removes them.
grass = 4

# tall_grass: extra patches of the two-block tall grass; vanilla gives forests none,
# so 0 is vanilla and 8 the highest.
tall_grass = 6

# leaf_litter: the leaf-litter patch. 1 is vanilla, 9 the highest, 0 removes it
# (forest's own litter comes from its trees and stays).
leaf_litter = 0

# fallen_trunks: the dead trunks on the forest floor, in fifths of vanilla's rare
# rate: 5 is vanilla, 0 removes them, 100 is twenty times vanilla.
fallen_trunks = 5

# oak_trees: the forest trees' generation frequency in fifths of vanilla's
# (the custom oaks and their birch share): 5 is vanilla, 0 removes them,
# 40 is eight times vanilla.
oak_trees = 5
```

Values are clamped to what the package ships; an unreadable file warns and uses the defaults.
Worldgen data loads once per game run, before any world opens, so changed values take effect the
next time the game starts — the same trade NeoForge's worldgen configs make. A knob of 0 declares
a `remove_features` modifier that takes vanilla's patch out of the seven biomes.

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
and the game generates vanilla exactly; at 0 the vanilla patch is taken out instead.

**The custom tree types** (`register_feature_type`): the standing forest trees are not vanilla's
`minecraft:tree` at all. `better_forests:wide_canopy_oak` grows a 1-wide vanilla oak trunk under
a custom canopy: wide filled discs straddling the trunk top, a rounded ragged underside instead
of a flat bottom, and a sparse leaf skirt hugging the trunk below the widest layers.
`better_forests:columnar_birch` grows a very long straight birch trunk under a narrow, airy
crown that starts three or four blocks above the ground and runs up the trunk: the lowest and
highest two layers thin to a single ragged ring, the body keeps a two-block radius, and rim
cells drop out by chance — a silver birch's column, never wide. Vanilla's under-tree litter is
re-implemented in both types (the vanilla `place_on_ground` decorator belongs to
`minecraft:tree`). Each type ships four height variants as configured features, differing only
in their config JSON: the oaks in `trunk_base`, `trunk_rand`, `canopy_radius`, `skirt`; the
birches in `trunk_base`, `trunk_rand`, `crown_start`, `crown_radius`. Two pinned-build quirks
shaped the code: `block_in_tag` answers false for everything in the decoration context, so the
ground check goes by block name over the dirt tag's members; and a blocked trunk log is
skipped, not fatal — an early return would strip every later tree in the dense forest of its
canopy.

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
Both forest and flower_forest use the same variant pools; the composite is entirely custom —
no vanilla tree model is placed by it.

**Decay control**: a filled circular disc keeps corner leaves whose leaf-graph distance to a
log exceeds six — vanilla's decay bound — and they shed on the first random ticks (measured
20.7% of canopy leaves in the first cut, against vanilla's own 4.8%). The type now grows four
branch arms (vanilla fancy-oak style, oak_log at `axis: x`/`z`, length 3) into the canopy's
mid layers, computes the leaf-graph distances exactly over the tree's own plan (a BFS from
the trunk and arms through the canopy cells), places each leaf at its true distance, and —
the belt over the suspenders — grows the canopy leaves `persistent: true`, so the canopy
stands exactly as generated, for good. The distance still matters for the look: the dropped
far cells are what keep the rim ragged.

The trees swap works the same way in fifths: vanilla's composite tree placed features come out
of forest and flower_forest, and `oak_trees` units go in — each a copy of the custom composite
(the custom birch share and the four custom oak variants) at a fifth of vanilla's attempt
count (forest's ~10.1 attempts → units of 2; flower forest's ~6.1 → weighted units averaging
1.2). Five units make vanilla's frequency. The units join only forest and flower_forest — the
two biomes whose vanilla tree features they replace — so no vanilla tree stands beside a
custom one. The birch forests get the custom birches in place of their vanilla `trees_birch`
and `birch_tall` at vanilla's frequency (they keep their birch composition, only the model
changes). Dappled forest, dark forest and pale garden keep their own vanilla trees: the mod
never replaced those.

The units are data files because the mod API declares biome modifiers but not placed features, so
a knob chooses among the units the package ships, not arbitrary integers.

## Verified (seed 7, same spawn, 841 chunks, counted from the saved regions)

Blocks in sections whose biome palette holds a forest biome (the area holds only `forest` of the
family — no dark_forest, birch, pale_garden or dappled). The oak run keeps the other knobs at
vanilla (`1 / 0 / 1`), so the tree swap is isolated:

| Blocks | vanilla | `oak_trees=40` (the custom type, other knobs vanilla) |
|---|---|---|
| oak_log | 2 694 | 23 001 (realized ~15.5 trees/chunk ≈ 5× vanilla's ~3) |
| oak_leaves | 30 028 | 371 708 |
| **land canopy coverage** | **26.6%** | **75.8%** |

At the 8× frequency knob the custom type's filled canopies reach ~76% of the forest floor
(vanilla's own shapes saturate at 68% at the same knob); the rest is Poisson gap between tree
anchors, beach and river edges, and mixed-biome cells no attempt can fill. Realized trunk
density is ~5× vanilla rather than 8× — the wrapper's `would_survive` check (and its "no tree
on a log" spacing) eats the difference, which is exactly what keeps trunks 1-wide and apart.

Earlier measurements with the vanilla-shaped trees, kept for the record: at `oak_trees=5`
(tall oaks, vanilla frequency): oak_log 3 942, leaves 66 157; at `oak_trees=10`: 5 132 and
82 277; at `oak_trees=0` the oaks vanish (3 stray logs); the vegetation runs (`2 / 2 / 2` and
`0 / 0 / 0`) measured short_grass 1 559 / 304, tall_grass 2 336 / 34, leaf_litter 13 133 /
12 892 against vanilla's 972 / 34 / 12 879. The grass and tall-grass shifts across runs are
tree-RNG noise: the trees' positions decide where the ground plants fit.
- `2/2/2`: short and tall grass realize ≈575–590 plants per unit; the rest of each unit's attempts
  lose to vanilla's air filter. Leaf litter realizes least: vanilla's trees already litter the
  forest floor, so most extra attempts find no air above a grass block.
- `0/0/0`: the grass patches are gone — the 304 left are non-forest cells (plains, river) of
  mixed sections, which the mod never touches. Leaf litter is unchanged here because the only
  vanilla litter patch in the family is dark_forest's, absent from this area; forest's 12 879 is
  baked into its tree feature, which no data file can reach.
- Tall grass's vanilla 34 sits in mixed sections' non-forest cells and never moves.
- Sections without a forest biome stayed identical to vanilla's; small residuals elsewhere are
  vanilla's own run-to-run decoration noise (grass follows the order chunks finish — see
  `tools/world_compare.py` in the game checkout).
- Data-model detail learned on the way: this build's `random_selector` expansion resolves its
  entries through the **placed** feature table, so every custom configured feature carries a
  placed wrapper beside it (vanilla's `would_survive` filter — oak sapling for the oaks, birch
  sapling for the birches).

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

Without the helpers — or for unattended tests, which run the game **offscreen** (no window, no
focus, no cursor grab) through the control socket:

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
