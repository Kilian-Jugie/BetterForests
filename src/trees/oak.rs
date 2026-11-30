//! `better_forests:wide_canopy_oak` — a 1-wide oak trunk under a wide, filled, ragged canopy.
//!
//! Config fields: `trunk_base` + random `trunk_rand` (trunk height), `canopy_radius` (widest
//! disc radius), `skirt` (leaf rings below the canopy). The plan is a straight trunk, four
//! 3-block branch arms at the canopy's mid layers, six canopy layers (a cap above the trunk,
//! two wide solid layers, two thinning layers, a ragged rim on the others), then the skirt.
//!
//! Data: `oak_variant_{short,medium,tall,giant}.json`, selected by `oak_height_variants.json`.
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct WideCanopyOak {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) branched_leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk or arm log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("trunk_base", 1, 32, 8),
        int_field("trunk_rand", 0, 16, 2),
        int_field("canopy_radius", 1, 8, 4),
        int_field("skirt", 0, 6, 3),
    ]
}

impl FeatureType for WideCanopyOak {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = field(context, "trunk_base")?;
        let trunk_rand = field(context, "trunk_rand")?;
        let radius = field(context, "canopy_radius")?;
        let skirt = field(context, "skirt")?;

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // The tree plan, in relative coordinates (dx, dy from origin, dz), built before any
        // placement so the leaves' decay distances can be computed exactly: a 1-wide trunk,
        // four branch arms at the canopy's mid layers, the filled canopy discs with a ragged
        // rim and a rounded underside, and the sparse skirt rings below.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let mut logs: Vec<LogCell> = (0..height).map(|dy| LogCell::y([0, dy, 0])).collect();
        for reach in 1..=3 {
            logs.push(LogCell::x([reach, height - 3, 0])); // the x arms
            logs.push(LogCell::x([-reach, height - 3, 0]));
            logs.push(LogCell::z([0, height - 4, reach])); // the z arms
            logs.push(LogCell::z([0, height - 4, -reach]));
        }
        let layers: [(i32, i32); 6] = [
            (1, radius.saturating_sub(2)), // the cap above the trunk
            (0, radius.saturating_sub(1)),
            (-1, radius),
            (-2, radius),
            (-3, radius.saturating_sub(1)), // the underside thins and rounds off
            (-4, radius.saturating_sub(2).max(1)),
        ];
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for (layer, &(from_top, layer_radius)) in layers.iter().enumerate() {
            let dy = top + from_top;
            let r2 = layer_radius * layer_radius;
            // The two widest layers fill solid; the others carry the ragged rim.
            let ragged = layer != 2 && layer != 3;
            for dx in -(layer_radius as i32)..=layer_radius as i32 {
                for dz in -(layer_radius as i32)..=layer_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 + layer_radius {
                        continue;
                    }
                    // Ragged rim: the disc's edge drops out by chance.
                    if ragged
                        && dist > r2.saturating_sub(1)
                        && context.random().next_int_bound(3) == 0
                    {
                        continue;
                    }
                    canopy.push([dx, dy, dz]);
                }
            }
        }
        // The skirt: narrow rings below the canopy's underside, hugging the trunk; the first
        // two fill, the lower ones thin out.
        for step in 0..skirt {
            let dy = top - 4 - step as i32 - 1;
            let ring_radius = if step < 2 { 2 } else { 1 };
            let r2 = ring_radius * ring_radius;
            for dx in -(ring_radius as i32)..=ring_radius as i32 {
                for dz in -(ring_radius as i32)..=ring_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 || dist < r2.saturating_sub(1) {
                        continue; // a ring, not a disc
                    }
                    if step >= 2 && context.random().next_int_bound(2) == 0 {
                        continue; // sparse
                    }
                    canopy.push([dx, dy, dz]);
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
