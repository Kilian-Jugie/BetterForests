//! `better_forests:bell_canopy_oak` — a tall oak whose leaves hang in a bell.
//!
//! Config: `trunk_base` + random `trunk_rand` (a tall trunk), `mouth_radius` (the bell's lip;
//! clamped to 2..=6 so the leaf-graph BFS can reach it), `bell_height` (layers from the lip to
//! the crown). The canopy tapers linearly from the lip to a single ring at the top; the lip
//! is a ring (the mouth is open around the trunk), the layers above close the bell, and a
//! single leaf above the trunk is the bell's knob. The trunk runs straight through the middle,
//! visible through the mouth.
//!
//! Data: `temperate_oak_bell.json`, a child of the temperate oak selector; the ordinary
//! temperate oaks are `temperate_oak_variant_*` (the four wide-canopy forms, one block taller).
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct BellCanopyOak {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) litter: BlockKey,
    /// The blocks a trunk log may replace (the `minecraft:replaceable` tag).
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("trunk_base", 1, 32, 16),
        int_field("trunk_rand", 0, 16, 3),
        int_field("mouth_radius", 1, 8, 6),
        int_field("bell_height", 1, 16, 7),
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
        let mouth_radius = field(context, "mouth_radius")?.clamp(2, 6);
        let bell_height = field(context, "bell_height")?.clamp(2, 16);

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // A straight trunk tall enough to hang the bell on, and the bell itself: a linear
        // taper from the open lip at the bottom to a single ring at the top, then the knob.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let logs: Vec<[i32; 3]> = (0..height).map(|dy| [0, dy, 0]).collect();
        let layers = bell_height.min(top + 1).max(2);
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for layer in 0..layers {
            let y = top - (layers - 1) + layer;
            // 0 at the lip, 1 at the crown: the bell narrows upward.
            let taper = layer as f32 / (layers - 1) as f32;
            let radius = (mouth_radius as f32 + (1.0 - mouth_radius as f32) * taper)
                .round() as i32;
            let radius = radius.clamp(1, mouth_radius);
            let r2 = radius * radius;
            let lip = layer == 0;
            // The lip is a ring: its mouth is open around the trunk.
            let hole = if lip { (radius - 2).max(0).pow(2) } else { 0 };
            for dx in -(radius as i32)..=radius as i32 {
                for dz in -(radius as i32)..=radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 || (lip && dist < hole) {
                        continue;
                    }
                    // The lip stays solid enough to read as a bell; upper rims are ragged.
                    if !lip && dist > r2 - 1 && context.random().next_int_bound(3) == 0 {
                        continue;
                    }
                    canopy.push([dx, y, dz]);
                }
            }
        }
        canopy.push([0, top + 1, 0]); // the bell's knob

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
