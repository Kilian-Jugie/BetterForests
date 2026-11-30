//! `better_forests:whitebeam` — a compact whitebeam with a low, split trunk under a domed
//! cylinder of leaves.
//!
//! Config: `top` is the highest leaf (12 gives the requested 12-block crown); `crown_radius`
//! is the body's radius; `split_base` + random `split_rand` choose where the trunk forks; and
//! `branches` + random `branch_rand` choose how many stems leave the fork (2..=4).
//!
//! The main trunk runs from the origin to the fork. Each stem leaves the fork one block out,
//! then rises vertically inside the canopy. Leaves start at the fork (2–3 blocks up), so the
//! lower trunk stays bare and the fork shows through the open underside. The crown is a ragged
//! ring at the bottom, filled discs through the body, a solid shoulder one block narrower, and
//! a single leaf at `top` — a compact cylinder with a domed top.
//!
//! Data: `whitebeam_tree.json`.
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct Whitebeam {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk or branch log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("top", 4, 32, 12),
        int_field("crown_radius", 1, 5, 3),
        int_field("split_base", 1, 16, 2),
        int_field("split_rand", 0, 4, 1),
        int_field("branches", 2, 4, 2),
        int_field("branch_rand", 0, 2, 1),
    ]
}

impl FeatureType for Whitebeam {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let top = field(context, "top")?.clamp(4, 32);
        let radius = field(context, "crown_radius")?.clamp(1, 5);
        let split_base = field(context, "split_base")?.clamp(1, 16);
        let split_rand = field(context, "split_rand")?.clamp(0, 4);
        let branches = field(context, "branches")?.clamp(2, 4);
        let branch_rand = field(context, "branch_rand")?.clamp(0, 2);

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // The fork sits at the bottom of the crown, 2–3 blocks above the ground by default.
        // The stems are distinct cardinals, shuffled so the split changes from tree to tree.
        let split_y = (split_base + context.random().next_int_bound(split_rand + 1))
            .clamp(1, (top - 3).max(1));
        let branch_count =
            (branches + context.random().next_int_bound(branch_rand + 1)).clamp(2, 4) as usize;
        let mut directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for i in (1..directions.len()).rev() {
            let j = context.random().next_int_bound((i + 1) as i32) as usize;
            directions.swap(i, j);
        }

        // A straight main trunk to the fork, one horizontal elbow for each stem, then each
        // stem rises vertically inside the crown.
        let mut logs: Vec<LogCell> = (0..=split_y).map(|dy| LogCell::y([0, dy, 0])).collect();
        for &(dx, dz) in &directions[..branch_count] {
            logs.push(if dx == 0 {
                LogCell::z([dx, split_y, dz])
            } else {
                LogCell::x([dx, split_y, dz])
            });
            for dy in (split_y + 1)..top {
                logs.push(LogCell::y([dx, dy, dz]));
            }
        }

        // A compact domed cylinder: an open ring at the fork, filled body discs, a solid
        // shoulder one block narrower than the body, then the single top leaf.
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for y in split_y..=top {
            let shoulder = y == top - 1;
            let layer_radius = if y == top {
                0
            } else if shoulder {
                radius.saturating_sub(1).max(1)
            } else {
                radius
            };
            let r2 = layer_radius * layer_radius;
            for dx in -layer_radius..=layer_radius {
                for dz in -layer_radius..=layer_radius {
                    let dist = dx * dx + dz * dz;
                    if y == top {
                        if dx == 0 && dz == 0 {
                            canopy.push([0, y, 0]);
                        }
                        continue;
                    }
                    if dist > r2 {
                        continue;
                    }
                    // Leave the fork visible through the bottom ring.
                    if y == split_y && dist == 0 {
                        continue;
                    }
                    // The body rim is ragged; the shoulder stays whole so the dome does not
                    // collapse into a spike.
                    if !shoulder
                        && dist > 0
                        && dist > r2 - 1
                        && context.random().next_int_bound(3) == 0
                    {
                        continue;
                    }
                    canopy.push([dx, y, dz]);
                }
            }
        }

        let placed = place_tree_plan(
            context,
            origin,
            self.log,
            self.leaves,
            self.replaceable,
            &logs,
            &canopy,
        );
        place_litter(context, origin, self.litter);
        Ok(placed)
    }
}
