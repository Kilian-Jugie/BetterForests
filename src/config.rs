//! The five knobs in `config/better_forests.toml`.
//!
//! Each value counts **vanilla-worths** — the shipped `_1` unit data files. `grass` 1..=9,
//! `tall_grass` 0..=8 (vanilla places none), `leaf_litter` 1..=9, `oak_trees` fifths 0..=40,
//! `fallen_trunks` fifths 0..=100. A value above its cap is clamped; 0 removes the vanilla
//! feature instead of scaling its units. A missing file is written with [`DEFAULTS`]; a
//! broken one warns and uses the defaults.
//!
//! Worldgen data loads once per game run, before any world opens: edits apply on the next
//! start, and only to new worlds. `load` is the only entry point the crate uses; the rest is
//! plain I/O so `cargo test` covers it without the game.
use mod_api::RegistrationContext;

/// The mod's config file, in the game's `config/` folder.
const CONFIG_FILE: &str = "better_forests.toml";
/// Units shipped per grass/tall/litter knob: the highest value is `1 + UNITS` (and `UNITS`
/// for `tall_grass`, which vanilla does not place here). 0 removes vanilla's patch.
pub(crate) const UNITS: u32 = 8;
/// Oak-frequency units shipped: the knob is in fifths of vanilla's frequency, so 5 is vanilla
/// and `OAK_UNITS` is eight times it.
pub(crate) const OAK_UNITS: u32 = 40;
/// Fallen-trunk units shipped: fifths of vanilla's rare rate, 100 of them (twenty times it).
pub(crate) const FALLEN_UNITS: u32 = 100;

pub(crate) const DEFAULTS: Config = Config {
    grass: 4,
    tall_grass: 6,
    leaf_litter: 0,
    oak_trees: 5,
    fallen_trunks: 5,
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
    /// The forest trees' frequency in fifths of vanilla's: 0..=OAK_UNITS.
    pub(crate) oak_trees: u32,
    /// The fallen trunks' frequency in fifths of vanilla's: 0..=FALLEN_UNITS.
    pub(crate) fallen_trunks: u32,
}

/// Reads the knobs, falling back to [`DEFAULTS`] when the file cannot be read or parsed.
pub(crate) fn load(cx: &RegistrationContext) -> Config {
    let config = read_config(cx).unwrap_or_else(|error| {
        log::warn!("better_forests: {error}; using the defaults");
        DEFAULTS
    });
    log::info!(
        "better_forests: grass {}, tall_grass {}, leaf_litter {}, oak_trees {}, fallen_trunks {}",
        config.grass,
        config.tall_grass,
        config.leaf_litter,
        config.oak_trees,
        config.fallen_trunks
    );
    config
}

/// Reads every knob from the game's `config/better_forests.toml`, creating the file with the
/// defaults when it is missing.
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
    Ok(Config {
        grass: get("grass").unwrap_or(DEFAULTS.grass).min(1 + UNITS),
        tall_grass: get("tall_grass").unwrap_or(DEFAULTS.tall_grass).min(UNITS),
        leaf_litter: get("leaf_litter").unwrap_or(DEFAULTS.leaf_litter).min(1 + UNITS),
        oak_trees: get("oak_trees").unwrap_or(DEFAULTS.oak_trees).min(OAK_UNITS),
        fallen_trunks: get("fallen_trunks").unwrap_or(DEFAULTS.fallen_trunks).min(FALLEN_UNITS),
    })
}

/// The file written on first run; keep it in step with [`Config`] and [`DEFAULTS`].
fn default_config() -> String {
    format!(
        "# How much of each vegetation generates in forest biomes, in units of vanilla's own\n\
         # placement shapes. Worldgen data loads once per run, so changes apply the next start.\n\
         # grass: the short-grass patches. 1 is vanilla, {} the default, {} the highest,\n\
         # 0 removes them.\n\
         grass = {}\n\
         \n\
         # tall_grass: extra patches of the two-block tall grass; vanilla gives forests none,\n\
         # so 0 is vanilla and {} the highest.\n\
         tall_grass = {}\n\
         \n\
         # leaf_litter: the leaf-litter patch. 1 is vanilla, {} the highest, 0 removes it\n\
         # (forest's own litter comes from its trees and stays).\n\
         leaf_litter = {}\n\
         \n\
         # oak_trees: the forest trees' generation frequency in fifths of vanilla's\n\
         # (the custom oaks and their birch share): 5 is vanilla, 0 removes them,\n\
         # 40 is eight times vanilla.\n\
         oak_trees = {}\n\
         \n\
         # fallen_trunks: the dead trunks on the forest floor, in fifths of vanilla's rare\n\
         # rate: 5 is vanilla, 0 removes them, 100 is twenty times vanilla.\n\
         fallen_trunks = {}\n",
        DEFAULTS.grass,
        1 + UNITS,
        DEFAULTS.grass,
        UNITS,
        DEFAULTS.tall_grass,
        1 + UNITS,
        DEFAULTS.leaf_litter,
        DEFAULTS.oak_trees,
        DEFAULTS.fallen_trunks
    )
}

/// Every `key = <whole number>` line in the file; comments and unknown keys are ignored. The
/// first line for a key wins. A repeated or non-numeric value is an error.
fn parse_values(text: &str) -> Result<Vec<(String, u32)>, String> {
    let mut values = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_string();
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
        assert_eq!(get("oak_trees"), Some(DEFAULTS.oak_trees));
        assert_eq!(get("fallen_trunks"), Some(DEFAULTS.fallen_trunks));
    }

    #[test]
    fn reads_comments_and_whitespace() {
        assert_eq!(parse_values("# c\ntall_grass = 3\n"), Ok(vec![("tall_grass".into(), 3)]));
        assert_eq!(parse_values("  grass=2  # inline\n"), Ok(vec![("grass".into(), 2)]));
        assert_eq!(parse_values("grass = 0\n"), Ok(vec![("grass".into(), 0)]));
    }

    #[test]
    fn refuses_junk_duplicates_and_missing_keys() {
        assert!(parse_values("grass = five\n").is_err());
        assert!(parse_values("grass = 1\ngrass = 2\n").is_err());
        assert!(parse_values("").unwrap().is_empty());
    }
}
