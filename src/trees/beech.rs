//! `better_forests:beech` — a tall beech with a clear trunk and a broad, round-headed crown.
//!
//! Config: `trunk_base` + random `trunk_rand` (tall trunk), `crown_start` + random
//! `crown_start_rand` (where the crown begins), and `crown_radius` (the widest body radius).
//! The crown follows a sine profile: narrow at the bottom and top, widest in the middle.
//! Two levels of spreading branch arms reach into the crown, and a ragged 3×3 cap covers the
//! top log.
//!
//! Data: `beech_tree.json`.
use mod_api::{BlockKey, DatapackField, FeatureContext, FeatureError, FeatureType};

use super::{LogCell, crowded_by_trunks, place_litter, place_tree_plan};
use crate::common::{field, int_field, on_dirt_ground};

pub(super) struct Beech {
    pub(super) log: BlockKey,
    pub(super) leaves: BlockKey,
    pub(super) branched_leaves: BlockKey,
    pub(super) litter: BlockKey,
    pub(super) replaceable: mod_api::TagKey,
}

pub(super) fn schema() -> Vec<DatapackField> {
    vec![
        int_field("trunk_base", 8, 32, 13),
        int_field("trunk_rand", 0, 8, 4),
        int_field("crown_start", 1, 24, 6),
        int_field("crown_start_rand", 0, 4, 2),
        int_field("crown_radius", 2, 8, 5),
    ]
}

impl FeatureType for Beech {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = field(context, "trunk_base")?.clamp(8, 32);
        let trunk_rand = field(context, "trunk_rand")?.clamp(0, 8);
        let crown_base = field(context, "crown_start")?.clamp(1, 24);
        let crown_rand = field(context, "crown_start_rand")?.clamp(0, 4);
        let radius = field(context, "crown_radius")?.clamp(2, 8);

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let crown_start = (crown_base + context.random().next_int_bound(crown_rand + 1))
            .clamp(1, (top - 2).max(1));

        let mut logs: Vec<LogCell> = (0..height).map(|dy| LogCell::y([0, dy, 0])).collect();

        // Two levels of spreading arms. The trunk itself supports the wide crown; the arms
        // give the lower and middle crown its wide, spreading silhouette.
        let mut directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for i in (1..directions.len()).rev() {
            let j = context.random().next_int_bound((i + 1) as i32) as usize;
            directions.swap(i, j);
        }
        let arm_levels = [crown_start + 2, top.saturating_sub(3)];
        for (level, y) in arm_levels.into_iter().enumerate() {
            if y <= crown_start || y >= top || (level == 1 && y <= arm_levels[0] + 1) {
                continue;
            }
            for &(dx, dz) in &directions {
                let reach = 2 + context.random().next_int_bound(2);
                for step in 1..=reach {
                    let pos = [dx * step, y, dz * step];
                    logs.push(if dx == 0 {
                        LogCell::z(pos)
                    } else {
                        LogCell::x(pos)
                    });
                }
                let end = [dx * reach, y, dz * reach];
                if y + 1 < top {
                    logs.push(LogCell::y([end[0], y + 1, end[2]]));
                }
            }
        }

        // A broad, round-headed crown: sine profile, narrow at the bottom and top.
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for y in crown_start..=top {
            let t = (y - crown_start) as f32 / (top - crown_start).max(1) as f32;
            let profile = (t * std::f32::consts::PI).sin();
            let layer_radius = (1.0 + (radius - 1) as f32 * profile)
                .round()
                .clamp(1.0, radius as f32) as i32;
            let r2 = layer_radius * layer_radius;
            for dx in -(layer_radius as i32)..=layer_radius as i32 {
                for dz in -(layer_radius as i32)..=layer_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 {
                        continue;
                    }
                    // Keep the rim ragged, but leave the body broad and dense.
                    if dist > 0 && dist > r2 - 1 && context.random().next_int_bound(4) == 0 {
                        continue;
                    }
                    canopy.push([dx, y, dz]);
                }
            }
        }

        // Ragged cap above the trunk: centre and axes always, corners sometimes.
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
