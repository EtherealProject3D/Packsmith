//! Index mod block and item models by the exact texture path. Parent texture
//! slots are inherited only when the child did not supply a replacement.
use crate::pack::{Pack, safe, texture};
use std::collections::{BTreeMap, BTreeSet};

pub fn model_file(path: &str) -> bool {
    path.starts_with("assets/")
        && (path.contains("/models/block/") || path.contains("/models/item/"))
        && path.ends_with(".json")
        && safe(path)
}
fn resource(value: &str, dir: &str, ext: &str) -> String {
    let (ns, path) = value.split_once(':').unwrap_or(("minecraft", value));
    format!("assets/{ns}/{dir}/{path}.{ext}")
}
type Uses<'a> = BTreeMap<String, BTreeMap<&'a str, Vec<(&'a str, bool)>>>;
impl Pack {
    pub fn references(&self) -> Uses<'_> {
        let mut uses = Uses::new();
        for (path, model) in &self.models {
            let Some((ns, name)) = path
                .strip_prefix("assets/")
                .and_then(|p| p.split_once("/models/"))
            else {
                continue;
            };
            if ns == "minecraft" {
                continue;
            }
            let mut slots = BTreeMap::new();
            let mut seen = BTreeSet::new();
            let mut next = Some(model);
            while let Some(m) = next {
                if let Some(textures) = m["textures"].as_object() {
                    for (slot, v) in textures {
                        if let Some(s) = v.as_str() {
                            slots.entry(slot).or_insert(s);
                        }
                    }
                }
                let Some(parent) = m["parent"].as_str() else {
                    break;
                };
                if !seen.insert(parent) || seen.len() >= 32 {
                    break;
                }
                next = self.models.get(&resource(parent, "models", "json"));
            }
            // Aliases (#side, #particle, etc.) resolve to the concrete slot
            // already present in this set. Do not invent paths for variables.
            let keys: BTreeSet<_> = slots
                .values()
                .filter(|v| !v.starts_with('#') && !v.is_empty())
                .map(|v| resource(v, "textures", "png"))
                .filter(|k| texture(k))
                .collect();
            let shared = |k: &String| {
                k.starts_with("assets/minecraft/")
                    && self
                        .assets
                        .get(k)
                        .is_some_and(|a| !a.modded && !a.bytes.is_empty())
            };
            let mixed = keys.iter().any(shared)
                && keys
                    .iter()
                    .any(|k| !k.starts_with("assets/minecraft/") && self.assets.contains_key(k));
            for k in keys {
                uses.entry(k)
                    .or_default()
                    .entry(ns)
                    .or_default()
                    .push((name.trim_end_matches(".json"), mixed));
            }
        }
        uses
    }
}
