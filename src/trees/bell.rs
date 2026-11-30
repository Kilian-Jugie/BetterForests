//! `better_forests:bell_canopy_oak` — a tall oak whose leaves hang in a round bell.
//!
//! Config: `trunk_base` + random `trunk_rand` (a tall trunk), `mouth_radius` (the bell's lip;
//! clamped to 2..=8), `bell_height` (layers from the lip to the crown). The crown follows a
//! round bell silhouette: an elliptical shoulder from the lip up to a wide, flat cap (at least
//! half the mouth radius). Above the cap, a ragged three-step crown (radius 3, then 2, then 1)
//! rounds the join where the trunk meets the crown, so the top does not end in a hard disc.
//! Below the lip, a ragged three-step collar (radius 3, then 2, then 1) gathers leaves around
//! the trunk, so the underside does not end in a flat ring either. Its top layer sits at the
//! lip itself: the canopy closes one block higher at the mouth, so starting the collar below
//! the lip would leave a one-block gap between the two.
//!
//! Four **branch arms** two layers above the lip (vanilla fancy-oak style, oak_log at
//! `axis: x`/`z`) reach into the bell wall: the decay BFS runs through leaves only, so without
//! them the wide, round lip would be more than six leaf steps from any log and shed. The arms
//! are inside the crown, hidden under the closed layer above the mouth; the lip itself stays
//! leaves only.
//!
//! Data: `temperate_oak_bell.json`, a child of the temperate oak selector; the ordinary
//! temperate oaks are `temperate_oak_variant_*` (the four wide-canopy forms, one block taller).
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct BellCanopyOak {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) branched_leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk or arm log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("trunk_base", 1, 32, 16),
        int_field("trunk_rand", 0, 16, 3),
        int_field("mouth_radius", 1, 8, 7),
        int_field("bell_height", 1, 16, 9),
    ]
}

impl FeatureType for BellCanopyOak {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = field(context, "trunk_base")?;
        let trunk_rand = field(context, "trunk_rand")?;
        let mouth_radius = field(context, "mouth_radius")?.clamp(2, 8);
        let bell_height = field(context, "bell_height")?.clamp(3, 16);

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let layers = bell_height.min(top + 1).max(2);
        let lip_y = top - (layers - 1);
        let mut logs: Vec<LogCell> = (0..height).map(|dy| LogCell::y([0, dy, 0])).collect();
        // Four arms two layers up keep the wide ring within six leaf steps of a log while
        // staying hidden above the closed layer over the mouth.
        if layers > 2 {
            let reach = mouth_radius.saturating_sub(3).max(1);
            for r in 1..=reach {
                logs.push(LogCell::x([r, lip_y + 2, 0]));
                logs.push(LogCell::x([-r, lip_y + 2, 0]));
                logs.push(LogCell::z([0, lip_y + 2, r]));
                logs.push(LogCell::z([0, lip_y + 2, -r]));
            }
        }

        // An elliptical shoulder from the lip (widest) to a flat cap at least half the mouth
        // radius wide: round edges, no point at the top.
        let cap = ((mouth_radius + 1) / 2).max(2);
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for layer in 0..layers {
            let y = lip_y + layer as i32;
            let t = layer as f32 / (layers - 1) as f32;
            let radius = (mouth_radius as f32 * (1.0 - t * t).sqrt()).round() as i32;
            let radius = radius.clamp(cap, mouth_radius);
            let r2 = radius * radius;
            // The lip is a three-cell ring: the mouth is open around the trunk.
            let hole = if layer == 0 {
                (radius - 3).max(0).pow(2)
            } else {
                0
            };
            for dx in -(radius as i32)..=radius as i32 {
                for dz in -(radius as i32)..=radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 || (layer == 0 && dist < hole) {
                        continue;
                    }
                    // The lip stays solid enough to read as a bell; upper rims are ragged.
                    if layer > 0 && dist > r2 - 1 && context.random().next_int_bound(3) == 0 {
                        continue;
                    }
                    canopy.push([dx, y, dz]);
                }
            }
        }
        // A ragged three-step collar rounds the underside: leaves gather around the trunk, so
        // the bell does not end in a flat ring. The top layer shares the lip's layer because
        // the canopy closes one block higher over the mouth; one layer lower would leave a
        // one-block gap against that step.
        for (drop, radius, keep) in [(0, 3, 3), (1, 2, 3), (2, 1, 3)] {
            let r2 = radius * radius;
            for dx in -(radius as i32)..=radius as i32 {
                for dz in -(radius as i32)..=radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist == 0 || dist > r2 {
                        continue;
                    }
                    if context.random().next_int_bound(keep) == 0 {
                        continue;
                    }
                    canopy.push([dx, lip_y - drop, dz]);
                }
            }
        }
        // A ragged three-step crown above the flat cap rounds the join where the trunk meets
        // the crown: radius 3, then 2, then 1, each step one layer high.
        for (dy, radius, keep) in [(1, 3, 3), (2, 2, 3), (3, 1, 2)] {
            let r2 = radius * radius;
            for dx in -(radius as i32)..=radius as i32 {
                for dz in -(radius as i32)..=radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 {
                        continue;
                    }
                    if dist > 0 && context.random().next_int_bound(keep) == 0 {
                        continue;
                    }
                    canopy.push([dx, top + dy, dz]);
                }
            }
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
