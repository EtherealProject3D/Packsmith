//! Convert only the unpublished staging directory. Every proposed vanilla
//! destination must exist in the selected client, including inferred renames.
use crate::pack::{Version, atomic, files, texture};
use anyhow::{Result, ensure};
use serde_json::{Value as V, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::{self, File},
    io::Read,
    path::Path,
};
use zip::ZipArchive;

const PREFIX: &str = "assets/minecraft/textures/";
fn version_pair(v: &V) -> Option<(u64, u64)> {
    if let Some(n) = v.as_u64() {
        return Some((n, 0));
    }
    Some((
        v.get(0)?.as_u64()?,
        v.get(1).and_then(V::as_u64).unwrap_or(0),
    ))
}
pub fn format_of(meta: &V) -> Option<(u64, u64)> {
    let pack = &meta["pack"];
    version_pair(&pack["max_format"])
        .or_else(|| version_pair(&pack["pack_format"]))
        .or_else(|| version_pair(&pack["min_format"]))
}

fn block_names(name: &str) -> Vec<String> {
    let mut list = vec![name.to_string()];
    let direct = match name {
        "chain" => "iron_chain",
        "quartz_pillar" => "quartz_pillar_side",
        "purpur_pillar" => "purpur_pillar_side",
        "stonebrick" => "stone_bricks",
        "stonebrick_cracked" => "cracked_stone_bricks",
        "stonebrick_mossy" => "mossy_stone_bricks",
        "stonebrick_carved" => "chiseled_stone_bricks",
        "brick" => "bricks",
        "nether_brick" => "nether_bricks",
        "end_bricks" => "end_stone_bricks",
        "grass_top" => "grass_block_top",
        "grass_side" => "grass_block_side",
        "grass_side_overlay" => "grass_block_side_overlay",
        "grass_side_snowed" => "grass_block_snow",
        "tallgrass" | "grass" => "short_grass",
        "grass_path_top" => "dirt_path_top",
        "grass_path_side" => "dirt_path_side",
        "flower_rose" => "poppy",
        "flower_dandelion" => "dandelion",
        "web" => "cobweb",
        "stone_granite" => "granite",
        "stone_andesite" => "andesite",
        "stone_diorite" => "diorite",
        "stone_granite_smooth" => "polished_granite",
        "stone_diorite_smooth" => "polished_diorite",
        "stone_andesite_smooth" => "polished_andesite",
        "hardened_clay" => "terracotta",
        "sandstone_normal" => "sandstone",
        "red_sandstone_normal" => "red_sandstone",
        "ice_packed" => "packed_ice",
        "portal" => "nether_portal",
        "quartz_block_lines" => "quartz_pillar_side",
        "quartz_block_lines_top" => "quartz_pillar_top",
        "furnace_front_off" => "furnace_front",
        "redstone_lamp_off" => "redstone_lamp",
        "torch_on" => "torch",
        "rail_normal" => "rail",
        "rail_normal_turned" => "rail_corner",
        "rail_golden" => "powered_rail",
        "rail_golden_powered" => "powered_rail_on",
        _ => "",
    };
    if !direct.is_empty() {
        list.push(direct.into())
    }
    for (old, new) in [
        ("planks_", "planks"),
        ("leaves_", "leaves"),
        ("sapling_", "sapling"),
        ("wool_colored_", "wool"),
        ("glass_", "stained_glass"),
        ("glass_pane_top_", "stained_glass_pane_top"),
        ("concrete_", "concrete"),
        ("concrete_powder_", "concrete_powder"),
        ("hardened_clay_stained_", "terracotta"),
        ("glazed_terracotta_", "glazed_terracotta"),
        ("shulker_top_", "shulker_box"),
    ] {
        if let Some(value) = name.strip_prefix(old) {
            let color = if value == "silver" {
                "light_gray"
            } else {
                value
            };
            list.push(format!("{color}_{new}"));
        }
    }
    if let Some(log) = name.strip_prefix("log_") {
        if let Some(wood) = log.strip_suffix("_top") {
            list.push(format!("{wood}_log_top"))
        } else {
            list.push(format!("{log}_log"))
        }
    }
    list
}

pub fn mapped(key: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    if exists(key) {
        return Some(key.into());
    }
    let id = key.strip_prefix(PREFIX)?.strip_suffix(".png")?;
    let (dir, name) = id.split_once('/')?;
    let mut names = vec![];
    match dir {
        "blocks" | "block" => {
            for n in block_names(name) {
                names.push(format!("block/{n}"))
            }
        }
        "items" | "item" => {
            names.push(format!("item/{name}"));
            let item = match name {
                "apple_golden" => "golden_apple",
                "porkchop_cooked" => "cooked_porkchop",
                "beef_cooked" => "cooked_beef",
                "fish_cod_raw" => "cod",
                "fish_salmon_raw" => "salmon",
                "door_wood" => "oak_door",
                "door_iron" => "iron_door",
                "sign" => "oak_sign",
                "book_normal" => "book",
                "book_enchanted" => "enchanted_book",
                "chain" => "iron_chain",
                "reeds" => "sugar_cane",
                "speckled_melon" => "glistering_melon_slice",
                "melon" => "melon_slice",
                _ => "",
            };
            if !item.is_empty() {
                names.push(format!("item/{item}"))
            }
            for (old, new) in [("wood_", "wooden_"), ("gold_", "golden_")] {
                if let Some(t) = name.strip_prefix(old) {
                    names.push(format!("item/{new}{t}"))
                }
            }
        }
        "entity" => {
            let renamed = match name {
                "armorstand/wood" => "armorstand/armorstand",
                "turtle/big_sea_turtle" => "turtle/turtle",
                "enchanting_table_book" => "enchantment/enchanting_table_book",
                "end_gateway_beam" => "end_portal/end_gateway_beam",
                "cow/red_mooshroom" => "cow/mooshroom_red",
                "cow/brown_mooshroom" => "cow/mooshroom_brown",
                "projectiles/spectral_arrow" => "projectiles/arrow_spectral",
                "projectiles/tipped_arrow" => "projectiles/arrow_tipped",
                _ => "",
            };
            if !renamed.is_empty() {
                names.push(format!("entity/{renamed}"))
            }
            if let Some((animal, variant)) = name.split_once('/') {
                if animal == variant && matches!(animal, "pig" | "cow" | "chicken") {
                    names.push(format!("entity/{animal}/{animal}_temperate"));
                    names.push(format!("entity/{animal}/temperate_{animal}"));
                }
                let v = variant
                    .strip_suffix(&format!("_{animal}"))
                    .unwrap_or(variant);
                names.push(format!("entity/{animal}/{animal}_{v}"));
                if name == "fox/snow_fox_sleep" {
                    names.push("entity/fox/fox_snow_sleep".into())
                }
            } else {
                names.push(format!("entity/{name}/{name}"));
                if let Some((group, _)) = name.split_once('_') {
                    names.push(format!("entity/{group}/{name}"))
                }
            }
        }
        "environment" => names.push(format!("environment/celestial/{name}")),
        "trims" if name.starts_with("color_palettes/") => {
            names.push(format!("palettes/trim/{}", &name[15..]))
        }
        "models" if name.starts_with("armor/") => {
            for (suffix, slot) in [("_layer_1", "humanoid"), ("_layer_2", "humanoid_leggings")] {
                if let Some(material) = name[6..].strip_suffix(suffix) {
                    names.push(format!("entity/equipment/{slot}/{material}"));
                }
            }
        }
        _ => {}
    }
    names
        .into_iter()
        .map(|n| format!("{PREFIX}{n}.png"))
        .find(|p| exists(p))
}

// Compare stock client art, never the artist's replacement pixels. Reject
// repeated signatures, then compare full bytes before accepting a match.
fn infer(
    old: &Version,
    new: &Version,
    keys: &[String],
    target: &HashSet<String>,
) -> Result<HashMap<String, String>> {
    let mut from = ZipArchive::new(File::open(&old.jar)?)?;
    let mut to = ZipArchive::new(File::open(&new.jar)?)?;
    let mut unique = HashMap::new();
    for k in target {
        let f = to.by_name(k)?;
        unique
            .entry((f.size(), f.crc32()))
            .and_modify(|v| *v = None)
            .or_insert(Some(k));
    }
    let mut result = HashMap::new();
    let mut seen = HashSet::new();
    let mut repeated = HashSet::new();
    for k in keys {
        let Ok(mut file) = from.by_name(k) else {
            continue;
        };
        let Some(Some(next)) = unique.get(&(file.size(), file.crc32())) else {
            continue;
        };
        if file.size() > 64 * 1024 * 1024 {
            continue;
        }
        let mut a = vec![];
        let mut b = vec![];
        file.read_to_end(&mut a)?;
        drop(file);
        if from.index_for_name(next).is_some() {
            continue;
        }
        to.by_name(next)?.read_to_end(&mut b)?;
        if a == b {
            if !seen.insert(*next) {
                repeated.insert(*next);
            }
            result.insert(k.clone(), (*next).clone());
        }
    }
    result.retain(|_, new| !repeated.contains(new));
    Ok(result)
}

fn rewrite_model(model: &mut V, moves: &BTreeMap<String, String>) -> bool {
    let mut changed = false;
    if let Some(refs) = model.get_mut("textures").and_then(V::as_object_mut) {
        for entry in refs.values_mut() {
            let Some(id) = entry.as_str() else { continue };
            let short = id.strip_prefix("minecraft:").unwrap_or(id);
            if let Some(dest) = moves.get(&format!("{PREFIX}{short}.png")) {
                *entry = json!(format!("minecraft:{}", &dest[PREFIX.len()..dest.len() - 4]));
                changed = true;
            }
        }
    }
    changed
}

pub fn convert(root: &Path, meta: &mut V, version: &Version, versions: &[Version]) -> Result<V> {
    let old = format_of(meta);
    let new = (version.major, version.minor);
    let jar = ZipArchive::new(File::open(&version.jar)?)?;
    let target: HashSet<_> = jar
        .file_names()
        .flatten()
        .filter(|k| k.starts_with(PREFIX) && texture(k))
        .map(|k| k.into_owned())
        .collect();
    ensure!(
        !target.is_empty(),
        "The selected client has no vanilla textures."
    );
    let all = files(root)?;
    let keys: Vec<_> = all
        .iter()
        .filter(|k| k.starts_with(PREFIX) && texture(k) && !target.contains(*k))
        .cloned()
        .collect();
    let mut review = vec![];
    if old.is_some_and(|n| n > new) {
        review.push(
            "The selected format is older than the source. Check for unsupported features."
                .to_string(),
        );
    }
    let mut inferred = HashMap::new();
    if let Some(src) = versions
        .iter()
        .find(|v| Some((v.major, v.minor)) == old && v.jar != version.jar)
    {
        match infer(src, version, &keys, &target) {
            Ok(map) => inferred = map,
            Err(_) => review.push(
                "Could not compare both original clients. Only known renames were used.".into(),
            ),
        }
    }
    let mut moves = BTreeMap::new();
    for k in keys {
        let Some(dest) = mapped(&k, |p| target.contains(p)).or_else(|| inferred.remove(&k)) else {
            let issue = if k.contains("/entity/bed/")
                || k.contains("/entity/signs/")
                || k.ends_with("/moon_phases.png")
                || k.ends_with("/gui/icons.png")
                || k.ends_with("/gui/widgets.png")
            {
                "Check sheet layout"
            } else {
                "No match"
            };
            review.push(format!("{issue} · {k}"));
            continue;
        };
        let side = format!("{dest}.mcmeta");
        if root.join(&dest).try_exists()? || root.join(&side).try_exists()? {
            review.push(format!("Target exists · {k} → {dest}"));
            continue;
        }
        fs::create_dir_all(root.join(&dest).parent().unwrap())?;
        fs::rename(root.join(&k), root.join(&dest))?;
        let src = root.join(format!("{k}.mcmeta"));
        if src.try_exists()? {
            fs::rename(src, root.join(&side))?
        }
        moves.insert(k, dest);
    }
    let mut models = 0;
    for k in &all {
        if k.starts_with("assets/") && k.contains("/models/") && k.ends_with(".json") {
            let path = root.join(k);
            if fs::metadata(&path)?.len() > 4 * 1024 * 1024 {
                review.push(format!("Large model · {k}"));
                continue;
            }
            let Ok(mut model) = serde_json::from_reader::<_, V>(File::open(&path)?) else {
                review.push(format!("Check model · {k}"));
                continue;
            };
            if model.get("overrides").is_some() {
                review.push(format!("Check item overrides · {k}"));
            }
            if rewrite_model(&mut model, &moves) {
                atomic(&path, &serde_json::to_vec_pretty(&model)?)?;
                models += 1;
            }
        }
    }
    if all
        .iter()
        .any(|k| k.contains("/shaders/") || k.contains("/optifine/") || k.contains("/atlases/"))
    {
        review.push(
            "Custom shaders, OptiFine settings and atlas definitions need an in-game check.".into(),
        );
    }
    if let Some(entries) = meta
        .pointer_mut("/overlays/entries")
        .and_then(V::as_array_mut)
    {
        review.push("Check version-specific overlays. Overlay artwork was left unchanged.".into());
        for entry in entries {
            if version.major >= 65
                && let Some(fields) = entry.as_object_mut()
                && let Some(range) = fields.remove("formats")
            {
                let min = range
                    .get("min_inclusive")
                    .or_else(|| range.get(0))
                    .unwrap_or(&range);
                let max = range
                    .get("max_inclusive")
                    .or_else(|| range.get(1))
                    .unwrap_or(&range);
                fields.entry("min_format").or_insert(min.clone());
                fields.entry("max_format").or_insert(max.clone());
            }
        }
    }
    version.apply_format(meta["pack"].as_object_mut().unwrap());
    Ok(
        json!({"from":old,"to":new,"version":version.id,"moved":moves,"models":models,"review":review}),
    )
}
