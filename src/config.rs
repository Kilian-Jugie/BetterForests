//! The config in `config/better_forests.toml`: global vegetation knobs plus a per-biome,
//! per-type density matrix.
//!
//! The **global knobs** keep vanilla-worth units: `grass` 1..=9, `tall_grass` 0..=8,
//! `leaf_litter` 1..=9, `fallen_trunks` 0..=100 (see [`DEFAULTS`]).
//!
//! The **matrix** configures the five biomes whose trees the mod owns (`[forest]`,
//! `[flower_forest]`, `[birch_forest]`, `[old_growth_birch_forest]`,
//! `[temperate_broadleaf_forest]`), each with six types: `oak_trees`, `birch_trees`,
//! `whitebeam_trees`, `beech_trees`, `small_bushes`, `big_bushes`. Values are **attempts per chunk** in
//! 0..=[`MAX_ATTEMPTS`]: the game draws that many random columns in the chunk and each type's
//! own ground/space check decides whether it grows. The default matrix reproduces vanilla's
//! mix (`forest` 8 oaks + 2 birches, birch forests 10 birches) plus the mod's forest bushes
//! (8 small + 4 big), the same mix in the new temperate biome, plus two whitebeam and eight
//! beech attempts there. The six values are independent.
//!
//! A missing file is written with [`default_config`]; a broken one warns and uses [`DEFAULTS`].
//! Worldgen loads once per run, before any world opens: edits apply on the next start and
//! only to new worlds. `load` is the only entry point; the rest is plain I/O so `cargo test`
//! covers it without the game.
use mod_api::RegistrationContext;

/// The mod's config file, in the game's `config/` folder.
const CONFIG_FILE: &str = "better_forests.toml";
/// Units shipped per grass/tall/litter knob: the highest value is `1 + UNITS` (and `UNITS`
/// for `tall_grass`, which vanilla does not place here). 0 removes vanilla's patch.
pub(crate) const UNITS: u32 = 8;
/// Fallen-trunk units shipped: fifths of vanilla's rare rate, 100 of them (twenty times it).
pub(crate) const FALLEN_UNITS: u32 = 100;
/// The most attempts a matrix value may ask for: the shipped power-of-two units sum to 63.
pub(crate) const MAX_ATTEMPTS: u32 = 63;

/// The configurable biomes in matrix order: the section key and the game's biome id. The
/// matrix covers the biomes whose vanilla trees the mod replaces; the new
/// `temperate_broadleaf_forest` is the mod's own ecoregion biome. The other forest-family
/// biomes keep their vanilla trees (their grass/litter knobs still apply).
pub(crate) const BIOMES: [(&str, &str); 5] = [
    ("forest", "minecraft:forest"),
    ("flower_forest", "minecraft:flower_forest"),
    ("birch_forest", "minecraft:birch_forest"),
    (
        "old_growth_birch_forest",
        "minecraft:old_growth_birch_forest",
    ),
    (
        "temperate_broadleaf_forest",
        "better_forests:temperate_broadleaf_forest",
    ),
];

/// Attempts per chunk per type for one biome (see [`BIOMES`] for the order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BiomeDensity {
    pub(crate) oak: u32,
    pub(crate) birch: u32,
    pub(crate) whitebeam: u32,
    pub(crate) beech: u32,
    pub(crate) small_bush: u32,
    pub(crate) big_bush: u32,
}

/// The default matrix: vanilla's forest mix, the mod's forest bushes, birches only in the
/// birch forests, and two whitebeam + eight beech attempts in the mod's temperate biome. The
/// mod's temperate biome otherwise takes the forest mix.
pub(crate) const BIOME_DEFAULTS: [BiomeDensity; 5] = [
    BiomeDensity {
        oak: 8,
        birch: 2,
        whitebeam: 0,
        beech: 0,
        small_bush: 8,
        big_bush: 4,
    },
    BiomeDensity {
        oak: 5,
        birch: 1,
        whitebeam: 0,
        beech: 0,
        small_bush: 0,
        big_bush: 0,
    },
    BiomeDensity {
        oak: 0,
        birch: 10,
        whitebeam: 0,
        beech: 0,
        small_bush: 0,
        big_bush: 0,
    },
    BiomeDensity {
        oak: 0,
        birch: 10,
        whitebeam: 0,
        beech: 0,
        small_bush: 0,
        big_bush: 0,
    },
    BiomeDensity {
        oak: 8,
        birch: 2,
        whitebeam: 2,
        beech: 8,
        small_bush: 8,
        big_bush: 4,
    },
];

pub(crate) const DEFAULTS: Config = Config {
    grass: 4,
    tall_grass: 6,
    leaf_litter: 0,
    fallen_trunks: 5,
    biomes: BIOME_DEFAULTS,
};

/// The knob values, clamped to what the shipped units can apply.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Config {
    /// Vanilla-worths of short grass: 0 removes vanilla's patches, 1..=1+UNITS multiplies.
    pub(crate) grass: u32,
    /// Extra tall-grass patches: 0..=UNITS.
    pub(crate) tall_grass: u32,
    /// Vanilla-worths of the leaf-litter patch: 0 removes it, 1..=1+UNITS multiplies.
    pub(crate) leaf_litter: u32,
    /// The fallen trunks' frequency in fifths of vanilla's: 0..=FALLEN_UNITS.
    pub(crate) fallen_trunks: u32,
    /// Per-biome, per-type attempts per chunk; index follows [`BIOMES`].
    pub(crate) biomes: [BiomeDensity; BIOMES.len()],
}

/// Reads the config, falling back to [`DEFAULTS`] when the file cannot be read or parsed.
pub(crate) fn load(cx: &RegistrationContext) -> Config {
    let config = read_config(cx).unwrap_or_else(|error| {
        log::warn!("better_forests: {error}; using the defaults");
        DEFAULTS
    });
    log::info!(
        "better_forests: grass {}, tall_grass {}, leaf_litter {}, fallen_trunks {}; forests {:?}",
        config.grass,
        config.tall_grass,
        config.leaf_litter,
        config.fallen_trunks,
        config.biomes
    );
    config
}

/// Reads every knob from the game's `config/better_forests.toml`, creating the file with the
/// defaults when it is missing. Unknown keys are ignored (old files keep working); a value
/// above its cap is clamped.
fn read_config(cx: &RegistrationContext) -> Result<Config, String> {
    let Some(dir) = cx.instance_dir() else {
        return Err("the instance dir is unavailable".into());
    };
    let path = dir
        .to_path_buf()
        .ok_or("the instance dir is not a valid path")?
        .join("config")
        .join(CONFIG_FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
            }
            std::fs::write(&path, default_config())
                .map_err(|error| format!("could not write {}: {error}", path.display()))?;
            return Ok(DEFAULTS);
        }
        Err(error) => return Err(format!("could not read {}: {error}", path.display())),
    };
    let values = parse_values(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let get = |key: &str| values.iter().find(|(k, _)| k == key).map(|(_, v)| *v);
    let mut biomes = BIOME_DEFAULTS;
    for (index, (key, _)) in BIOMES.iter().enumerate() {
        let density = &mut biomes[index];
        let read = |field: &str, current: u32| {
            get(&format!("{key}.{field}"))
                .unwrap_or(current)
                .min(MAX_ATTEMPTS)
        };
        density.oak = read("oak_trees", density.oak);
        density.birch = read("birch_trees", density.birch);
        density.whitebeam = read("whitebeam_trees", density.whitebeam);
        density.beech = read("beech_trees", density.beech);
        density.small_bush = read("small_bushes", density.small_bush);
        density.big_bush = read("big_bushes", density.big_bush);
    }
    Ok(Config {
        grass: get("grass").unwrap_or(DEFAULTS.grass).min(1 + UNITS),
        tall_grass: get("tall_grass").unwrap_or(DEFAULTS.tall_grass).min(UNITS),
        leaf_litter: get("leaf_litter")
            .unwrap_or(DEFAULTS.leaf_litter)
            .min(1 + UNITS),
        fallen_trunks: get("fallen_trunks")
            .unwrap_or(DEFAULTS.fallen_trunks)
            .min(FALLEN_UNITS),
        biomes,
    })
}

/// The file written on first run; keep it in step with [`Config`], [`BIOME_DEFAULTS`] and the
/// field names `read_config` reads.
fn default_config() -> String {
    let mut text = format!(
        "# How much of each vegetation generates, in units of vanilla's own placement shapes.\n\
         # Worldgen data loads once per run, so changes apply the next start (new worlds only).\n\
         \n\
         # Global vegetation, in vanilla-worths:\n\
         # grass: the short-grass patches. 1 is vanilla, {} the default, {} the highest, 0 removes them.\n\
         grass = {}\n\
         \n\
         # tall_grass: extra two-block tall-grass patches; vanilla gives forests none, so 0 is vanilla and {} the highest.\n\
         tall_grass = {}\n\
         \n\
         # leaf_litter: the leaf-litter patch. 1 is vanilla, {} the highest, 0 removes it.\n\
         leaf_litter = {}\n\
         \n\
         # fallen_trunks: the dead trunks on the forest floor, in fifths of vanilla's rare rate:\n\
         # 5 is vanilla, 0 removes them, 100 is twenty times vanilla.\n\
         fallen_trunks = {}\n\
         \n\
         # Per biome and type: attempts per chunk (0..=63; 0 turns the type off). Each attempt\n\
         # picks a random column and the type's ground/space check decides whether it grows.\n\
         # The vanilla forest mix is roughly forest 8 oaks + 2 birches, flower_forest 5 + 1,\n\
         # birch forests 10 birches. The mod's forest bushes are 8 small + 4 big; the temperate\n\
         # biome adds two whitebeam and eight beech attempts.\n",
        DEFAULTS.grass,
        1 + UNITS,
        DEFAULTS.grass,
        UNITS,
        DEFAULTS.tall_grass,
        1 + UNITS,
        DEFAULTS.leaf_litter,
        DEFAULTS.fallen_trunks,
    );
    for ((key, _), density) in BIOMES.iter().zip(BIOME_DEFAULTS) {
        text.push_str(&format!(
            "\n[{key}]\n\
             oak_trees = {}\n\
             birch_trees = {}\n\
             whitebeam_trees = {}\n\
             beech_trees = {}\n\
             small_bushes = {}\n\
             big_bushes = {}\n",
            density.oak,
            density.birch,
            density.whitebeam,
            density.beech,
            density.small_bush,
            density.big_bush
        ));
    }
    text
}

/// Every `key = <whole number>` line; `[section]` headers prefix keys as `section.key`.
/// Comments and blank lines are ignored. The first line for a key wins; a repeated or
/// non-numeric value is an error.
fn parse_values(text: &str) -> Result<Vec<(String, u32)>, String> {
    let mut values = Vec::new();
    let mut section: Option<String> = None;
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .ok_or_else(|| format!("line {}: malformed section header", n + 1))?;
            section = Some(name.to_string());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = match &section {
            Some(section) => format!("{section}.{}", key.trim()),
            None => key.trim().to_string(),
        };
        let value = value
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("line {}: {} is not a whole number", n + 1, value.trim()))?;
        if values.iter().any(|(k, _)| *k == key) {
            return Err(format!("line {}: {key} is set twice", n + 1));
        }
        values.push((key, value));
    }
    Ok(values)
}

// `cargo test` runs these without the game: keep the config logic in plain functions.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_default_file() {
        let values = parse_values(&default_config()).unwrap();
        let get = |k: &str| values.iter().find(|(key, _)| key == k).map(|(_, v)| *v);
        assert_eq!(get("grass"), Some(DEFAULTS.grass));
        assert_eq!(get("tall_grass"), Some(DEFAULTS.tall_grass));
        assert_eq!(get("leaf_litter"), Some(DEFAULTS.leaf_litter));
        assert_eq!(get("fallen_trunks"), Some(DEFAULTS.fallen_trunks));
        for ((key, _), density) in BIOMES.iter().zip(BIOME_DEFAULTS) {
            assert_eq!(get(&format!("{key}.oak_trees")), Some(density.oak));
            assert_eq!(get(&format!("{key}.birch_trees")), Some(density.birch));
            assert_eq!(
                get(&format!("{key}.whitebeam_trees")),
                Some(density.whitebeam)
            );
            assert_eq!(get(&format!("{key}.beech_trees")), Some(density.beech));
            assert_eq!(
                get(&format!("{key}.small_bushes")),
                Some(density.small_bush)
            );
            assert_eq!(get(&format!("{key}.big_bushes")), Some(density.big_bush));
        }
    }

    #[test]
    fn prefixes_keys_with_their_section() {
        let values = parse_values(
            "[forest]\noak_trees = 3\nbirch_trees=4\n\n[birch_forest]\nbirch_trees = 12\n",
        )
        .unwrap();
        assert!(values.contains(&("forest.oak_trees".into(), 3)));
        assert!(values.contains(&("forest.birch_trees".into(), 4)));
        assert!(values.contains(&("birch_forest.birch_trees".into(), 12)));
    }

    #[test]
    fn reads_comments_and_whitespace() {
        assert_eq!(
            parse_values("# c\ntall_grass = 3\n"),
            Ok(vec![("tall_grass".into(), 3)])
        );
        assert_eq!(
            parse_values("  grass=2  # inline\n"),
            Ok(vec![("grass".into(), 2)])
        );
        assert_eq!(
            parse_values("[forest]\n  oak_trees = 0  # none\n"),
            Ok(vec![("forest.oak_trees".into(), 0)])
        );
    }

    #[test]
    fn refuses_junk_duplicates_and_bad_sections() {
        assert!(parse_values("grass = five\n").is_err());
        assert!(parse_values("grass = 1\ngrass = 2\n").is_err());
        assert!(parse_values("[forest]\noak_trees = 1\noak_trees = 2\n").is_err());
        assert!(parse_values("[forest\noak_trees = 1\n").is_err());
        assert!(parse_values("").unwrap().is_empty());
    }
}
