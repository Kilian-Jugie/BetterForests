//! BetterForests: configurable forest vegetation for Sunrise, plus walk-through leaves.
//!
//! This file is the crate map and the whole wiring. Read the module you need:
//!
//! | Module | Owns |
//! |---|---|
//! | [`config`] | the global knobs, the per-biome/type density matrix, the TOML reader and its tests |
//! | [`worldgen`] | biome modifiers: global units, the power-of-two tree/bush units, the vanilla swaps |
//! | [`region`] | the Temperate Broadleaf Forest biome region (areas, climate points, weight) |
//! | [`trees`] | the custom tree feature types (wide-canopy oak, columnar birch, bell oak, whitebeam) and their shared plan → place pipeline |
//! | [`bushes`] | the leaf-bush feature type (2–3- and 5–6-leaf clusters) |
//! | [`common`] | shared feature-type helpers: config readers, schema int field, dirt-ground rule |
//! | [`leaves`] | the `collision_shape` part that makes every leaf block passable |
//!
//! `register` below is the whole wiring: load config → register feature types → register the
//! leaf part → declare biome modifiers → declare the biome region. The `blocks` hook declares
//! the whitebeam log/leaves and the client tint hook gives those leaves the foliage colour.
//!
//! Data lives under `data/better_forests/worldgen/`; `docs/data.md` maps
//! it. `AGENTS.md` has the build/test/verify recipe and the build quirks that cost time
//! (notably: every `random_selector` child needs a placed mirror, and `--dev-mod` is not a
//! valid test path).
//!
//! The game build is pinned in `sunrise-mod.toml` (`ba1f24e`); collision parts need a build
//! with upstream #5089/#5094 (2026-11-23+). Worldgen loads once per run: config edits and
//! worldgen changes only reach new worlds after a restart.
mod bushes;
mod common;
mod config;
mod leaves;
mod region;
mod trees;
mod worldgen;

use mod_api::{
    Block, BlockShapes, BlockStateProperty, BlocksEvent, Hooks, RegisterBlockTintSourcesEvent,
    Registrar, RegistrationContext, VanillaTint,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let config = config::load(cx);
        trees::register(r);
        bushes::register(r);
        leaves::register(r);
        worldgen::declare(r, &config);
        region::register(r);
    }

    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        // The whitebeam's blocks copy vanilla birch behaviour; the log model points at the birch
        // log textures and the leaves use the new whitebeam texture. The branched leaves are
        // pickable leaf blocks with an untinted twig overlay. Declare every leaf's collision empty on the block declaration itself: the Part below
        // also covers tagged leaves, but a code-declared block's client prediction needs the
        // empty shape in its own block table.
        let leaves = [
            "better_forests:whitebeam_leaves",
            "better_forests:beech_leaves",
            "better_forests:branched_oak_leaves",
            "better_forests:branched_birch_leaves",
            "better_forests:branched_whitebeam_leaves",
            "better_forests:branched_beech_leaves",
        ];
        for (id, template) in [
            ("better_forests:whitebeam_log", "minecraft:birch_log"),
            ("better_forests:whitebeam_leaves", "minecraft:birch_leaves"),
            ("better_forests:beech_log", "minecraft:birch_log"),
            ("better_forests:beech_leaves", "minecraft:birch_leaves"),
            ("better_forests:branched_oak_leaves", "minecraft:oak_leaves"),
            (
                "better_forests:branched_birch_leaves",
                "minecraft:birch_leaves",
            ),
            (
                "better_forests:branched_whitebeam_leaves",
                "minecraft:birch_leaves",
            ),
            (
                "better_forests:branched_beech_leaves",
                "minecraft:birch_leaves",
            ),
        ] {
            let mut block = Block::new(id, template);
            if id.starts_with("better_forests:branched_") {
                block.state_properties.insert(
                    "twig".into(),
                    BlockStateProperty::Enum {
                        values: vec!["0".into(), "1".into(), "2".into(), "3".into()],
                    },
                );
                block.default_state.insert("twig".into(), "0".into());
            }
            if leaves.contains(&id) {
                block.collision_shapes = Some(BlockShapes {
                    properties: Vec::new(),
                    values: BTreeMap::new(),
                    default: Some(Vec::new()),
                });
            }
            if let Err(error) = event.register(block) {
                log::error!("better_forests: block {id} refused: {error:?}");
            }
        }
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        // The pale whitebeam leaf texture is tinted a darker green than birch (0x4E6A37), so the
        // whitebeam reads dark while keeping its own silvery leaf pattern. The branched leaves
        // use the same leaf tints; their twig overlay has no tintindex and keeps log colours.
        event.sources.register(
            vec![VanillaTint::Constant(0xFF4E6A37).into()],
            vec![
                "better_forests:whitebeam_leaves".into(),
                "better_forests:branched_whitebeam_leaves".into(),
            ],
        );
        event.sources.register(
            vec![VanillaTint::Constant(0xFF5F9A45).into()],
            vec![
                "better_forests:beech_leaves".into(),
                "better_forests:branched_beech_leaves".into(),
            ],
        );
        event.sources.register(
            vec![VanillaTint::Foliage.into()],
            vec!["better_forests:branched_oak_leaves".into()],
        );
        event.sources.register(
            vec![VanillaTint::Constant(0xFF80A755).into()],
            vec!["better_forests:branched_birch_leaves".into()],
        );
    }
}
