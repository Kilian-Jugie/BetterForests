//! `better_forests:whitebeam` — a compact whitebeam with a low, split trunk under a domed
//! cylinder of leaves.
//!
//! Config: `top` is the highest leaf (12 gives the requested 12-block crown); `crown_radius`
//! is the body's radius; `split_base` + random `split_rand` choose where the trunk forks; and
//! `branches` + random `branch_rand` choose how many stems leave the fork (2..=4).
//!
//! The main trunk runs from the origin to the fork. Each stem leaves the fork one or two
//! blocks out, then rises vertically inside the canopy. Leaves start at the fork (2–3 blocks
//! up), so the lower trunk stays bare and the fork shows through the open underside. The crown
//! is a narrower ragged ring at the bottom, waisted body discs, a ragged shoulder, one or two
//! side tufts and a small irregular tip at `top` — a compact, irregular dome rather than a
//! perfect cylinder.
//!
//! Data: `whitebeam_tree.json`.
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct Whitebeam {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) branched_leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk or branch log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("top", 4, 32, 12),
        int_field("crown_radius", 1, 5, 4),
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
        // stem rises vertically inside the crown. Some arms reach two blocks out and some
        // forks are therefore wider, so the split is not a perfect Y.
        let mut logs: Vec<LogCell> = (0..=split_y).map(|dy| LogCell::y([0, dy, 0])).collect();
        let mut stem_tops: Vec<(i32, i32)> = Vec::new();
        for &(dx, dz) in &directions[..branch_count] {
            let reach = if radius >= 2 && context.random().next_int_bound(3) == 0 {
                2
            } else {
                1
            };
            for step in 1..=reach {
                let pos = [dx * step, split_y, dz * step];
                logs.push(if dx == 0 {
                    LogCell::z(pos)
                } else {
                    LogCell::x(pos)
                });
            }
            let (sx, sz) = (dx * reach, dz * reach);
            for dy in (split_y + 1)..top {
                logs.push(LogCell::y([sx, dy, sz]));
            }
            stem_tops.push((sx, sz));
        }

        // A compact but irregular domed cylinder: a narrower ragged ring at the fork, body
        // discs with occasional waists, a solid shoulder, side tufts that break the circular
        // silhouette, and a small irregular top tip.
        let bottom_radius = radius.saturating_sub(1).max(1);
        let mut layer_radii: Vec<i32> = Vec::with_capacity((top - split_y + 1) as usize);
        for y in split_y..=top {
            let layer_radius = if y == top {
                0
            } else if y == top - 1 {
                radius.saturating_sub(1).max(1)
            } else if y == split_y {
                bottom_radius
            } else if context.random().next_int_bound(3) == 0 {
                radius.saturating_sub(1).max(1)
            } else {
                radius
            };
            layer_radii.push(layer_radius);
        }

        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for (index, &layer_radius) in layer_radii.iter().enumerate() {
            let y = split_y + index as i32;
            let shoulder = y == top - 1;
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
                    // The body rim is ragged; the shoulder keeps more of its edge so the dome
                    // does not collapse into a spike.
                    if dist > 0
                        && dist > r2 - 1
                        && context
                            .random()
                            .next_int_bound(if shoulder { 3 } else { 2 })
                            == 0
                    {
                        continue;
                    }
                    canopy.push([dx, y, dz]);
                }
            }
        }

        // One or two small side clumps grow out of the body, so the crown is not a perfect
        // cylinder. Each clump starts on the body rim and adds a neighbour one block out.
        let body_layers = layer_radii.len().saturating_sub(3).max(1);
        let tufts = 2 + context.random().next_int_bound(2);
        for _ in 0..tufts {
            let index = (1 + context.random().next_int_bound(body_layers as i32) as usize)
                .min(layer_radii.len() - 2);
            let y = split_y + index as i32;
            let r = layer_radii[index];
            let side =
                [(1, 0), (-1, 0), (0, 1), (0, -1)][context.random().next_int_bound(4) as usize];
            let perp = if side.0 == 0 { (1, 0) } else { (0, 1) };
            let base = [side.0 * r, y, side.1 * r];
            let out = [side.0 * (r + 1), y, side.1 * (r + 1)];
            canopy.push(base);
            canopy.push(out);
            match context.random().next_int_bound(3) {
                0 => canopy.push([out[0] + perp.0, y, out[2] + perp.1]),
                1 => canopy.push([out[0], y + 1, out[2]]),
                _ => canopy.push([base[0] + perp.0, y, base[2] + perp.1]),
            }
        }

        // Cap the top with a ragged leaf disc so the branch-stem tops are covered from above,
        // and force a leaf over every stem top even where the ragged rim would drop one.
        let cap_radius = (radius - 2).max(1);
        let cap_r2 = cap_radius * cap_radius;
        for dx in -cap_radius..=cap_radius {
            for dz in -cap_radius..=cap_radius {
                let dist = dx * dx + dz * dz;
                if dist > cap_r2 {
                    continue;
                }
                if dist > 0 && dist > cap_r2 - 1 && context.random().next_int_bound(4) == 0 {
                    continue;
                }
                canopy.push([dx, top, dz]);
            }
        }
        for (sx, sz) in stem_tops {
            canopy.push([sx, top, sz]);
        }

        let placed = place_tree_plan(
            context,
            origin,
            self.log,
            self.leaves,
            self.branched_leaves,
            self.replaceable,
            &logs,
            &canopy,
        );
        place_litter(context, origin, self.litter);
        Ok(placed)
    }
}
