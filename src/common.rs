//! Small shared pieces of the custom feature types: config readers, the schema int field, and
//! the dirt-ground rule. Everything here is stateless and runs during `FeatureType::place`.
use mod_api::{DatapackField, DatapackFieldKind, DatapackValue, FeatureContext, FeatureError};

/// The dirt tag's common ground members, for the by-name ground check.
pub(crate) const DIRT_GROUND: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:mud",
    "minecraft:moss_block",
];

/// One integer field of a feature's config, or the error for a malformed entry.
pub(crate) fn field(context: &dyn FeatureContext, name: &str) -> Result<i32, FeatureError> {
    match context.config().get(name) {
        Some(DatapackValue::Int(value)) => Ok(*value as i32),
        _ => Err(FeatureError::new(std::io::Error::other(format!(
            "{name} was not decoded"
        )))),
    }
}

/// One integer field of a feature's data schema, with its default.
pub(crate) fn int_field(
    name: &'static str,
    min: i64,
    max: i64,
    default: i64,
) -> DatapackField {
    DatapackField::with_default(
        name,
        DatapackFieldKind::Int { min, max },
        DatapackValue::Int(default),
    )
}

/// Vanilla's ground rule: the block below the origin is dirt-tag ground. (The pinned build's
/// `block_in_tag` answers false for everything in the decoration context, so the check goes by
/// block name over the dirt tag's common members.)
pub(crate) fn on_dirt_ground(context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
    let below = [origin[0], origin[1] - 1, origin[2]];
    context
        .block(below)
        .and_then(|state| context.metadata().name(state.block()).ok())
        .is_some_and(|name| DIRT_GROUND.contains(&name))
}
