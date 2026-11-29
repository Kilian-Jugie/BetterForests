//! Biome modifiers: the only place the knobs and vanilla's placed features meet.
//!
//! Every knob maps to shipped **unit** placed features — one unit is one vanilla-worth of
//! vanilla's own placement shape, with vanilla's count, filters and heightmap. [`declare`]
//! reads the [`Config`] and declares one `declare_biome_modifier` per unit used, plus the
//! removals a value of 0 needs:
//!
//! | Knob | Units (data files) | Applied to |
//! |---|---|---|
//! | `grass` | `forest_unit_N`, `flower_unit_N` | forest family / flower forest |
//! | `tall_grass` | `tall_unit_N` | forest family (+ flower forest) |
//! | `leaf_litter` | `litter_unit_N` | forest family (+ flower forest) |
//! | `oak_trees` | `oak_unit_N`, `oak_flower_unit_N` | forest / flower forest |
//! | `fallen_trunks` | `fallen_unit_N` | forest, flower forest |
//!
//! The game applies **every addition before every removal**, so the order of declarations
//! does not matter. The trees are a swap: vanilla's forest/flower composites go out, the
//! custom-composite units come in; the birch forests swap their own vanilla features for the
//! custom birches at vanilla's frequency; dappled forest, dark forest and pale garden keep
//! their vanilla trees. The leaf bushes are unconditional (no knob yet) and run last, in
//! `minecraft:forest` only. `docs/data.md` maps the files; `AGENTS.md` lists the build's quirks.
use crate::config::{Config, FALLEN_UNITS, OAK_UNITS, UNITS};
use mod_api::{BiomeModifier, BiomeModifierOperation, Registrar};

/// The biomes vanilla gives `minecraft:patch_grass_forest` to, in tag-file order.
const FOREST_BIOMES: &[&str] = &[
    "minecraft:forest",
    "minecraft:birch_forest",
    "minecraft:old_growth_birch_forest",
    "minecraft:dappled_forest",
    "minecraft:dark_forest",
    "minecraft:pale_garden",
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
];
/// The vanilla placed features the knobs multiply or take out.
const GRASS_PATCH: &str = "minecraft:patch_grass_forest";
const FLOWER_GRASS_PATCH: &str = "minecraft:patch_grass_badlands";
const LITTER_PATCH: &str = "minecraft:patch_leaf_litter";

/// Declares every modifier the config asks for; see the module table.
pub(crate) fn declare(r: &mut dyn Registrar, config: &Config) {
    grass(r, config.grass);
    tall_grass(r, config.tall_grass);
    litter(r, config.leaf_litter);
    trees(r, config.oak_trees);
    fallen_trunks(r, config.fallen_trunks);
    bushes(r);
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
        declare_one(r, "remove_vanilla_litter", remove(&[LITTER_PATCH], GRASS_BIOMES));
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

/// `oak_trees`: a fifth of vanilla's forest/flower-forest tree attempts per unit, of the custom
/// composite (custom oaks + the birch share); 0 removes the vanilla composites without adding
/// units. The birch forests' swap is not the knob's: they keep their birch composition and
/// only change the model, at vanilla's frequency.
fn trees(r: &mut dyn Registrar, value: u32) {
    declare_one(
        r,
        "remove_forest_trees",
        remove(&["minecraft:trees_birch_and_oak_leaf_litter"], &["minecraft:forest"]),
    );
    declare_one(
        r,
        "remove_flower_forest_trees",
        remove(&["minecraft:trees_flower_forest"], &["minecraft:flower_forest"]),
    );
    for unit in 1..=value.min(OAK_UNITS) {
        declare_one(
            r,
            &format!("oak_unit_{unit}"),
            add(format!("oak_unit_{unit}"), &["minecraft:forest"]),
        );
        declare_one(
            r,
            &format!("oak_flower_unit_{unit}"),
            add(format!("oak_flower_unit_{unit}"), &["minecraft:flower_forest"]),
        );
    }
    declare_one(
        r,
        "remove_birch_forest_trees",
        remove(&["minecraft:trees_birch"], &["minecraft:birch_forest"]),
    );
    declare_one(
        r,
        "add_birch_forest_trees",
        add("birch_forest_trees".into(), &["minecraft:birch_forest"]),
    );
    declare_one(
        r,
        "remove_old_growth_birch_trees",
        remove(&["minecraft:birch_tall"], &["minecraft:old_growth_birch_forest"]),
    );
    declare_one(
        r,
        "add_old_growth_birch_trees",
        add("old_growth_birch_trees".into(), &["minecraft:old_growth_birch_forest"]),
    );
}

/// `fallen_trunks`: fifths of vanilla's rare rate per unit, in the two biomes vanilla's fallen
/// trees generated in. The composites carry none, so 0 means no fallen trunks.
fn fallen_trunks(r: &mut dyn Registrar, value: u32) {
    for unit in 1..=value.min(FALLEN_UNITS) {
        declare_one(
            r,
            &format!("fallen_unit_{unit}"),
            add(
                format!("fallen_unit_{unit}"),
                &["minecraft:forest", "minecraft:flower_forest"],
            ),
        );
    }
}

/// Leaf bushes: `small_bush_patch` (2–3 leaves) and `big_bush_patch` (5–6) on the forest
/// floor, frequent and limited to `minecraft:forest` for now. Declared after the trees so the
/// bushes fill the floor the trees left free.
fn bushes(r: &mut dyn Registrar) {
    for patch in ["small_bush_patch", "big_bush_patch"] {
        declare_one(
            r,
            &format!("add_{patch}"),
            add(patch.to_string(), &["minecraft:forest"]),
        );
    }
}
