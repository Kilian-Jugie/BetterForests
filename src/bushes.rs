//! `better_forests:leaf_bush` — a small cluster of persistent leaves sitting on the ground.
//!
//! Config: `min_leaves`/`max_leaves` (inclusive, clamped to 1..=8). The bush draws a count in
//! that range and builds a connected cluster: a randomized path around a 2×2 ground patch for
//! the first four leaves (2 = a pair, 3 = an L, 4 = the 2×2), then the rest on a second layer
//! over the base (5 = 2×2 + 1, 6 = 2×2 + 2). Only leaf blocks are placed; every cell must be
//! air or floor cover (grass, ferns, flowers, mushrooms or litter), and the block below the
//! origin dirt-tag ground.
//!
//! Data: `leaf_bush_small.json` (2..=3) and `leaf_bush_big.json` (5..=6); the placed features
//! `small_bush_patch` / `big_bush_patch` add them to `minecraft:forest`.
use mod_api::{
    BlockKey, BlockUpdateFlags, DatapackField, FeatureContext, FeatureError, FeatureType, Registrar,
};

use crate::common::{field, int_field, on_dirt_ground};

/// The most leaves a bush can hold: four on the ground and four above.
const MAX_LEAVES: i32 = 8;

/// The floor cover a bush leaf may replace: grass, ferns, flowers, mushrooms and litter that
/// share the spot. Unknown names in this list are harmless (they simply never match).
const REPLACEABLE: &[&str] = &[
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:leaf_litter",
    "minecraft:dandelion",
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:oxeye_daisy",
    "minecraft:cornflower",
    "minecraft:lily_of_the_valley",
    "minecraft:wither_rose",
    "minecraft:torchflower",
    "minecraft:pink_petals",
    "minecraft:wildflowers",
    "minecraft:closed_eyeblossom",
    "minecraft:open_eyeblossom",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
];

pub(crate) struct LeafBush {
    leaves: BlockKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("min_leaves", 1, MAX_LEAVES as i64, 2),
        int_field("max_leaves", 1, MAX_LEAVES as i64, 3),
    ]
}

/// Air, or one of the floor plants a bush may take the place of.
fn free(context: &mut dyn FeatureContext, pos: [i32; 3]) -> bool {
    context.block(pos).is_some_and(|block| {
        context.is_air(block)
            || context
                .metadata()
                .name(block.block())
                .ok()
                .is_some_and(|name| REPLACEABLE.contains(&name))
    })
}

impl FeatureType for LeafBush {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let min = field(context, "min_leaves")?.clamp(1, MAX_LEAVES);
        let max = field(context, "max_leaves")?.clamp(min, MAX_LEAVES);
        if !on_dirt_ground(context, origin) {
            return Ok(false);
        }
        if !free(context, origin) {
            return Ok(false);
        }

        let count = min + context.random().next_int_bound(max - min + 1);
        // The ground patch is a 2×2 loop; a random rotation makes the pair/L share the four
        // orientations without ever splitting the cluster.
        const PATCH: [(i32, i32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];
        let turn = context.random().next_int_bound(4) as usize;
        let at = |i: usize| PATCH[(turn + i) % 4];
        let mut cells: Vec<[i32; 3]> = Vec::new();
        for i in 0..count.min(4) as usize {
            let (dx, dz) = at(i);
            cells.push([dx, 0, dz]);
        }
        if count > 4 {
            // The rest go on a second layer over the base cells, each used once.
            let mut order = [0usize, 1, 2, 3];
            for i in (1..4).rev() {
                let j = context.random().next_int_bound((i + 1) as i32) as usize;
                order.swap(i, j);
            }
            for &i in order.iter().take((count - 4) as usize) {
                let (dx, dz) = at(i);
                cells.push([dx, 1, dz]);
            }
        }

        let flags = BlockUpdateFlags::NEIGHBORS
            | BlockUpdateFlags::CLIENTS
            | BlockUpdateFlags::KNOWN_SHAPE;
        let state = context.state_with(
            self.leaves,
            &[("distance", "7"), ("persistent", "true"), ("waterlogged", "false")],
        );
        let mut placed = false;
        for cell in cells {
            let pos = [origin[0] + cell[0], origin[1] + cell[1], origin[2] + cell[2]];
            if !free(context, pos) {
                continue;
            }
            if context.set_block(pos, state, flags) {
                placed = true;
            }
        }
        Ok(placed)
    }
}

/// Registers `better_forests:leaf_bush` with its schema, using oak leaves.
pub(crate) fn register(r: &mut dyn Registrar) {
    let leaves = r.block_key("minecraft:oak_leaves");
    r.register_feature_type("leaf_bush", schema(), LeafBush { leaves });
}
