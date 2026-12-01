//! Biome modifiers: the only place the config and vanilla's placed features meet.
//!
//! The global knobs map to **vanilla-worth unit** placed features — one unit is one copy of
//! vanilla's placement shape with a fraction of its count:
//!
//! | Knob | Units (data files) | Applied to |
//! |---|---|---|
//! | `grass` | `forest_unit_N`, `flower_unit_N` | forest family / flower forest |
//! | `tall_grass` | `tall_unit_N` | forest family (+ flower forest) |
//! | `leaf_litter` | `litter_unit_N` | forest family (+ flower forest) |
//! | `fallen_trunks` | `fallen_unit_N` | forest, flower forest |
//!
//! The **tree/bush matrix** (`config.biomes`) is different: each value is **attempts per
//! chunk**, and its units are **powers of two** (`oak_unit_1` … `oak_unit_32`), so the binary
//! decomposition of any 0..=63 is exact. The five biomes are those whose vanilla trees the mod
//! replaces plus the mod's own temperate biome: vanilla's feature goes out unconditionally,
//! and the configured oak/birch/whitebeam/bush attempts of that biome go in. Dappled forest,
//! dark forest and pale garden keep their vanilla trees. The game applies **every addition
//! before every removal**, so declaration order does not matter; the bushes still run after
//! the trees so they fill the floor the trees left free. `docs/data.md` maps the files;
//! `AGENTS.md` lists the build's quirks.
use crate::config::{BIOMES, BiomeDensity, Config, FALLEN_UNITS, UNITS};
use mod_api::{BiomeModifier, BiomeModifierOperation, Registrar};

/// The biomes vanilla gives `minecraft:patch_grass_forest` to, in tag-file order, plus the
/// mod's temperate biome (whose forest copy carries the same patch).
const FOREST_BIOMES: &[&str] = &[
    "minecraft:forest",
    "minecraft:birch_forest",
    "minecraft:old_growth_birch_forest",
    "minecraft:dappled_forest",
    "minecraft:dark_forest",
    "minecraft:pale_garden",
    "better_forests:temperate_broadleaf_forest",
];
/// `FOREST_BIOMES` plus flower_forest, whose vanilla grass is `patch_grass_badlands`.
const GRASS_BIOMES: &[&str] = &[
    "minecraft:forest",
    "minecraft:birch_forest",
    "minecraft:old_growth_birch_forest",
    "minecraft:dappled_forest",
    "minecraft:dark_forest",
    "minecraft:pale_garden",
    "minecraft:flower_forest",
    "better_forests:temperate_broadleaf_forest",
];
/// The vanilla placed features the knobs multiply or take out.
const GRASS_PATCH: &str = "minecraft:patch_grass_forest";
const FLOWER_GRASS_PATCH: &str = "minecraft:patch_grass_badlands";
const LITTER_PATCH: &str = "minecraft:patch_leaf_litter";

/// The vanilla tree feature each configurable biome loses, in [`BIOMES`] order. The mod's
/// temperate biome is a copy of forest, so it loses the same forest composite.
const VANILLA_TREES: [&str; BIOMES.len()] = [
    "minecraft:trees_birch_and_oak_leaf_litter",
    "minecraft:trees_flower_forest",
    "minecraft:trees_birch",
    "minecraft:birch_tall",
    "minecraft:trees_birch_and_oak_leaf_litter",
];

/// The shipped unit families, in the order the matrix declares them.
const POWERS: [u32; 6] = [1, 2, 4, 8, 16, 32];

/// Declares every modifier the config asks for; see the module table.
pub(crate) fn declare(r: &mut dyn Registrar, config: &Config) {
    grass(r, config.grass);
    tall_grass(r, config.tall_grass);
    litter(r, config.leaf_litter);
    trees(r, &config.biomes);
    fallen_trunks(r, config.fallen_trunks);
    bushes(r, &config.biomes);
}

/// One addition of a `better_forests:<id>` placed feature to `biomes` in `vegetal_decoration`.
fn add(id: String, biomes: &[&str]) -> BiomeModifier {
    BiomeModifier {
        biomes: biomes.iter().map(|b| b.to_string()).collect(),
        operation: BiomeModifierOperation::AddFeatures {
            features: vec![format!("better_forests:{id}")],
            step: "vegetal_decoration".into(),
        },
    }
}

/// One removal of `features` from `vegetal_decoration` in `biomes`.
fn remove(features: &[&str], biomes: &[&str]) -> BiomeModifier {
    BiomeModifier {
        biomes: biomes.iter().map(|b| b.to_string()).collect(),
        operation: BiomeModifierOperation::RemoveFeatures {
            features: features.iter().map(|f| f.to_string()).collect(),
            steps: vec!["vegetal_decoration".into()],
        },
    }
}

/// Declares one modifier and logs (rather than fails) a refusal, so one bad unit cannot strip
/// the rest of the world's vegetation.
fn declare_one(r: &mut dyn Registrar, name: &str, modifier: BiomeModifier) {
    if let Err(error) = r.declare_biome_modifier(name, modifier) {
        log::error!("better_forests: {name} refused: {error:?}");
    }
}

/// `grass`: units of `patch_grass_forest` in the forest family and `patch_grass_badlands` in
/// flower_forest; 0 removes both vanilla patches instead.
fn grass(r: &mut dyn Registrar, value: u32) {
    if value == 0 {
        declare_one(
            r,
            "remove_vanilla_grass",
            remove(&[GRASS_PATCH, FLOWER_GRASS_PATCH], GRASS_BIOMES),
        );
        return;
    }
    for unit in 1..=value.saturating_sub(1).min(UNITS) {
        declare_one(
            r,
            &format!("forest_unit_{unit}"),
            add(format!("forest_unit_{unit}"), FOREST_BIOMES),
        );
        declare_one(
            r,
            &format!("flower_unit_{unit}"),
            add(format!("flower_unit_{unit}"), &["minecraft:flower_forest"]),
        );
    }
}

/// `tall_grass`: extra two-block tall-grass patches; vanilla places none in these biomes, so
/// 0 is vanilla and there is no removal.
fn tall_grass(r: &mut dyn Registrar, value: u32) {
    for unit in 1..=value.min(UNITS) {
        declare_one(
            r,
            &format!("tall_unit_{unit}"),
            add(format!("tall_unit_{unit}"), GRASS_BIOMES),
        );
    }
}

/// `leaf_litter`: units of `patch_leaf_litter`; 0 removes vanilla's patch instead.
fn litter(r: &mut dyn Registrar, value: u32) {
    if value == 0 {
        declare_one(
            r,
            "remove_vanilla_litter",
            remove(&[LITTER_PATCH], GRASS_BIOMES),
        );
        return;
    }
    for unit in 1..=value.saturating_sub(1).min(UNITS) {
        declare_one(
            r,
            &format!("litter_unit_{unit}"),
            add(format!("litter_unit_{unit}"), GRASS_BIOMES),
        );
    }
}

/// The tree matrix: vanilla's tree feature goes out of each of the five biomes, and the
/// configured oak/birch/whitebeam/beech attempt counts go in per type (`oak_trees` uses the oak
/// selector, `birch_trees` the birch selector, `whitebeam_trees` the whitebeam feature, and
/// `beech_trees` the beech feature). A value of 0 simply adds no units.
fn trees(r: &mut dyn Registrar, densities: &[BiomeDensity; BIOMES.len()]) {
    for ((key, id), vanilla) in BIOMES.iter().zip(VANILLA_TREES) {
        declare_one(r, &format!("remove_{key}_trees"), remove(&[vanilla], &[id]));
    }
    for ((key, id), density) in BIOMES.iter().zip(densities) {
        // The temperate biome gets its own oak family: the four forest variants one block
        // taller, plus the 8% bell form. Other biomes use the forest oak selector.
        let oak = if *key == "temperate_broadleaf_forest" {
            "temperate_oak"
        } else {
            "oak"
        };
        units(r, key, id, oak, density.oak);
        units(r, key, id, "birch", density.birch);
        units(r, key, id, "whitebeam", density.whitebeam);
        units(r, key, id, "beech", density.beech);
    }
}

/// `fallen_trunks`: fifths of vanilla's rare rate per unit, in the two biomes vanilla's fallen
/// trees generated in and the mod's temperate biome. The composites carry none, so 0 means no
/// fallen trunks.
fn fallen_trunks(r: &mut dyn Registrar, value: u32) {
    for unit in 1..=value.min(FALLEN_UNITS) {
        declare_one(
            r,
            &format!("fallen_unit_{unit}"),
            add(
                format!("fallen_unit_{unit}"),
                &[
                    "minecraft:forest",
                    "minecraft:flower_forest",
                    "better_forests:temperate_broadleaf_forest",
                ],
            ),
        );
    }
}

/// The bush matrix: per biome, the configured small/big bush attempts, same power-of-two
/// units as the trees. Declared after the trees so the bushes fill the floor they left free.
fn bushes(r: &mut dyn Registrar, densities: &[BiomeDensity; BIOMES.len()]) {
    for ((key, id), density) in BIOMES.iter().zip(densities) {
        units(r, key, id, "small_bush", density.small_bush);
        units(r, key, id, "big_bush", density.big_bush);
    }
}

/// Adds `value` attempts per chunk of one type to one biome. The shipped `<family>_unit_N`
/// placed features have count N (a power of two), so the binary decomposition is exact for
/// every value the config clamp allows (0..=63); each unit is one separate biome modifier.
fn units(r: &mut dyn Registrar, biome_key: &str, biome_id: &str, family: &str, value: u32) {
    for power in POWERS {
        if value & power != 0 {
            let unit = format!("{family}_unit_{power}");
            declare_one(r, &format!("{biome_key}_{unit}"), add(unit, &[biome_id]));
        }
    }
}
