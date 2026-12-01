//! Walk-through leaves.
//!
//! [`PassableLeaves`] answers an empty `collision_shape` for every leaf block, so players and
//! mobs walk and fall straight through canopies; the look is untouched. The part subscribes to
//! `collision_shape` only and is stateless, so the client's prediction and the server agree.
//!
//! [`register`] attaches it twice by design: by the `minecraft:leaves` tag (every leaf block)
//! **and** directly to the forest family's leaf blocks and the mod's whitebeam leaves. The tag
//! route was dead before upstream #5089/#5094 (2026-11-23); the pinned build dispatches both,
//! and the duplicate answers are resolved by the dispatcher (one "attached twice" log line per
//! block).
use mod_api::{BlockPart, CollisionShapeEvent, LoopContext, Registrar};

/// Answers an empty collision shape for every leaf block. No other method: the part's one job
/// is physics, and answering only `collision_shape` keeps it off the other part paths.
struct PassableLeaves;

impl BlockPart for PassableLeaves {
    fn block_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::CollisionShape)]
    }
    fn collision_shape(&self, _context: &dyn LoopContext, event: &mut CollisionShapeEvent<'_>) {
        *event.shape = Some(mod_api::VoxelShape::empty());
    }
}

/// Attaches the part by tag and directly to the forest family's leaf blocks and the mod's
/// whitebeam leaves; see the module doc for why both routes exist.
pub(crate) fn register(r: &mut dyn Registrar) {
    r.block_part_tag("minecraft:leaves", PassableLeaves);
    for name in [
        "minecraft:oak_leaves",
        "minecraft:birch_leaves",
        "minecraft:dark_oak_leaves",
        "minecraft:pale_oak_leaves",
        "better_forests:whitebeam_leaves",
        "better_forests:beech_leaves",
        "better_forests:branched_oak_leaves",
        "better_forests:branched_birch_leaves",
        "better_forests:branched_whitebeam_leaves",
        "better_forests:branched_beech_leaves",
    ] {
        let key = r.block_key(name);
        r.block_part(key, PassableLeaves);
    }
}
