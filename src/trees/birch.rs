//! `better_forests:columnar_birch` — a very long straight birch trunk under an airy column
//! that starts low and runs up the trunk, a little wider than the old birch column.
//!
//! Config fields: `trunk_base` + random `trunk_rand` (trunk height), `crown_start` (first leaf
//! layer above the base), `crown_radius` (the body's radius). The lowest layer is a small
//! ring, the next and the two top layers narrow to radius 2, the body keeps the configured
//! radius, rim cells drop out by chance, and a ragged 3×3 cap above the trunk covers its top
//! (the centre is always a leaf).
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
        int_field("crown_radius", 1, 8, 3),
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

        // A straight trunk, and a crown from `crown_start` to the top: the lowest layer is
        // small, the next and the two top layers narrow to radius 2, the body keeps the
        // configured radius, and the rim cells drop out by chance — airy like a silver birch,
        // but a little wider than the old column.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let logs: Vec<LogCell> = (0..height).map(|dy| LogCell::y([0, dy, 0])).collect();
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for dy in crown_start.min(top)..=top {
            let from_top = top - dy;
            let layer_radius = if dy <= crown_start {
                1
            } else if dy <= crown_start + 1 || from_top <= 1 {
                2.min(radius)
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
        // A ragged cap above the trunk: the centre leaf always covers the top log's top
        // face, and the four axes stay; only corners drop out by chance.
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx != 0 && dz != 0 && context.random().next_int_bound(3) == 0 {
                    continue;
                }
                canopy.push([dx, top + 1, dz]);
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
