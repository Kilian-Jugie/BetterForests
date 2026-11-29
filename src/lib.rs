//! BetterForests: makes the vegetation that generates in forest biomes configurable, read
//! from `config/better_forests.toml` at registration. Five knobs, all in units of vanilla's
//! own placement shapes — a knob's value is how many vanilla-worths of that vegetation generate:
//!
//! - `grass` — the short-grass patches (`patch_grass_forest` in forest, birch_forest,
//!   old_growth_birch_forest, dappled_forest, dark_forest and pale_garden;
//!   `patch_grass_badlands` in flower_forest). 1 is vanilla (the default is 4), 0 removes them.
//! - `tall_grass` — extra patches of the two-block tall grass; vanilla gives the forest biomes
//!   none, so 0 is vanilla and the default is 6.
//! - `leaf_litter` — the leaf-litter patch (`patch_leaf_litter`; forest's own litter comes from
//!   its tree feature, whose composites bake it in and which no data file can reach). 1 is
//!   vanilla, 0 removes the patch (the default).
//! - `fallen_trunks` — the dead trunks lying on the forest floor (vanilla's `fallen_oak_tree`
//!   and `fallen_birch_tree`, in vanilla's 5:1 ratio), in fifths of vanilla's frequency: 5 is
//!   vanilla (the default), 0 removes them, 100 is twenty times vanilla — the cap is wide for
//!   extreme tests. They generate only in forest and flower_forest, where vanilla's generated.
//! - `oak_trees` — the forest trees' generation frequency, in fifths of vanilla's: 5 is vanilla
//!   (the default), 0 removes them, 40 is eight times vanilla. The trees are custom: wide,
//!   filled, ragged oaks in four height bands, and a birch share of very long straight trunks
//!   under narrow, airy crowns that start low and run up the trunk. The same birches replace
//!   vanilla's birches in the birch forests at vanilla's frequency. All custom trees keep
//!   vanilla's ground rule and under-tree litter.
//!
//! Each knob ships 8 "unit" placed features — vanilla's own placement shapes and filters — and
//! the register hook declares one `declare_biome_modifier` per unit used beside vanilla's patch,
//! so a knob of m makes m x vanilla's attempts. A 0 declares a `remove_features` modifier taking
//! vanilla's patch out instead. The units are data files, which the API cannot declare from code,
//! so a knob chooses among the units the package ships (0..=9, extras up to 8).
//!
//! Worldgen data loads once per game run, before any world opens, so changed values take effect
//! the next time the game starts.
use mod_api::{
    BiomeModifier, BiomeModifierOperation, BlockKey, BlockPart, BlockUpdateFlags, CollisionShapeEvent,
    DatapackField, DatapackFieldKind, DatapackValue, FeatureContext, FeatureError, FeatureType,
    Hooks, LoopContext, Registrar, RegistrationContext,
};
use std::collections::{HashMap, VecDeque};

/// The mod's config file, in the game's `config/` folder.
const CONFIG_FILE: &str = "better_forests.toml";
/// Units shipped per knob: the highest value the package can apply is `1 + UNITS` (and `UNITS`
/// for `tall_grass`, which vanilla does not place here). 0 removes vanilla's patch.
const UNITS: u32 = 8;
/// Oak-frequency units shipped: the knob is in fifths of vanilla's frequency, so 5 is vanilla
/// and `OAK_UNITS` is eight times it.
const OAK_UNITS: u32 = 40;
/// Fallen-trunk units shipped: fifths of vanilla's rare rate, 100 of them (twenty times it).
const FALLEN_UNITS: u32 = 100;
const DEFAULTS: Config = Config {
    grass: 4,
    tall_grass: 6,
    leaf_litter: 0,
    oak_trees: 5,
    fallen_trunks: 5,
};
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

/// The dirt tag's common ground members, for the by-name ground check.
const DIRT_GROUND: &[&str] = &[
    "minecraft:grass_block",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:mud",
    "minecraft:moss_block",
];

/// One integer field of a custom tree's config, or the error for a malformed entry.
fn tree_field(context: &dyn FeatureContext, name: &str) -> Result<i32, FeatureError> {
    match context.config().get(name) {
        Some(DatapackValue::Int(value)) => Ok(*value as i32),
        _ => Err(FeatureError::new(std::io::Error::other(format!(
            "{name} was not decoded"
        )))),
    }
}

/// Vanilla's ground rule: the block below the trunk is dirt-tag ground. (The pinned build's
/// `block_in_tag` answers false for everything in the decoration context, so the check goes by
/// block name over the dirt tag's common members.)
fn on_dirt_ground(context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
    let below = [origin[0], origin[1] - 1, origin[2]];
    context
        .block(below)
        .and_then(|state| context.metadata().name(state.block()).ok())
        .is_some_and(|name| DIRT_GROUND.contains(&name))
}

/// The spacing rule: another tree's trunk within three blocks horizontally (at any of the
/// heights the neighbouring tree could occupy) crowds this anchor out. The frozen terrain
/// anchor removed the heightmap's own spacing, so each custom type enforces its own — trunks
/// stay 1-wide and apart at any density.
fn crowded_by_trunks(context: &mut dyn FeatureContext, origin: [i32; 3]) -> bool {
    for dx in -3..=3 {
        for dz in -3..=3 {
            if dx == 0 && dz == 0 {
                continue;
            }
            for dy in -3..=6 {
                let probe = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if context
                    .block(probe)
                    .and_then(|state| context.metadata().name(state.block()).ok())
                    .is_some_and(|name| name == "minecraft:oak_log" || name == "minecraft:birch_log")
                {
                    return true;
                }
            }
        }
    }
    false
}

/// The decay pass: vanilla sheds any leaf more than six leaf-graph steps from a log (the graph
/// runs through leaves only). The plan's distances are computed exactly, so a leaf that would
/// shed is simply never placed; the rest are placed at their true distance and stand.
fn leaf_distances(logs: &[[i32; 3]], canopy: &[[i32; 3]]) -> HashMap<[i32; 3], u8> {
    let mut dist: HashMap<[i32; 3], u8> = logs.iter().map(|cell| (*cell, 0u8)).collect();
    let mut queue: VecDeque<[i32; 3]> = logs.iter().copied().collect();
    while let Some(cell) = queue.pop_front() {
        let d = dist[&cell] + 1;
        let [dx, dy, dz] = cell;
        for neighbour in [
            [dx + 1, dy, dz],
            [dx - 1, dy, dz],
            [dx, dy + 1, dz],
            [dx, dy - 1, dz],
            [dx, dy, dz + 1],
            [dx, dy, dz - 1],
        ] {
            if dist.contains_key(&neighbour) || !canopy.contains(&neighbour) {
                continue;
            }
            dist.insert(neighbour, d);
            queue.push_back(neighbour);
        }
    }
    dist
}

/// Places the plan's logs, then its leaves at their decay distance. A blocked position is
/// skipped, not fatal — the dense forest's earlier canopies must not strip a later tree of the
/// rest of its shape. Returns whether anything was placed.
fn place_tree_plan(
    context: &mut dyn FeatureContext,
    origin: [i32; 3],
    log: BlockKey,
    leaves: BlockKey,
    replaceable: mod_api::TagKey,
    logs: &[[i32; 3]],
    canopy: &[[i32; 3]],
) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let known_shape = flags | BlockUpdateFlags::KNOWN_SHAPE;
    let dist = leaf_distances(logs, canopy);
    let mut placed = false;
    for &[dx, dy, dz] in logs {
        let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
        let axis = if dz == 0 && dx == 0 {
            "y"
        } else if dz == 0 {
            "x"
        } else {
            "z"
        };
        let state = context.state_with(log, &[("axis", axis)]);
        let free = context.block(pos).is_some_and(|block| context.is_air(block))
            || context.block_in_tag(pos, replaceable) == Some(true);
        if free && context.set_block(pos, state, flags) {
            placed = true;
        }
    }
    for cell in canopy {
        let Some(d) = dist.get(cell).copied() else {
            continue; // unreachable or beyond six steps: would shed
        };
        if d > 6 {
            continue;
        }
        let pos = [origin[0] + cell[0], origin[1] + cell[1], origin[2] + cell[2]];
        if !context.block(pos).is_some_and(|block| context.is_air(block)) {
            continue;
        }
        let d_text = d.to_string();
        let state = context.state_with(
            leaves,
            &[("distance", d_text.as_str()), ("persistent", "true"), ("waterlogged", "false")],
        );
        if context.set_block(pos, state, known_shape) {
            placed = true;
        }
    }
    placed
}

/// The under-tree litter, in vanilla's place_on_ground spirit: some of the 3x3 ground columns
/// around the trunk get leaf litter on their surface.
fn place_litter(context: &mut dyn FeatureContext, origin: [i32; 3], litter: BlockKey) {
    let known_shape = BlockUpdateFlags::NEIGHBORS
        | BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::KNOWN_SHAPE;
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let x = origin[0] + dx;
            let z = origin[2] + dz;
            // The floor under the canopy: the heightmap that skips leaves.
            let Some(surface) =
                context.height(mod_api::HeightmapType::MotionBlockingNoLeaves, x, z)
            else {
                continue;
            };
            if context
                .block([x, surface, z])
                .and_then(|state| context.metadata().name(state.block()).ok())
                .is_none_or(|name| !DIRT_GROUND.contains(&name))
            {
                continue; // the ground under the litter must be dirt-tag
            }
            let pos = [x, surface + 1, z];
            if !context.block(pos).is_some_and(|block| context.is_air(block)) {
                continue;
            }
            if context.random().next_int_bound(2) == 0 {
                continue;
            }
            let facing = ["north", "south", "east", "west"]
                [context.random().next_int_bound(4) as usize];
            let amount = (1 + context.random().next_int_bound(2)).to_string();
            let state = context.state_with(
                litter,
                &[("facing", facing), ("segment_amount", amount.as_str())],
            );
            context.set_block(pos, state, known_shape);
        }
    }
}

/// The knob values, clamped to what the shipped units can apply.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Config {
    /// Vanilla-worths of short grass: 0 removes vanilla's patches, 1..=1+UNITS multiplies.
    grass: u32,
    /// Extra tall-grass patches: 0..=UNITS.
    tall_grass: u32,
    /// Vanilla-worths of the leaf-litter patch: 0 removes it, 1..=1+UNITS multiplies.
    leaf_litter: u32,
    /// The oak trees' generation frequency in fifths of vanilla's: 0..=OAK_UNITS.
    oak_trees: u32,
    /// The fallen trunks' frequency in fifths of vanilla's: 0..=FALLEN_UNITS.
    fallen_trunks: u32,
}

#[derive(Default)]
struct Mod;

/// Walk-through leaves: the part answers an empty collision shape for every leaf block, so the
/// player and the mobs move through the canopy. The leaves keep their look; only the physics
/// yields. The part answers nothing but this, statelessly, so the client's prediction and the
/// server always agree.
struct PassableLeaves;

impl BlockPart for PassableLeaves {
    fn block_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::CollisionShape)]
    }
    fn collision_shape(&self, _context: &dyn LoopContext, event: &mut CollisionShapeEvent<'_>) {
        *event.shape = Some(mod_api::VoxelShape::empty());
    }
}

/// The custom tree: a 1-wide vanilla oak trunk under a wide, filled, ragged canopy with a
/// rounded underside and a leaf skirt running down the trunk — everything the vanilla blob
/// foliage placer cannot express. Blocks and the ground rule are vanilla's; the shape is ours.
struct WideCanopyOak {
    log: BlockKey,
    leaves: BlockKey,
    litter: BlockKey,
    /// The blocks a trunk or arm log may replace (the `minecraft:replaceable` tag).
    replaceable: mod_api::TagKey,
}

impl FeatureType for WideCanopyOak {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = tree_field(context, "trunk_base")?;
        let trunk_rand = tree_field(context, "trunk_rand")?;
        let radius = tree_field(context, "canopy_radius")?;
        let skirt = tree_field(context, "skirt")?;

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // The tree plan, in relative coordinates (dx, dy from origin, dz), built before any
        // placement so the leaves' decay distances can be computed exactly: a 1-wide trunk,
        // four branch arms at the canopy's mid layers, the filled canopy discs with a ragged
        // rim and a rounded underside, and the sparse skirt rings below.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let mut logs: Vec<[i32; 3]> = (0..height).map(|dy| [0, dy, 0]).collect();
        for reach in 1..=3 {
            logs.push([reach, height - 3, 0]); // the x arms
            logs.push([-reach, height - 3, 0]);
            logs.push([0, height - 4, reach]); // the z arms
            logs.push([0, height - 4, -reach]);
        }
        let layers: [(i32, i32); 6] = [
            (1, radius.saturating_sub(2)), // the cap above the trunk
            (0, radius.saturating_sub(1)),
            (-1, radius),
            (-2, radius),
            (-3, radius.saturating_sub(1)), // the underside thins and rounds off
            (-4, radius.saturating_sub(2).max(1)),
        ];
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for (layer, &(from_top, layer_radius)) in layers.iter().enumerate() {
            let dy = top + from_top;
            let r2 = layer_radius * layer_radius;
            // The two widest layers fill solid; the others carry the ragged rim.
            let ragged = layer != 2 && layer != 3;
            for dx in -(layer_radius as i32)..=layer_radius as i32 {
                for dz in -(layer_radius as i32)..=layer_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 + layer_radius {
                        continue;
                    }
                    // Ragged rim: the disc's edge drops out by chance.
                    if ragged && dist > r2.saturating_sub(1) && context.random().next_int_bound(3) == 0
                    {
                        continue;
                    }
                    canopy.push([dx, dy, dz]);
                }
            }
        }
        // The skirt: narrow rings below the canopy's underside, hugging the trunk; the first
        // two fill, the lower ones thin out.
        for step in 0..skirt {
            let dy = top - 4 - step as i32 - 1;
            let ring_radius = if step < 2 { 2 } else { 1 };
            let r2 = ring_radius * ring_radius;
            for dx in -(ring_radius as i32)..=ring_radius as i32 {
                for dz in -(ring_radius as i32)..=ring_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 || dist < r2.saturating_sub(1) {
                        continue; // a ring, not a disc
                    }
                    if step >= 2 && context.random().next_int_bound(2) == 0 {
                        continue; // sparse
                    }
                    canopy.push([dx, dy, dz]);
                }
            }
        }

        let placed = place_tree_plan(
            context,
            origin,
            self.log,
            self.leaves,
            self.replaceable,
            &logs,
            &canopy,
        );
        place_litter(context, origin, self.litter);
        Ok(placed)
    }
}

/// The custom birch: a very long, straight trunk under a narrow, airy crown that starts low and
/// runs up the trunk — a silver birch's column, which vanilla's blob foliage cannot express.
struct ColumnarBirch {
    log: BlockKey,
    leaves: BlockKey,
    litter: BlockKey,
    /// The blocks a trunk log may replace (the `minecraft:replaceable` tag).
    replaceable: mod_api::TagKey,
}

impl FeatureType for ColumnarBirch {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let trunk_base = tree_field(context, "trunk_base")?;
        let trunk_rand = tree_field(context, "trunk_rand")?;
        let crown_start = tree_field(context, "crown_start")?;
        let radius = tree_field(context, "crown_radius")?;

        if !on_dirt_ground(context, origin) || crowded_by_trunks(context, origin) {
            return Ok(false);
        }

        // A straight trunk, and a crown from `crown_start` to the top: the lowest and highest
        // two layers thin to a single ring, the body keeps the configured radius, and the rim
        // cells drop out by chance — airy like a silver birch, never wide.
        let height = trunk_base + context.random().next_int_bound(trunk_rand + 1);
        let top = height - 1;
        let logs: Vec<[i32; 3]> = (0..height).map(|dy| [0, dy, 0]).collect();
        let mut canopy: Vec<[i32; 3]> = Vec::new();
        for dy in crown_start.min(top)..=top {
            let from_top = top - dy;
            let layer_radius = if from_top <= 1 || dy <= crown_start + 1 {
                1
            } else {
                radius
            };
            let r2 = layer_radius * layer_radius;
            for dx in -(layer_radius as i32)..=layer_radius as i32 {
                for dz in -(layer_radius as i32)..=layer_radius as i32 {
                    let dist = dx * dx + dz * dz;
                    if dist > r2 {
                        continue;
                    }
                    // The rim is ragged, and so are the thin ends: the crown stays airy.
                    if dist * 3 >= r2 && context.random().next_int_bound(3) == 0 {
                        continue;
                    }
                    canopy.push([dx, dy, dz]);
                }
            }
        }
        canopy.push([0, top + 1, 0]); // the tip above the trunk

        let placed = place_tree_plan(
            context,
            origin,
            self.log,
            self.leaves,
            self.replaceable,
            &logs,
            &canopy,
        );
        place_litter(context, origin, self.litter);
        Ok(placed)
    }
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        let config = read_config(cx).unwrap_or_else(|error| {
            log::warn!("better_forests: {error}; using the defaults");
            DEFAULTS
        });
        log::info!(
            "better_forests: grass {}, tall_grass {}, leaf_litter {}",
            config.grass, config.tall_grass, config.leaf_litter
        );
        // The custom tree algorithms: a 1-wide oak trunk under a wide filled canopy with a
        // ragged underside and a leaf skirt, and a birch's long straight trunk under a narrow
        // crown that starts low — vanilla blocks, vanilla's ground rule. The keys resolve before
        // the registration calls, which take the registrar's only borrow.
        let log = r.block_key("minecraft:oak_log");
        let leaves = r.block_key("minecraft:oak_leaves");
        let birch_log = r.block_key("minecraft:birch_log");
        let birch_leaves = r.block_key("minecraft:birch_leaves");
        let litter = r.block_key("minecraft:leaf_litter");
        let schema = vec![
            DatapackField::with_default(
                "trunk_base",
                DatapackFieldKind::Int { min: 1, max: 32 },
                DatapackValue::Int(8),
            ),
            DatapackField::with_default(
                "trunk_rand",
                DatapackFieldKind::Int { min: 0, max: 16 },
                DatapackValue::Int(2),
            ),
            DatapackField::with_default(
                "canopy_radius",
                DatapackFieldKind::Int { min: 1, max: 8 },
                DatapackValue::Int(4),
            ),
            DatapackField::with_default(
                "skirt",
                DatapackFieldKind::Int { min: 0, max: 6 },
                DatapackValue::Int(3),
            ),
        ];
        let birch_schema = vec![
            DatapackField::with_default(
                "trunk_base",
                DatapackFieldKind::Int { min: 1, max: 32 },
                DatapackValue::Int(12),
            ),
            DatapackField::with_default(
                "trunk_rand",
                DatapackFieldKind::Int { min: 0, max: 16 },
                DatapackValue::Int(4),
            ),
            DatapackField::with_default(
                "crown_start",
                DatapackFieldKind::Int { min: 1, max: 32 },
                DatapackValue::Int(4),
            ),
            DatapackField::with_default(
                "crown_radius",
                DatapackFieldKind::Int { min: 1, max: 8 },
                DatapackValue::Int(2),
            ),
        ];
        let replaceable = r.tag_key("minecraft:replaceable");
        r.register_feature_type(
            "wide_canopy_oak",
            schema,
            WideCanopyOak {
                log,
                leaves,
                litter,
                replaceable,
            },
        );
        r.register_feature_type(
            "columnar_birch",
            birch_schema,
            ColumnarBirch {
                log: birch_log,
                leaves: birch_leaves,
                litter,
                replaceable,
            },
        );
        // The leaves lose their collision, all of them, by tag.
        r.block_part_tag("minecraft:leaves", PassableLeaves);
        // The same part attached directly to the forest family's leaf blocks — the tag route
        // appeared dead in this build (the part was never asked), so both paths carry it.
        for name in [
            "minecraft:oak_leaves",
            "minecraft:birch_leaves",
            "minecraft:dark_oak_leaves",
            "minecraft:pale_oak_leaves",
        ] {
            let key = r.block_key(name);
            r.block_part(key, PassableLeaves);
        }
        // Every addition is one unit of a vanilla placement shape beside vanilla's own patch, so
        // vanilla's features keep their seeds and the total is the knob x vanilla's attempts. A
        // knob of 0 takes vanilla's patch out instead: the game applies every addition, then
        // every removal, so the two never interact.
        let add = |id: String, biomes: &[&str]| BiomeModifier {
            biomes: biomes.iter().map(|b| b.to_string()).collect(),
            operation: BiomeModifierOperation::AddFeatures {
                features: vec![format!("better_forests:{id}")],
                step: "vegetal_decoration".into(),
            },
        };
        let remove = |features: &[&str], biomes: &[&str]| BiomeModifier {
            biomes: biomes.iter().map(|b| b.to_string()).collect(),
            operation: BiomeModifierOperation::RemoveFeatures {
                features: features.iter().map(|f| f.to_string()).collect(),
                steps: vec!["vegetal_decoration".into()],
            },
        };
        match config.grass {
            0 => {
                if let Err(error) =
                    r.declare_biome_modifier("remove_vanilla_grass", remove(&[GRASS_PATCH, FLOWER_GRASS_PATCH], GRASS_BIOMES))
                {
                    log::error!("better_forests: grass removal refused: {error:?}");
                }
            }
            grass => {
                for unit in 1..=grass.saturating_sub(1).min(UNITS) {
                    if let Err(error) = r.declare_biome_modifier(
                        &format!("forest_unit_{unit}"),
                        add(format!("forest_unit_{unit}"), FOREST_BIOMES),
                    ) {
                        log::error!("better_forests: forest unit {unit} refused: {error:?}");
                    }
                    if let Err(error) = r.declare_biome_modifier(
                        &format!("flower_unit_{unit}"),
                        add(format!("flower_unit_{unit}"), &["minecraft:flower_forest"]),
                    ) {
                        log::error!("better_forests: flower unit {unit} refused: {error:?}");
                    }
                }
            }
        }
        for unit in 1..=config.tall_grass.min(UNITS) {
            if let Err(error) = r.declare_biome_modifier(
                &format!("tall_unit_{unit}"),
                add(format!("tall_unit_{unit}"), GRASS_BIOMES),
            ) {
                log::error!("better_forests: tall unit {unit} refused: {error:?}");
            }
        }
        match config.leaf_litter {
            0 => {
                if let Err(error) =
                    r.declare_biome_modifier("remove_vanilla_litter", remove(&[LITTER_PATCH], GRASS_BIOMES))
                {
                    log::error!("better_forests: litter removal refused: {error:?}");
                }
            }
            litter => {
                for unit in 1..=litter.saturating_sub(1).min(UNITS) {
                    if let Err(error) = r.declare_biome_modifier(
                        &format!("litter_unit_{unit}"),
                        add(format!("litter_unit_{unit}"), GRASS_BIOMES),
                    ) {
                        log::error!("better_forests: litter unit {unit} refused: {error:?}");
                    }
                }
            }
        }
        // The tree swap at a multiple of vanilla's frequency: the vanilla composite placed
        // features go out of forest and flower_forest, and `oak_trees` fifths of the custom
        // composite go in — oaks and the birch share only, no vanilla tree models. Each unit is
        // one copy at a plain fifth of vanilla's attempt count; five units make vanilla's
        // frequency (10 of ~10.1 attempts). The trees join only the two biomes whose vanilla
        // tree features they replace. The game applies every addition before every removal, so
        // the order here is only for reading.
        let tree_removals: [(&str, &[&str]); 2] = [
            ("forest_trees", &["minecraft:forest"]),
            ("flower_forest_trees", &["minecraft:flower_forest"]),
        ];
        for (id, biomes) in tree_removals {
            if let Err(error) = r.declare_biome_modifier(
                &format!("remove_{id}"),
                remove(if id == "forest_trees" {
                    &["minecraft:trees_birch_and_oak_leaf_litter"]
                } else {
                    &["minecraft:trees_flower_forest"]
                }, biomes),
            ) {
                log::error!("better_forests: {id} removal refused: {error:?}");
            }
        }
        for unit in 1..=config.oak_trees.min(OAK_UNITS) {
            if let Err(error) = r.declare_biome_modifier(
                &format!("oak_unit_{unit}"),
                add(format!("oak_unit_{unit}"), &["minecraft:forest"]),
            ) {
                log::error!("better_forests: oak unit {unit} refused: {error:?}");
            }
            if let Err(error) = r.declare_biome_modifier(
                &format!("oak_flower_unit_{unit}"),
                add(format!("oak_flower_unit_{unit}"), &["minecraft:flower_forest"]),
            ) {
                log::error!("better_forests: oak flower unit {unit} refused: {error:?}");
            }
        }
        // The birch forests: vanilla's birch trees go out and the custom columnar birches take
        // their place at vanilla's frequency — one placed feature each, with vanilla's own
        // count and filters. These are not the `oak_trees` units: a birch forest keeps its
        // composition of birches, only the model changes.
        for (vanilla, custom, biomes) in [
            ("minecraft:trees_birch", "birch_forest_trees", &["minecraft:birch_forest"][..]),
            (
                "minecraft:birch_tall",
                "old_growth_birch_trees",
                &["minecraft:old_growth_birch_forest"][..],
            ),
        ] {
            if let Err(error) =
                r.declare_biome_modifier(&format!("remove_{custom}"), remove(&[vanilla], biomes))
            {
                log::error!("better_forests: {custom} removal refused: {error:?}");
            }
            if let Err(error) = r.declare_biome_modifier(
                &format!("add_{custom}"),
                add(custom.to_string(), biomes),
            ) {
                log::error!("better_forests: {custom} refused: {error:?}");
            }
        }
        // The fallen trunks: the composites carry none any more, so the knob owns them all.
        // Each unit is a fifth of vanilla's rare rate (a weighted count that mostly draws 0),
        // attached to exactly the two biomes vanilla's fallen trees generated in.
        for unit in 1..=config.fallen_trunks.min(FALLEN_UNITS) {
            if let Err(error) = r.declare_biome_modifier(
                &format!("fallen_unit_{unit}"),
                add(
                    format!("fallen_unit_{unit}"),
                    &["minecraft:forest", "minecraft:flower_forest"],
                ),
            ) {
                log::error!("better_forests: fallen unit {unit} refused: {error:?}");
            }
        }
    }
}

/// Reads the three knobs from the game's `config/better_forests.toml`, creating the file with
/// the defaults when it is missing. Values above a knob's range are clamped; 0 is allowed.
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
