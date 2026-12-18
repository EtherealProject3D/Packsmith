//! A development project uses an existing assets tree. All Packsmith state
//! and snapshots belong to the private project directory, outside that tree.
use crate::{Studio, pack::*, unique};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, from_reader};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

fn own_texture(key: &str) -> bool {
    texture(key)
        && !key
            .split('/')
            .nth(1)
            .unwrap_or_default()
            .eq_ignore_ascii_case("minecraft")
}
fn resources(selected: &Path) -> Result<PathBuf> {
    ensure!(
        selected.is_dir(),
        "Choose the mod's development folder, not a JAR."
    );
    let mut candidates = Vec::new();
    if selected.ends_with("assets") {
        candidates.push(
            selected
                .parent()
                .context("Select the resources folder.")?
                .to_owned(),
        );
    } else {
        for sub in [
            "src/main/resources",
            "src/client/resources",
            "src/main/generated",
            "resources",
            "",
        ] {
            let path = if sub.is_empty() {
                selected.to_owned()
            } else {
                selected.join(sub)
            };
            if path.join("assets").is_dir() {
                candidates.push(path)
            }
        }
    }
    ensure!(
        candidates.len() <= 1,
        "Multiple asset roots found. Choose the specific resources folder you want to edit."
    );
    let path=candidates.pop().context("Select a mod project containing src/main/resources/assets, or its resources or assets folder.")?;
    ensure!(
        path.join("assets")
            .canonicalize()?
            .starts_with(selected.canonicalize()?),
        "The assets directory points outside the selected folder."
    );
    Ok(path)
}
impl Studio {
    pub fn open_mod(&mut self, selected: &Path) -> Result<Value> {
        let root = resources(selected)?;
        if let Some(id) = self.existing_tab(&root) {
            ensure!(
                self.pack
                    .iter()
                    .chain(self.parked.values())
                    .any(|p| p.dir == id && p.p.mod_source),
                "This folder is already open as a pack."
            );
            self.switch(&id)?;
        } else if let Some(dir) = self.recognize(&root, true)? {
            self.reopen_at(dir, &root)?;
        } else {
            fs::create_dir_all(&self.root)?;
            ensure!(
                !self.root.canonicalize()?.starts_with(root.canonicalize()?),
                "Choose a source folder outside Packsmith's storage."
            );
            let mut p = Project::new(
                Version {
                    id: "Mod source".into(),
                    ..Default::default()
                },
                None,
            );
            p.mod_source = true;
            let project =
                if root.ends_with("src/main/resources") || root.ends_with("src/client/resources") {
                    root.ancestors().nth(3).unwrap_or(&root)
                } else {
                    &root
                };
            p.name = project
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            p.live = Some(root);
            let dir = unique(&self.root, &format!("Mod {}", p.name));
            let pack = Pack::load(dir, p, true)?;
            fs::create_dir(&pack.dir)?;
            pack.save()?;
            self.activate(pack)?;
        }
        Ok(self.pack.as_ref().unwrap().overview())
    }
}
impl Pack {
    pub(crate) fn load_mod(dir: PathBuf, mut p: Project) -> Result<Self> {
        let root = p.live.as_ref().context("Missing mod source folder.")?;
        let mut assets = BTreeMap::new();
        let mut models = BTreeMap::new();
        let mut warnings = vec![];
        let tree = root.join("assets");
        let base = tree.canonicalize()?;
        ensure!(
            base.starts_with(root.canonicalize()?),
            "Assets must be inside the mod folder."
        );
        for relative in files(&tree)? {
            let key = format!("assets/{relative}");
            if crate::references::model_file(&key)
                && fs::metadata(root.join(&key))?.len() < 131072
                && let Ok(model) = from_reader(fs::File::open(root.join(&key))?)
            {
                models.insert(key, model);
                continue;
            }
            if !own_texture(&key) {
                continue;
            }
            let path = root.join(&key);
            ensure!(
                path.canonicalize()?.starts_with(&base),
                "Asset outside the mod folder."
            );
            let saved = dir.join("Source").join(&key);
            let original = if saved.is_file() { &saved } else { &path };
            if fs::metadata(original)?.len() > 64 * 1024 * 1024 {
                warnings.push(format!("Skipped oversized texture {key}"));
                continue;
            }
            let bytes = fs::read(original)?;
            if crate::upscale::dimensions(&bytes).is_none() {
                warnings.push(format!("Invalid PNG {key}"));
                continue;
            }
            let mut a = Asset {
                bytes,
                stamp: stamp(&path),
                imported: true,
                modded: true,
                jar_meta: read_sidecar(&original.with_extension("png.mcmeta"))?,
                ..Default::default()
            };
            a.set_meta(read_sidecar(&path.with_extension("png.mcmeta"))?);
            let state = p.states.entry(key.clone()).or_default();
            if !state.working {
                state.prepared = a.stamp;
            }
            state.imported = true;
            state.working = true;
            state.included = true;
            assets.insert(key, a);
        }
        ensure!(
            !assets.is_empty(),
            "No mod texture PNGs found under assets/<mod id>/textures. Shared minecraft files are read-only."
        );
        Ok(Self {
            dir,
            p,
            assets,
            models,
            warnings,
        })
    }
    pub(crate) fn check_source(&self, key: &str) -> Result<()> {
        ensure!(
            self.p.mod_source && own_texture(key) && self.assets.contains_key(key),
            "Only an existing mod source PNG can be edited."
        );
        let file = self.work(key);
        let root = self
            .p
            .live
            .as_ref()
            .context("Missing source folder.")?
            .canonicalize()?;
        let side = file.with_extension("png.mcmeta");
        ensure!(
            file.is_file()
                && !file.is_symlink()
                && !side.is_symlink()
                && file.canonicalize()?.starts_with(root.join("assets")),
            "Source PNG moved or is outside the mod assets folder."
        );
        Ok(())
    }
}
impl Studio {
    pub(crate) fn mod_edit_path(&mut self, key: &str, to: &Path) -> Result<PathBuf> {
        let source = self.pack.as_mut().context("Open a mod source project.")?;
        crate::location::check_location(&source.dir, &source.p)?;
        source.check_source(key)?;
        let dest = if source.dir == to {
            source
        } else {
            let pack = self
                .parked
                .get_mut(to)
                .filter(|p| !p.p.mod_source)
                .context("Choose an open resource pack.")?;
            let check = pack.transfer_check(key)?;
            if check["overwrite"] != true {
                ensure!(
                    check["conflict"] != true,
                    "This pack has a saved copy or metadata. Review it in the pack before replacing it."
                );
                let png = fs::read(source.work(key))?;
                crate::upscale::validate(&png)?;
                let meta = read_sidecar(&source.work(&format!("{key}.mcmeta")))?;
                pack.receive(key, &png, meta.as_deref(), &check)?;
                pack.save()?;
            }
            pack
        };
        let path = crate::working_png(dest, key)?;
        dest.snapshot(key)?;
        Ok(path)
    }
}
