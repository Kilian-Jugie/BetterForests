//! `better_forests:columnar_birch` — a very long straight birch trunk under a narrow, airy
//! crown that starts low and runs up the trunk.
//!
//! Config fields: `trunk_base` + random `trunk_rand` (trunk height), `crown_start` (first leaf
//! layer above the base), `crown_radius` (the body's radius). The lowest and highest two
//! layers thin to a single ring, the body keeps the radius, rim cells drop out by chance, and
//! a final leaf sits above the trunk.
//!
//! Data: `birch_variant_{short,medium,tall,giant}.json`, selected by
//! `birch_height_variants.json`; the birch forests place that selector directly.
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct ColumnarBirch {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) branched_leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("trunk_base", 1, 32, 12),
        int_field("trunk_rand", 0, 16, 4),
        int_field("crown_start", 1, 32, 4),
        int_field("crown_radius", 1, 8, 2),
    ]
}

impl FeatureType for ColumnarBirch {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = field(context, "trunk_base")?;
        let trunk_rand = field(context, "trunk_rand")?;
        let crown_start = field(context, "crown_start")?;
        let radius = field(context, "crown_radius")?;

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // A straight trunk, and a crown from `crown_start` to the top: the lowest and highest
        // two layers thin to a single ring, the body keeps the configured radius, and the rim
        // cells drop out by chance — airy like a silver birch, never wide.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let logs: Vec<LogCell> = (0..height).map(|dy| LogCell::y([0, dy, 0])).collect();
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for dy in crown_start.min(top)..=top {
            let from_top = top - dy;
            let layer_radius = if from_top <= 1 || dy <= crown_start + 1 {
                1
            } else {
                radius
            };
            let r2 = layer_radius * layer_radius;
            for dx in -(layer_radius as i32)..=layer_radius as i32 {
                for dz in -(layer_radius as i32)..=layer_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 {
                        continue;
                    }
                    // The rim is ragged, and so are the thin ends: the crown stays airy.
                    if dist * 3 >= r2 && context.random().next_int_bound(3) == 0 {
                        continue;
                    }
                    canopy.push([dx, dy, dz]);
                }
            }
        }
        canopy.push([0, top + 1, 0]); // the tip above the trunk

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
