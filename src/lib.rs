//! BetterForests: configurable forest vegetation for Sunrise, plus walk-through leaves.
//!
//! This file is the crate map and the whole wiring. Read the module you need:
//!
//! | Module | Owns |
//! |---|---|
//! | [`config`] | the global knobs, the per-biome/type density matrix, the TOML reader and its tests |
//! | [`worldgen`] | biome modifiers: global units, the power-of-two tree/bush units, the vanilla swaps |
//! | [`region`] | the Temperate Broadleaf Forest biome region (areas, climate points, weight) |
//! | [`trees`] | the custom tree feature types (wide-canopy oak, columnar birch, bell oak) and their shared plan → place pipeline |
//! | [`bushes`] | the leaf-bush feature type (2–3- and 5–6-leaf clusters) |
//! | [`common`] | shared feature-type helpers: config readers, schema int field, dirt-ground rule |
//! | [`leaves`] | the `collision_shape` part that makes every leaf block passable |
//!
//! `register` below is the whole wiring: load config → register feature types → register the
//! leaf part → declare biome modifiers → declare the biome region.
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

use mod_api::{Hooks, Registrar, RegistrationContext};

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
}
