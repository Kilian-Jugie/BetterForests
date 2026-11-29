//! The mod's first biome region: a temperate broadleaf forest ecoregion in the Overworld.
//!
//! The game splits the Overworld into areas of about 512 blocks; each area belongs to one
//! biome region, and the region's own climate points choose the biomes inside it. Vanilla's
//! whole layout is one region of weight 10. This region has the same weight, so it owns about
//! half the areas in a new world, and its points are deliberately coarse:
//!
//! | Continentalness | Biome |
//! |---|---|
//! | deep ocean (−1.2..−0.455) | `minecraft:deep_ocean` |
//! | ocean (−0.455..−0.19) | `minecraft:ocean` |
//! | coast (−0.19..−0.11) | `minecraft:beach` |
//! | inland (−0.11..1.0) | `better_forests:temperate_broadleaf_forest` |
//!
//! The biome itself is a copy of vanilla forest (`data/better_forests/worldgen/biome/`), and
//! the tree/bush matrix row `[temperate_broadleaf_forest]` replaces its vanilla tree composite
//! with the mod's custom trees and bushes. A world saves the regions it was made with: change
//! the points or weight and existing worlds need Edit World → **Use Installed Biome Regions**
//! (or `adopt_installed` on a server); chunks that already exist keep their biomes.
use mod_api::{BiomePoint, BiomeRegion, Registrar};

/// The region's id, under the mod's namespace: `better_forests:temperate_broadleaf_forest`.
const REGION: &str = "temperate_broadleaf_forest";
/// The default share against vanilla's layout (also 10): about half of a new world's areas.
const WEIGHT: u32 = 10;

/// Declares the region once. A refusal stops the mods at startup, naming this mod; the error
/// is also logged here so the reason is in the log next to the mod's own lines.
pub(crate) fn register(r: &mut dyn Registrar) {
    let region = BiomeRegion {
        dimension: "minecraft:overworld".into(),
        weight: WEIGHT,
        points: vec![
            point("minecraft:deep_ocean", (-1.2, -0.455)),
            point("minecraft:ocean", (-0.455, -0.19)),
            point("minecraft:beach", (-0.19, -0.11)),
            point("better_forests:temperate_broadleaf_forest", (-0.11, 1.0)),
        ],
    };
    if let Err(error) = r.declare_biome_region(REGION, region) {
        log::error!("better_forests: biome region {REGION} refused: {error:?}");
    }
}

/// One point covering every temperature, humidity, erosion, weirdness and depth; only
/// continentalness (deep ocean / ocean / coast / inland) separates the biomes.
fn point(biome: &str, continentalness: (f32, f32)) -> BiomePoint {
    BiomePoint {
        biome: biome.into(),
        temperature: (-2.0, 2.0),
        humidity: (-2.0, 2.0),
        continentalness,
        erosion: (-2.0, 2.0),
        depth: (0.0, 1.0),
        weirdness: (-2.0, 2.0),
        offset: 0.0,
    }
}
