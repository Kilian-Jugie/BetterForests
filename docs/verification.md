# Verification

Measured results and the unattended test recipe. Paths assume the workspace layout
(`mods/better_forests`, prepared resources in `mods/.resources/dev26.3`, the mod tool on
`PATH`). `../AGENTS.md` explains why `--dev-mod` is not a test path.

## Offscreen recipe

The tool stages a ready install under `target/sunrise-mod/run/app` (refreshed by
`cargo sunrise-mod run` or `build`). Launch it **offscreen** — no window, no focus, no cursor
grab — through the control socket:

```sh
sunrise-ctl launch --world W --seed 7 --creative --offscreen --wait \
    --game target/sunrise-mod/run/app/sunrise-client --resources <prepared folder>
sunrise-ctl state            # player position, on_ground, and more
sunrise-ctl command "tp @s X Y Z"
sunrise-ctl quit
```

Save analyses read the region files with `tools/world_compare.py` from the game checkout
(`cargo sunrise-mod run` keeps saves under `target/sunrise-mod/run/game/saves/`).

## Beech texture fix (0.1.58)

The bark was remapped from steel gray to dark brown: side range `(73,51,34)`–`(93,66,45)`
(base `(86,61,41)`, mean luma 65), end grain outer bark `(64,45,30)` with rings
`(95,68,46)`–`(113,81,55)`. A 4×4 side preview and an in-game 12×16 bark wall show the same
wrapped stroke pattern with no tile seam.

`beech_leaves.png` is now **244/256 opaque** (was **83/256**), with its 12 one-pixel cutouts
strictly interior (rows/columns 1–14). 3×3 and 4×4 tiled previews show no edge holes or seam
lines. In game, a 24×16 persistent leaf wall was checked at 1–6 blocks; the alternating leaf
rows run continuously across block edges and the canopy reads dense rather than sparse.

The branched beech twig overlay was repainted olive-brown to match the darker bark. The test
client was quit; no live `sunrise-client` process remained.

## Beech trees (0.1.57)

The temperate biome gains `better_forests:beech`, a tall beech with a sine-profile round crown
(radius up to 5, 9 wide), two levels of spreading branch arms and a 3×3 top cap. The trunk is
13–17 long with a 6–8 block clear stem. Its smooth steel-gray log and alternating
toothed/parallel-veined shiny green leaves are new blocks, with a branched variant/tint overlay
and the same twig-property rotation scheme. Default density is 8 attempts/chunk (birch: 2).

Seed-7 world: 4 544 beech logs / 32 507 beech leaves, **81 full crowns** vs **77 birch trunk
runs** region-wide. An isolated tree: 14-log trunk, crown radii 1/3/4/5/5/4/3, 9 cap leaves at
y=top+1; top log covered. The test client was quit.

## Wider birch and covered top (0.1.56)

The birch body radius is now 3 (7 wide) instead of 2; the lowest layer is radius 1, the next
and two top layers radius 2, and a ragged 3×3 cap sits above the trunk. The cap's centre leaf
is forced, so the top log's top face is always covered, and its four axes stay while only
corners drop by chance. An isolated medium birch measured a 12-log trunk, radius-3 body,
radius-2 top layers, and 8 cap leaves at y=top+1; the test client was quit.

## Branched leaf stick drops (0.1.55)

Add a second loot pool to all three branched leaves: when the break is not by shears or silk
touch, drop a uniform **0–2 sticks** with explosion decay. Shears/silk touch still drops the
branched leaf block. Six `/loot spawn … mine` calls dropped 2, 2, 1, 2, 0 and 2 sticks; the
test client was quit.

## Visible twig UV variants (0.1.54)

The 0.1.53 `twig` property was correct, but the blockstate's whole-cube `y` rotations were
visually invariant: the four side faces share the same overlay texture, so rotating the cube
only swaps which identical face is visible. Replace them with four models whose overlay faces
have UV rotation 0/90/180/270; the base leaf cube is unchanged. The four `twig` states now look
different in game (checked side by side); vertical stacks still cycle, no textures/atlas texels
were added, and the test client was quit.

## Altitude-aware twig variants (0.1.53)

Replace the position-hashed weighted rotations with an explicit `twig` enum property (0..3,
default 0) on each branched leaf block. Its blockstate maps `twig=0..3` to `y` rotations
0/90/180/270; worldgen sets the value from `(origin_y + leaf_y + 3*x + 5*z) mod 4`. A vertical
stack now cycles 1/2/3/0 instead of possibly reusing the same weighted choice. An isolated
whitebeam had 79 branched leaves split 13/27/20/19 across twig 0..3, with consecutive y values
changing every layer. No textures/atlas texels added; the test client was quit.

## Twig rotation variants (0.1.52)

Each branched leaf blockstate now has four equal-weight `y` rotations (0/90/180/270) of the
same model, so the twig overlay direction varies per block position with no new textures or
atlas texels. The weighted variants loaded without model errors in a 30-frame offscreen run;
the item model and placement are unchanged.

## Branched leaf items and full-face overlays (0.1.51)

The twig overlay now covers the top and bottom faces too, not just the four sides. The three
branched leaf blocks are no longer itemless: each has a block item and item model with the
matching leaf tint, so creative middle-click/pick-block now gives the branched block (before,
the worldgen-only declaration had no item to pick). Loot tables drop the branched block with
shears or silk touch. The overlay colour/spread and placement are unchanged.

## Subtler twig overlays (0.1.50)

The branch overlays are now sparse single-pixel fragments spread over the whole 16×16 tile;
coordinates wrap at the edges, so they tile with adjacent branched leaves. Colours are mixed
between each log bark and its leaf green (birch leans further toward the leaves), and the
brightness highlights are reduced. Placement/model/counts are unchanged; the 4×4 tiled
previews for all three woods were checked.

## Branched leaf variants (0.1.49)

All custom trees now place `branched_{oak,birch,whitebeam}_leaves` on inner leaves within
2 blocks horizontally of a log; the chance is 62% / 38% / 14% in the lower / middle / upper
height bands. The variants use a two-cube model: tinted normal leaves plus an untinted
log-coloured twig overlay on the four sides. They have no items, are in `#minecraft:leaves`,
keep the empty collision shape/passable Part, and their loot tables drop normal leaves with
shears/silk touch.

A seed-7 generated world counted 42 075 branched oak leaves, 1 983 branched birch and 4 095
branched whitebeam. An isolated whitebeam: 98 branched of 332 leaves (29.5%); the bottom
layers held 64 branched vs 71 normal leaves, while the top three layers had 4 branched vs 57
normal. The twig overlays rendered in game; the test client was quit afterwards.

## Subtle square end grain (0.1.48)

Lower the end-grain ring contrast: the alternating square rings now use `RING_LIGHT`
(139,103,67) and `RING_DARK` (127,94,62), close enough that the square pattern is subtle
rather than a strong checker. The dark border and 2×2 pith remain as the bark edge and centre.
Generator and `docs/textures.md` are updated; side texture/leaves unchanged.

## Square end grain and a darker pass (0.1.47)

The log top is now a square, oak-like end grain: concentric Chebyshev rings with a small dark
2×2 pith, replacing the circular rings. The bark palette was darkened a little to `BASE`
(133,98,64), `DARK` (101,74,46), `LIGHT` (155,120,79), `GREEN` (88,105,64), and the leaf
tint from `0xFF55743C` to `0xFF4E6A37` (block and item). The side pattern, seamless tiling
and 4×4 preview are otherwise unchanged.

## Warmer bark and texture workflow (0.1.46)

The bark pattern is unchanged; the palette is slightly warmer/more brown (`BASE`
(141,104,68), `DARK` (108,79,49), `LIGHT` (164,128,84), `GREEN` (94,112,68)). The log
textures now have a reproducible generator, `tools/generate_whitebeam_log.py`, and a workflow
page, `docs/textures.md`. The 4×4 tiled preview was checked; the model paths are unchanged.

## Seamless light-brown whitebeam bark (0.1.45)

Reworked the log side: a light-brown base, 34 short and 12 longer one-pixel vertical strokes
for relief, and small green flecks spread over a jittered 4×4 grid instead of one large patch.
The base shades and stroke positions are periodic/wrapped, so the 16×16 side tiles without a
seam vertically along the trunk (and horizontally around it). The top is light-brown end grain
with soft rings and sparse green flecks. The 4×4 tiled preview was checked, then the column in
game.

## Darker leaves and brown log textures (0.1.44)

The leaf pattern is unchanged; the block and item tint darkens from `0x80A755` to
`0x55743C`, so the pale texture reads as a dark whitebeam green. The logs now use dedicated
16×16 `whitebeam_log.png` (smooth dark-brown bark with pale tan patches and muted green
lichen) and `whitebeam_log_top.png` (soft end-grain rings with a little green at the rim); the
models point at those textures instead of the birch log. Verified in game with a placed tree.

## Whitebeam top cap and dedicated leaf texture (0.1.43)

The top now has a ragged 5-wide leaf disc at `top`, with a leaf forced over every branch-stem
top. The isolated tree's top layer holds 12 leaves over the three stem logs at y=11, so the
stem tops are covered from above; the highest leaf is still at 12.

The leaves use a new 16×16 texture, `assets/better_forests/textures/block/whitebeam_leaves.png`:
a different scatter of small separated leaves in pale shades (mostly 222–255, with a few
184–202 shadows; birch's are 112–183). It still uses the fixed birch-green tint
(`0xFF80A755`), so the in-game leaves read noticeably lighter/whiter than birch rather than
taking the biome foliage colour. Isolated tree: 377 leaves / 33 logs, leaf distances 1..5.

## Whitebeam width, frequency and birch tint (0.1.42)

The crown body is now radius 4 (**9 wide** at the axes; the base and shoulder are 7 wide, side
tufts reach 11). The default density is **2 attempts/chunk** in the temperate biome, up from 1.

The leaf tint changed from `VanillaTint::Foliage` (the biome's foliage colour, which was
greener/darker) to `VanillaTint::Constant(0xFF80A755)` — the same `Tint::Constant(0x80A755)`
the vanilla mesher uses for birch leaves. The whitebeam leaves now read like birch leaves
instead of taking the biome tint.

Fresh seed-7 world: **1 244 whitebeam logs / 14 118 leaves**, 86 log components clustering into
**60 trees** (32 complete 12-block crowns), against **80 birch trunk runs** in the same
temperate biome. The isolated tree had 365 leaves / 34 logs, top 12, distances 1..5. The
collision fix from 0.1.41 is unchanged (whitebeam and birch walls both move the player 6.43).

## Whitebeam collision fix and irregular crown (0.1.41)

A code-declared block's collision Part alone did not reach the client's movement prediction:
walking into a whitebeam-leaf wall stopped at z=2.79 while a birch-leaf wall let the player
through (both from z=0.5). The block declaration now carries an empty `collision_shapes` entry
(plus the Part); the same wall test moves the player 6.43 blocks for **both** whitebeam and
birch leaves.

The crown was too regular, so it now has a 5-wide ragged base, body discs that waist 1 in 3,
rim cells dropped 1 in 2, branch arms that reach one or two blocks, two or three side tufts,
a ragged shoulder and a 2–3-leaf tip. An isolated tree on a platform: 34 logs / 164 leaves,
the top leaf at 12, every leaf at distance 1..4 from a log.

Fresh seed-7 world: **812 whitebeam logs / 4 359 leaves**, 51 log components clustering into
**37 trees** (21 complete 12-block crowns), against **80 birch trunk runs** in the same
temperate biome. The one-attempt-per-chunk density is unchanged.

## Whitebeam (0.1.40)

The whitebeam's blocks are code declarations: `better_forests:whitebeam_log` and
`whitebeam_leaves` copy `minecraft:birch_log`/`birch_leaves`, and their models reference the
birch textures. The leaves get `VanillaTint::Foliage`; `/give` accepts both block items. A
survival fall through a 5×5 whitebeam-leaf platform from y=146 landed at y=53, so the leaves
are walk-through like the other canopies.

An isolated `place feature better_forests:whitebeam_tree 0 120 0` on a platform:

- 31 logs: a 3-log bare lower trunk (y=120..122), the fork at y=123 with 3 stems rising
  through y=124..131; body leaves y=123..130 at radius 3 (7 wide), a solid radius-2 shoulder at
  y=131, and one top leaf at y=132 — **12 above the base**.
- 206 leaves at distance 1..4 from a log; all persistent.

In the seed-7 fresh world (default config): **810 whitebeam logs and 6 227 whitebeam leaves**,
clustering into **39 trees** (50 log components; 21 are complete 12-block crowns), against
**76 birch trunk runs in the same temperate biome**. Every whitebeam log sits in the temperate
biome (the other matrix biomes default to 0); one whitebeam attempt per chunk against birch's
two. So the tree is common but less frequent than birch.

## Tree replacement check (0.1.30)

Fresh world, default config. Every leaf the mod places is `persistent=true`; vanilla tree
models are not. In the saved regions:

- `minecraft:forest`: all oak/birch leaves `persistent=true`; trunk heights in the custom
  bands (oaks 6..14, birches 10..22).
- `minecraft:birch_forest`: custom birches only, 10..22; no vanilla 5..7 birches.
- The only `persistent=false` leaves were in untouched biomes (plains, taiga, beach).

## Leaf bushes (0.1.32)

Bush leaves are the only oak leaves written `persistent=true` at `distance=7`; the tree types
place 1..6 (the decay BFS drops anything further) and vanilla leaves are `persistent=false`.
That makes them countable exactly. In the seed-7 world, forest chunks hold a median of **6
bushes** (count 8 small + 4 big attempts); the cluster sizes are the intended **2..3** (448
clusters) and **5..6** (204); the rest are single leaves on slopes and adjacent bushes that
merged in the count. The region-at-a-time counter peaks at **220 MiB** RSS.

## Per-biome, per-type matrix (0.1.33)

Matrix values are attempts per chunk; each shipped unit is a power of two. Default seed-7 run:
the forest saved **318 oak trunks and 54 birch trunks** (8/2 attempts, realised ~85/15) and
the default 8 + 4 bushes; `birch_forest` (at 757,−230) saved **305 birch logs** and no custom
oaks (the 22 oak logs there are border arms of forest oaks). Override run
(`[forest] oak_trees=30, birch_trees=0, small_bushes=0, big_bushes=0`, all other matrix rows
0, global knobs 0): the forest saved **524 oak trunks, zero birch logs and zero bush leaves**
— the matrix rows are independent and 0 turns a type off. Attempt shares are not realised
shares: the wide-canopy oaks fail their spacing/ground checks more often than the narrow
birches.

## Temperate Broadleaf Forest biome (0.1.34)

The first biome region (`src/region.rs`, weight 10) introduces
`better_forests:temperate_broadleaf_forest` (a copy of vanilla forest with the mod's matrix
row) into the Overworld. In a seed-7 world the new biome held **290 880 biome cells across
227 of 493 chunks**, with **392 oak / 59 birch trunk runs** and **1 121 bush clusters**; the
spawn was inside it (`/locate biome` reported 0 blocks). Vanilla-owned areas kept
`minecraft:forest` (56 oak / 11 birch runs). The biome is in `minecraft:is_forest` — tested in
game with `execute if biome <pos> #minecraft:is_forest` — and its display name comes from
`assets/better_forests/lang/en_us.json`.

## Temperate oaks and the first bell (0.1.35)

The temperate biome gets its own oak family (`temperate_oak_variants`): the four forest
variants **one block taller** — trunk heights 7..15 in the saved world, against 6..14 in the
forest biome — plus a rare **bell** (`bell_canopy_oak`, 2% of oak attempts; superseded by the
rounder, more frequent 0.1.36 bell below). In the seed-7
world: 13 bell trunks of heights 16..19; every one has the knob leaf above the trunk and an
open mouth (31–48 of the 48 mouth cells air at the lip). The lip is a flared ring at
`top-6`; dense neighbours clip some of its corners, but the taper + hollow lip reads as a
bell. A side slice of one bell (L trunk, * leaves, . air):

```
83 .......*.......
82 ......*L.......
81 .....**L*......
80 .....**L*......
79 ...****L*......
78 ...****L***....
77 ..*****L***....
76 ..**...L.******   <- the lip; the mouth is open around the trunk
75 **.....L.******
```

## Rounder, more frequent bells (0.1.36)

The bell chance rose to **8% of oak attempts** and its crown became a round bell: an
elliptical shoulder, a flat two-layer cap, and four hidden branch logs at lip+2. In the seed-7
world there are **32 bells** (against 13 before). An isolated test tree placed on a platform
(shadowed from neighbour canopies) had an **18 trunk**, a lip of radius 7 with **44 of the 48**
inner cells open (the four corners of the 7×7 are leaves), and crown radii by layer
**7,7,7,6,6,5,5,4,4** — two radius-4 layers make the flat cap. The arms are 16 logs (four
directions × 1..4) at the layer above the closed mouth; every leaf is at distance 1..6 and
persistent, so the wide rim neither sheds nor needs player support.

## Natural crown join (0.1.37)

The flat cap now gets a **ragged three-step crown** above it: radius 3 at `top+1` (non-centre
cells dropped 1 in 3), radius 2 at `top+2` (same), and radius 1 at `top+3` (corners dropped 1
in 2). This rounds the join where the trunk meets the crown, so the bell no longer ends in a
hard flat disc. The tip leaves stay within the six-step decay bound (the trunk top is one to
three steps below them). In an isolated placed tree: cap radius 4 at `top`, crown radii 3/2/1
above it, and every leaf at distance 1..6.

## Rounded underside (0.1.38)

Below the lip, a ragged three-step collar gathers leaves around the trunk: radius 3 at
`lip-1`, radius 2 at `lip-2`, and radius 1 at `lip-3`, with cells dropped 1 in 3. The bottom
now tapers down toward the trunk instead of ending in one flat ring. The collar leaves are
1–3 steps from the trunk, so they stay supported; the outer lip and mouth are unchanged. In an
isolated placed tree (19 trunk): lip radius 7 at `lip`, collar radii 3/2/1 at `lip-1/-2/-3`
(21/11/2 leaves), and every leaf at distance 1..6. (Superseded by 0.1.39, which raises the
collar to meet the mouth step.)

## Collar meets the mouth step (0.1.39)

The canopy closes one block above the lip over the mouth, so the 0.1.38 collar, starting at
`lip-1`, left the mouth layer of air between the collar and the closed centre — a one-block
gap. The collar now starts at the lip: radius 3 at `lip`, radius 2 at `lip-1`, radius 1 at
`lip-2`, still ragged. Its top layer is adjacent both to the lip ring and to the closed layer
above, so the join has no systematic gap. In an isolated placed tree (19 trunk): 103 leaves at
the lip layer (88 lip + 15 collar), 7 at `lip-1`, 4 at `lip-2`, and every leaf at distance
1..6.

## Measured results (seed 7, same spawn, 841 chunks, counted from the saved regions)

Blocks in sections whose biome palette holds a forest biome (the area holds only `forest` of
the family — no dark_forest, birch, pale_garden or dappled). The oak run keeps the other knobs
at vanilla (`1 / 0 / 1`), so the tree swap is isolated:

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

- `2/2/2`: short and tall grass realize ≈575–590 plants per unit; the rest of each unit's
  attempts lose to vanilla's air filter. Leaf litter realizes least: vanilla's trees already
  litter the forest floor, so most extra attempts find no air above a grass block.
- `0/0/0`: the grass patches are gone — the 304 left are non-forest cells (plains, river) of
  mixed sections, which the mod never touches. Leaf litter is unchanged here because the only
  vanilla litter patch in the family is dark_forest's, absent from this area; forest's 12 879
  is baked into its tree feature, which no data file can reach.
- Tall grass's vanilla 34 sits in mixed sections' non-forest cells and never moves.
- Sections without a forest biome stayed identical to vanilla's; small residuals elsewhere are
  vanilla's own run-to-run decoration noise (grass follows the order chunks finish — see
  `tools/world_compare.py` in the game checkout).
- Data-model detail learned on the way: this build's `random_selector` expansion resolves its
  entries through the **placed** feature table, so every custom configured feature carries a
  placed wrapper beside it (vanilla's `would_survive` filter — oak sapling for the oaks, birch
  sapling for the birches).
