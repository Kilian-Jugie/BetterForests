//! The two custom tree feature types and the shared plan → place pipeline.
//!
//! Both types build a **plan** first — `logs` and `canopy`, as cells relative to the origin —
//! then place it in one pass. The separation exists so the leaf-graph distances are exact:
//! vanilla sheds any leaf more than six steps from a log, so the plan's BFS drops those cells
//! before placement (survivors are also written `persistent: true`, so the canopy stands as
//! generated).
//!
//! Shared rules, applied by both types before planning:
//! - the block below the origin is dirt-tag ground (`DIRT_GROUND`, by block name: the pinned
//!   build's `block_in_tag` reads false in the decoration context);
//! - no other oak/birch trunk within three blocks horizontally at dy −3..=6 (the heightmap
//!   anchor no longer spaces trees, so the types enforce their own spacing).
//!
//! Placement: logs first (air or the `minecraft:replaceable` tag, `axis` from the cell), then
//! leaves (air only, `distance` from the BFS, `persistent: true`), then under-tree litter in
//! the 3×3 ground columns. A blocked cell is skipped, never fatal: a dense forest's earlier
//! canopy must not strip a later tree of the rest of its shape.
//!
//! `register` resolves the block/tag keys once and registers both types. Their config schemas
//! and shapes live in [`oak`] and [`birch`]; data variants live in
//! `data/better_forests/worldgen/feature/{oak,birch}_variant_*.json`.
mod birch;
mod oak;

use mod_api::{
    BlockKey, BlockUpdateFlags, DatapackField, DatapackFieldKind, DatapackValue, FeatureContext,
    FeatureError, Registrar,
};
use std::collections::{HashMap, VecDeque};

/// The dirt tag's common ground members, for the by-name ground check.
const DIRT_GROUND: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:mud",
    "minecraft:moss_block",
];

/// Registers `better_forests:wide_canopy_oak` and `better_forests:columnar_birch` with their
/// schemas. Both share the litter block and the replaceable tag; only the log and leaves differ.
pub(crate) fn register(r: &mut dyn Registrar) {
    let oak_log = r.block_key("minecraft:oak_log");
    let oak_leaves = r.block_key("minecraft:oak_leaves");
    let birch_log = r.block_key("minecraft:birch_log");
    let birch_leaves = r.block_key("minecraft:birch_leaves");
    let litter = r.block_key("minecraft:leaf_litter");
    let replaceable = r.tag_key("minecraft:replaceable");
    r.register_feature_type(
        "wide_canopy_oak",
        oak::schema(),
        oak::WideCanopyOak {
            log: oak_log,
            leaves: oak_leaves,
            litter,
            replaceable,
        },
    );
    r.register_feature_type(
        "columnar_birch",
        birch::schema(),
        birch::ColumnarBirch {
            log: birch_log,
            leaves: birch_leaves,
            litter,
            replaceable,
        },
    );
}

/// One integer field of a custom tree's config, or the error for a malformed entry.
fn tree_field(context: &dyn FeatureContext, name: &str) -> Result<i32, FeatureError> {
    match context.config().get(name) {
        Some(DatapackValue::Int(value)) => Ok(*value as i32),
        _ => Err(FeatureError::new(std::io::Error::other(format!(
            "{name} was not decoded"
        )))),
    }
}

/// Vanilla's ground rule: the block below the trunk is dirt-tag ground. (The pinned build's
/// `block_in_tag` answers false for everything in the decoration context, so the check goes by
/// block name over the dirt tag's common members.)
fn on_dirt_ground(context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
    let below = [origin[0], origin[1] - 1, origin[2]];
    context
        .block(below)
        .and_then(|state| context.metadata().name(state.block()).ok())
        .is_some_and(|name| DIRT_GROUND.contains(&name))
}

/// The spacing rule: another tree's trunk within three blocks horizontally (at any of the
/// heights the neighbouring tree could occupy) crowds this anchor out. The frozen terrain
/// anchor removed the heightmap's own spacing, so each custom type enforces its own — trunks
/// stay 1-wide and apart at any density.
fn crowded_by_trunks(context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
    for dx in -3..=3 {
        for dz in -3..=3 {
            if dx == 0 && dz == 0 {
                continue;
            }
            for dy in -3..=6 {
                let probe = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if context
                    .block(probe)
                    .and_then(|state| context.metadata().name(state.block()).ok())
                    .is_some_and(|name| name == "minecraft:oak_log" || name == "minecraft:birch_log")
                {
                    return true;
                }
            }
        }
    }
    false
}

/// The decay pass: vanilla sheds any leaf more than six leaf-graph steps from a log (the graph
/// runs through leaves only). The plan's distances are computed exactly, so a leaf that would
/// shed is simply never placed; the rest are placed at their true distance and stand.
fn leaf_distances(logs: &[[i32; 3]], canopy: &[[i32; 3]]) -> HashMap<[i32; 3], u8> {
    let mut dist: HashMap<[i32; 3], u8> = logs.iter().map(|cell| (*cell, 0u8)).collect();
    let mut queue: VecDeque<[i32; 3]> = logs.iter().copied().collect();
    while let Some(cell) = queue.pop_front() {
        let d = dist[&cell] + 1;
        let [dx, dy, dz] = cell;
        for neighbour in [
            [dx + 1, dy, dz],
            [dx - 1, dy, dz],
            [dx, dy + 1, dz],
            [dx, dy - 1, dz],
            [dx, dy, dz + 1],
            [dx, dy, dz - 1],
        ] {
            if dist.contains_key(&neighbour) || !canopy.contains(&neighbour) {
                continue;
            }
            dist.insert(neighbour, d);
            queue.push_back(neighbour);
        }
    }
    dist
}

/// Places the plan's logs, then its leaves at their decay distance. A blocked position is
/// skipped, not fatal. Returns whether anything was placed.
fn place_tree_plan(
    context: &mut dyn FeatureContext,
    origin: [i32; 3],
    log: BlockKey,
    leaves: BlockKey,
    replaceable: mod_api::TagKey,
    logs: &[[i32; 3]],
    canopy: &[[i32; 3]],
) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let known_shape = flags | BlockUpdateFlags::KNOWN_SHAPE;
    let dist = leaf_distances(logs, canopy);
    let mut placed = false;
    for &[dx, dy, dz] in logs {
        let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
        let axis = if dz == 0 && dx == 0 {
            "y"
        } else if dz == 0 {
            "x"
        } else {
            "z"
        };
        let state = context.state_with(log, &[("axis", axis)]);
        let free = context.block(pos).is_some_and(|block| context.is_air(block))
            || context.block_in_tag(pos, replaceable) == Some(true);
        if free && context.set_block(pos, state, flags) {
            placed = true;
        }
    }
    for cell in canopy {
        let Some(d) = dist.get(cell).copied() else {
            continue; // unreachable or beyond six steps: would shed
        };
        if d > 6 {
            continue;
        }
        let pos = [origin[0] + cell[0], origin[1] + cell[1], origin[2] + cell[2]];
        if !context.block(pos).is_some_and(|block| context.is_air(block)) {
            continue;
        }
        let d_text = d.to_string();
        let state = context.state_with(
            leaves,
            &[("distance", d_text.as_str()), ("persistent", "true"), ("waterlogged", "false")],
        );
        if context.set_block(pos, state, known_shape) {
            placed = true;
        }
    }
    placed
}

/// The under-tree litter, in vanilla's place_on_ground spirit: some of the 3×3 ground columns
/// around the trunk get leaf litter on their surface.
fn place_litter(context: &mut dyn FeatureContext, origin: [i32; 3], litter: BlockKey) {
    let known_shape = BlockUpdateFlags::NEIGHBORS
        | BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::KNOWN_SHAPE;
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let x = origin[0] + dx;
            let z = origin[2] + dz;
            // The floor under the canopy: the heightmap that skips leaves.
            let Some(surface) =
                context.height(mod_api::HeightmapType::MotionBlockingNoLeaves, x, z)
            else {
                continue;
            };
            if context
                .block([x, surface, z])
                .and_then(|state| context.metadata().name(state.block()).ok())
                .is_none_or(|name| !DIRT_GROUND.contains(&name))
            {
                continue; // the ground under the litter must be dirt-tag
            }
            let pos = [x, surface + 1, z];
            if !context.block(pos).is_some_and(|block| context.is_air(block)) {
                continue;
            }
            if context.random().next_int_bound(2) == 0 {
                continue;
            }
            let facing = ["north", "south", "east", "west"]
                [context.random().next_int_bound(4) as usize];
            let amount = (1 + context.random().next_int_bound(2)).to_string();
            let state = context.state_with(
                litter,
                &[("facing", facing), ("segment_amount", amount.as_str())],
            );
            context.set_block(pos, state, known_shape);
        }
    }
}

/// One integer field of a tree's data schema, with its default.
fn int_field(name: &'static str, min: i64, max: i64, default: i64) -> DatapackField {
    DatapackField::with_default(name, DatapackFieldKind::Int { min, max }, DatapackValue::Int(default))
}
