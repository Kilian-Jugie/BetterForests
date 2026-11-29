//! BetterForests: configurable forest vegetation for Sunrise, plus walk-through leaves.
//!
//! This file is the crate map and the whole wiring. Read the module you need:
//!
//! | Module | Owns |
//! |---|---|
//! | [`config`] | the five knobs, defaults/caps, the TOML reader and its tests |
//! | [`worldgen`] | biome modifiers: unit declarations per knob and the vanilla swaps |
//! | [`trees`] | the two custom feature types (`wide_canopy_oak`, `columnar_birch`) and their shared plan → place pipeline |
//! | [`leaves`] | the `collision_shape` part that makes every leaf block passable |
//!
//! `register` below is the whole wiring: load config → register tree types → register the
//! leaf part → declare biome modifiers.
//!
//! Data lives under `data/better_forests/worldgen/`; `docs/data.md` maps
//! it. `AGENTS.md` has the build/test/verify recipe and the build quirks that cost time
//! (notably: every `random_selector` child needs a placed mirror, and `--dev-mod` is not a
//! valid test path).
//!
//! The game build is pinned in `sunrise-mod.toml` (`ba1f24e`); collision parts need a build
//! with upstream #5089/#5094 (2026-11-23+). Worldgen loads once per run: config edits and
//! worldgen changes only reach new worlds after a restart.
mod config;
mod leaves;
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
        leaves::register(r);
        worldgen::declare(r, &config);
    }
}
