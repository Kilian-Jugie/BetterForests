//! The five custom tree feature types and the shared plan → place pipeline.
//!
//! All four build a **plan** first — `logs` and `canopy`, as cells relative to the origin —
//! then place it in one pass. The separation exists so the leaf-graph distances are exact:
//! vanilla sheds any leaf more than six steps from a log, so the plan's BFS drops those cells
//! before placement (survivors are also written `persistent: true`, so the canopy stands as
//! generated).
//!
//! Shared rules, applied by all types before planning:
//! - the block below the origin is dirt-tag ground (`DIRT_GROUND`, by block name: the pinned
//!   build's `block_in_tag` reads false in the decoration context);
//! - no other oak/birch/whitebeam trunk within three blocks horizontally at dy −3..=6 (the
//!   heightmap anchor no longer spaces trees, so the types enforce their own spacing).
//!
//! Placement: logs first (air or the `minecraft:replaceable` tag, each cell's own axis), then
//! leaves (air only, `distance` from the BFS, `persistent: true`), then under-tree litter in
//! the 3×3 ground columns. A blocked cell is skipped, never fatal: a dense forest's earlier
//! canopy must not strip a later tree of the rest of its shape.
//!
//! `register` resolves the block/tag keys once and registers all five types. Their config
//! schemas and shapes live in [`oak`], [`birch`], [`bell`], [`whitebeam`] and [`beech`]; data variants
//! live in `data/better_forests/worldgen/feature/`.

mod beech;
mod bell;
mod birch;
mod oak;
mod whitebeam;

use mod_api::{BlockKey, BlockUpdateFlags, FeatureContext, Registrar};
use std::collections::{HashMap, HashSet, VecDeque};

use crate::common::DIRT_GROUND;

/// One log cell of a tree plan. The axis is explicit so a vertical branch keeps its bark
/// upright even when it is offset from the trunk.
#[derive(Clone, Copy, Debug)]
pub(super) struct LogCell {
    pub(super) pos: [i32; 3],
    pub(super) axis: LogAxis,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum LogAxis {
    X,
    Y,
    Z,
}

impl LogCell {
    pub(super) fn x(pos: [i32; 3]) -> Self {
        Self {
            pos,
            axis: LogAxis::X,
        }
    }
    pub(super) fn y(pos: [i32; 3]) -> Self {
        Self {
            pos,
            axis: LogAxis::Y,
        }
    }
    pub(super) fn z(pos: [i32; 3]) -> Self {
        Self {
            pos,
            axis: LogAxis::Z,
        }
    }
}

impl LogAxis {
    fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}

/// Registers `better_forests:wide_canopy_oak`, `better_forests:columnar_birch`,
/// `better_forests:bell_canopy_oak` and `better_forests:whitebeam` with their schemas. All four
/// share the litter block and the replaceable tag; the bell grows vanilla oak blocks, the
/// whitebeam its own birch-textured log and leaves.
pub(crate) fn register(r: &mut dyn Registrar) {
    let oak_log = r.block_key("minecraft:oak_log");
    let oak_leaves = r.block_key("minecraft:oak_leaves");
    let birch_log = r.block_key("minecraft:birch_log");
    let birch_leaves = r.block_key("minecraft:birch_leaves");
    let whitebeam_log = r.block_key("better_forests:whitebeam_log");
    let whitebeam_leaves = r.block_key("better_forests:whitebeam_leaves");
    let beech_log = r.block_key("better_forests:beech_log");
    let beech_leaves = r.block_key("better_forests:beech_leaves");
    let branched_oak = r.block_key("better_forests:branched_oak_leaves");
    let branched_birch = r.block_key("better_forests:branched_birch_leaves");
    let branched_whitebeam = r.block_key("better_forests:branched_whitebeam_leaves");
    let branched_beech = r.block_key("better_forests:branched_beech_leaves");
    let litter = r.block_key("minecraft:leaf_litter");
    let replaceable = r.tag_key("minecraft:replaceable");
    r.register_feature_type(
        "wide_canopy_oak",
        oak::schema(),
        oak::WideCanopyOak {
            log: oak_log,
            leaves: oak_leaves,
            branched_leaves: branched_oak,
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
            branched_leaves: branched_birch,
            litter,
            replaceable,
        },
    );
    r.register_feature_type(
        "bell_canopy_oak",
        bell::schema(),
        bell::BellCanopyOak {
            log: oak_log,
            leaves: oak_leaves,
            branched_leaves: branched_oak,
            litter,
            replaceable,
        },
    );
    r.register_feature_type(
        "whitebeam",
        whitebeam::schema(),
        whitebeam::Whitebeam {
            log: whitebeam_log,
            leaves: whitebeam_leaves,
            branched_leaves: branched_whitebeam,
            litter,
            replaceable,
        },
    );
    r.register_feature_type(
        "beech",
        beech::schema(),
        beech::Beech {
            log: beech_log,
            leaves: beech_leaves,
            branched_leaves: branched_beech,
            litter,
            replaceable,
        },
    );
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
                    .is_some_and(|name| {
                        name == "minecraft:oak_log"
                            || name == "minecraft:birch_log"
                            || name == "better_forests:whitebeam_log"
                            || name == "better_forests:beech_log"
                    })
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
fn leaf_distances(logs: &[LogCell], canopy: &[[i32; 3]]) -> HashMap<[i32; 3], u8> {
    let members: HashSet<[i32; 3]> = canopy.iter().copied().collect();
    let mut dist: HashMap<[i32; 3], u8> = logs.iter().map(|log| (log.pos, 0u8)).collect();
    let mut queue: VecDeque<[i32; 3]> = logs.iter().map(|log| log.pos).collect();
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
            if dist.contains_key(&neighbour) || !members.contains(&neighbour) {
                continue;
            }
            dist.insert(neighbour, d);
            queue.push_back(neighbour);
        }
    }
    dist
}

/// Places the plan's logs, then its leaves at their decay distance. Leaves close to a log and
/// low in the crown have a chance to use the branched variant, so twig overlays appear near the
/// trunk and mostly at the bottom. A blocked position is skipped, not fatal. Returns whether
/// anything was placed.
fn place_tree_plan(
    context: &mut dyn FeatureContext,
    origin: [i32; 3],
    log_block: BlockKey,
    leaves: BlockKey,
    branched_leaves: BlockKey,
    replaceable: mod_api::TagKey,
    logs: &[LogCell],
    canopy: &[[i32; 3]],
) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let known_shape = flags | BlockUpdateFlags::KNOWN_SHAPE;
    let dist = leaf_distances(logs, canopy);
    let bottom = canopy.iter().map(|cell| cell[1]).min().unwrap_or(0);
    let top = canopy.iter().map(|cell| cell[1]).max().unwrap_or(bottom);
    let span = (top - bottom).max(1);
    let mut placed = false;
    for log in logs {
        let [dx, dy, dz] = log.pos;
        let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
        let state = context.state_with(log_block, &[("axis", log.axis.as_str())]);
        let free = context
            .block(pos)
            .is_some_and(|block| context.is_air(block))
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
        let pos = [
            origin[0] + cell[0],
            origin[1] + cell[1],
            origin[2] + cell[2],
        ];
        if !context
            .block(pos)
            .is_some_and(|block| context.is_air(block))
        {
            continue;
        }
        let near_trunk = logs.iter().any(|log| {
            let dx = log.pos[0] - cell[0];
            let dz = log.pos[2] - cell[2];
            dx * dx + dz * dz <= 4
        });
        let height = (cell[1] - bottom) * 100 / span;
        let chance = if height < 35 {
            62
        } else if height < 70 {
            38
        } else {
            14
        };
        let branched = near_trunk && context.random().next_int_bound(100) < chance;
        let leaf_block = if branched { branched_leaves } else { leaves };
        let d_text = d.to_string();
        // The explicit twig property makes adjacent altitudes differ; a position-hashed
        // weighted model can pick the same variant for a whole vertical stack by chance.
        let twig = (origin[1] + cell[1] + cell[0] * 3 + cell[2] * 5).rem_euclid(4);
        let twig_text = twig.to_string();
        let state = if branched {
            context.state_with(
                leaf_block,
                &[
                    ("distance", d_text.as_str()),
                    ("persistent", "true"),
                    ("waterlogged", "false"),
                    ("twig", twig_text.as_str()),
                ],
            )
        } else {
            context.state_with(
                leaf_block,
                &[
                    ("distance", d_text.as_str()),
                    ("persistent", "true"),
                    ("waterlogged", "false"),
                ],
            )
        };
        if context.set_block(pos, state, known_shape) {
            placed = true;
        }
    }
    placed
}

/// The under-tree litter, in vanilla's place_on_ground spirit: some of the 3×3 ground columns
/// around the trunk get leaf litter on their surface.
fn place_litter(context: &mut dyn FeatureContext, origin: [i32; 3], litter: BlockKey) {
    let known_shape =
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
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
            if !context
                .block(pos)
                .is_some_and(|block| context.is_air(block))
            {
                continue;
            }
            if context.random().next_int_bound(2) == 0 {
                continue;
            }
            let facing =
                ["north", "south", "east", "west"][context.random().next_int_bound(4) as usize];
            let amount = (1 + context.random().next_int_bound(2)).to_string();
            let state = context.state_with(
                litter,
                &[("facing", facing), ("segment_amount", amount.as_str())],
            );
            context.set_block(pos, state, known_shape);
        }
    }
}
