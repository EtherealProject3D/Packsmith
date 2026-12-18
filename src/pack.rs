use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, ImageFormat, imageops::FilterType};
use serde::{Deserialize, Serialize};
use serde_json::{Value as V, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use walkdir::WalkDir;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Version {
    pub jar: PathBuf,
    pub id: String,
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) built: String,
}
impl Version {
    pub fn apply_format(&self, pack: &mut serde_json::Map<String, V>) {
        for field in [
            "min_format",
            "max_format",
            "pack_format",
            "supported_formats",
        ] {
            pack.remove(field);
        }
        if self.major >= 65 {
            for field in ["min_format", "max_format"] {
                pack.insert(field.into(), json!([self.major, self.minor]));
            }
        } else {
            pack.insert("pack_format".into(), json!(self.major));
        }
    }
}
pub fn inspect(path: &Path) -> Result<Version> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    ensure!(
        zip.index_for_name("assets/minecraft/textures/block/stone.png")
            .is_some(),
        "Choose a Java client JAR containing textures."
    );
    let data: V = serde_json::from_reader(zip.by_name("version.json")?.take(65536))?;
    let v = &data["pack_version"];
    Ok(Version {
        jar: path.into(),
        id: data["id"].as_str().context("Missing version ID")?.into(),
        major: v["resource_major"]
            .as_u64()
            .or(v["resource"].as_u64())
            .context("Missing resource format")?,
        minor: v["resource_minor"].as_u64().unwrap_or(0),
        built: data["build_time"].as_str().unwrap_or("").into(),
    })
}
pub fn discover() -> (Vec<Version>, Vec<PathBuf>) {
    let base = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
    let mut versions = vec![];
    for dir in [
        "ModrinthApp/meta/versions",
        ".minecraft/versions",
        "PrismLauncher/libraries/com/mojang/minecraft",
    ] {
        for f in WalkDir::new(base.join(dir))
            .max_depth(2)
            .into_iter()
            .flatten()
        {
            if f.path().extension().is_some_and(|s| s == "jar")
                && let Ok(v) = inspect(f.path())
            {
                versions.push(v)
            }
        }
    }
    versions.sort_by(|a, b| b.built.cmp(&a.built));
    versions.dedup_by(|a, b| a.id == b.id);
    let mut mods = WalkDir::new(base.join("ModrinthApp/profiles"))
        .max_depth(1)
        .min_depth(1)
        .into_iter()
        .flatten()
        .map(|e| e.into_path().join("mods"))
        .filter(|p| p.is_dir())
        .collect::<Vec<_>>();
    mods.sort();
    (versions, mods)
}

pub fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().context("Missing directory")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}
pub(crate) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().context("Missing directory")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist_noclobber(path)?;
    Ok(())
}
pub(crate) fn read_sidecar(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
pub(crate) fn set_sidecar(path: &Path, meta: Option<&[u8]>) -> Result<()> {
    if let Some(bytes) = meta {
        atomic(path, bytes)?;
    } else if path.try_exists()? {
        fs::remove_file(path)?;
    }
    Ok(())
}
pub(crate) fn safe(name: &str) -> bool {
    name.len() < 1024
        && name.split('/').all(|part| {
            let base = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            !part.is_empty()
                && !part.ends_with([' ', '.'])
                && !part.contains(['\\', ':', '*', '?', '"', '<', '>', '|', '\0'])
                && !matches!(
                    base.as_str(),
                    "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
                )
                && !(base.len() == 4
                    && base.as_bytes()[3].is_ascii_digit()
                    && (base.starts_with("COM") || base.starts_with("LPT")))
        })
}
pub(crate) fn texture(key: &str) -> bool {
    key.starts_with("assets/")
        && key.split('/').nth(2) == Some("textures")
        && key.ends_with(".png")
        && safe(key)
}
pub(crate) fn files(root: &Path) -> Result<Vec<String>> {
    let mut list = vec![];
    if root.is_dir() {
        for entry in WalkDir::new(root) {
            let f = entry?;
            if f.file_type().is_file() {
                let key = f
                    .path()
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                ensure!(safe(&key), "Unsupported filename: {key}");
                list.push(key);
            }
        }
    }
    Ok(list)
}
pub(crate) fn metadata(dir: &Path) -> Result<V> {
    let file = File::open(dir.join("pack.mcmeta"))
        .context("Select the pack folder or ZIP containing pack.mcmeta.")?;
    let val: V =
        serde_json::from_reader(file.take(4 * 1024 * 1024)).context("Invalid pack.mcmeta")?;
    ensure!(val["pack"].is_object(), "No pack section in pack.mcmeta.");
    Ok(val)
}
pub(crate) fn archive_root(zip: &ZipArchive<File>) -> Result<String> {
    Ok(zip
        .file_names()
        .flatten()
        .filter(|k| *k == "pack.mcmeta" || k.ends_with("/pack.mcmeta"))
        .min_by_key(|k| k.len())
        .context("This ZIP has no pack.mcmeta.")?
        .trim_end_matches("pack.mcmeta")
        .to_owned())
}
pub fn import(src: &Path, out: &Path) -> Result<V> {
    let mut total = 0u64;
    let mut copy = |key: &str, reader: &mut dyn Read, len: u64| -> Result<()> {
        ensure!(safe(key), "Unsafe path in pack: {key}");
        total = total.saturating_add(len);
        ensure!(
            total <= 16 * 1024 * 1024 * 1024 && len <= 536870912,
            "Pack exceeds the 16 GB total or 512 MB per-file limit."
        );
        let path = out.join(key);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut dest = File::create_new(&path)?;
        ensure!(
            std::io::copy(&mut reader.take(len + 1), &mut dest)? == len,
            "Incomplete file: {key}"
        );
        Ok(())
    };
    if src.is_dir() {
        metadata(src)?;
        ensure!(
            !out.canonicalize()?.starts_with(src.canonicalize()?),
            "Choose a different project location outside the source pack."
        );
        for key in files(src)? {
            let mut file = File::open(src.join(&key))?;
            let len = file.metadata()?.len();
            copy(&key, &mut file, len)?;
        }
    } else {
        let mut zip = ZipArchive::new(File::open(src)?)?;
        let root = archive_root(&zip)?;
        for i in 0..zip.len() {
            let mut e = zip.by_index(i)?;
            if e.is_dir() {
                continue;
            }
            if let Some(k) = e.name()?.strip_prefix(&root) {
                let key = k.to_string();
                let len = e.size();
                copy(&key, &mut e, len)?;
            }
        }
    }
    metadata(out)
}
#[derive(Serialize, Deserialize, Clone)]
pub struct SavedTexture {
    loaded_scale: u32,
    upscaled: bool,
    modified: bool,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Status {
    pub undo_pair: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_completion: Option<bool>,
    pub loaded_scale: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_source: Option<SavedTexture>,
    pub pruned: bool,
    pub upscaled: bool,
    pub imported: bool,
    pub working: bool,
    pub favorite: bool,
    pub included: bool,
    pub complete: bool,
    pub prepared: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Project {
    #[serde(default)]
    pub mod_source: bool,
    #[serde(default)]
    pub vanilla_scale: u32,
    #[serde(default)]
    pub live: Option<PathBuf>,
    #[serde(default)]
    pub archive: Option<PathBuf>,
    #[serde(default)]
    pub archive_stamp: u64,
    #[serde(default)]
    pub blank: bool,
    pub name: String,
    pub description: String,
    pub version: Version,
    pub mods: Option<PathBuf>,
    pub resolution: u32,
    pub states: BTreeMap<String, Status>,
}
impl Project {
    pub fn new(version: Version, mods: Option<PathBuf>) -> Self {
        Self {
            mod_source: false,
            vanilla_scale: 0,
            live: None,
            archive: None,
            archive_stamp: 0,
            blank: false,
            name: "My Resource Pack".into(),
            description: "A custom Minecraft resource pack".into(),
            version,
            mods,
            resolution: 16,
            states: BTreeMap::new(),
        }
    }
}
#[derive(Default)]
pub struct Asset {
    pub bytes: Vec<u8>,
    pub jar_meta: Option<Vec<u8>>,
    pub meta: Option<Vec<u8>>,
    pub imported: bool,
    pub stamp: u64,
    pub animated: bool,
    pub stock_animated: bool,
    pub modded: bool,
}
pub struct Pack {
    pub dir: PathBuf,
    pub p: Project,
    pub assets: BTreeMap<String, Asset>,
    pub warnings: Vec<String>,
    pub models: BTreeMap<String, V>,
}
pub(crate) fn stamp(file: &Path) -> u64 {
    fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_micros() as u64)
        .unwrap_or(0)
}
fn scan(
    jar: &Path,
    modded: bool,
    assets: &mut BTreeMap<String, Asset>,
    models: &mut BTreeMap<String, V>,
    budget: &mut u64,
) -> Result<()> {
    let mut z = ZipArchive::new(File::open(jar)?)?;
    let keys: Vec<_> = z
        .file_names()
        .flatten()
        .filter(|k| texture(k) || crate::references::model_file(k))
        .map(|k| k.into_owned())
        .collect();
    for key in keys {
        if assets.contains_key(&key) {
            continue;
        }
        let mut read = |k: &str| -> Result<Vec<u8>> {
            let mut file = z.by_name(k)?;
            ensure!(
                file.size() <= 64 * 1024 * 1024 && file.size() <= *budget,
                "Texture library exceeds memory limit."
            );
            *budget -= file.size();
            let mut bytes = vec![];
            let size = file.size();
            file.by_ref().take(size + 1).read_to_end(&mut bytes)?;
            ensure!(bytes.len() as u64 == size, "Invalid entry size.");
            Ok(bytes)
        };
        let bytes = read(&key)?;
        if key.ends_with(".json") {
            if bytes.len() < 131072
                && let Ok(v) = serde_json::from_slice(&bytes)
            {
                models.entry(key).or_insert(v);
            }
            continue;
        }
        let meta = read(&format!("{key}.mcmeta")).ok();
        let animated = meta
            .as_ref()
            .and_then(|b| serde_json::from_slice::<V>(b).ok())
            .is_some_and(|v| v.get("animation").is_some());
        assets.insert(
            key,
            Asset {
                bytes,
                jar_meta: meta.clone(),
                meta,
                animated,
                stock_animated: animated,
                modded,
                ..Default::default()
            },
        );
    }
    Ok(())
}
pub fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(268435456);
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(65536);
    reader.limits(limits);
    reader
        .decode()
        .context("Expected a readable PNG within the image memory limit.")
}
fn png(img: &DynamicImage) -> Result<Vec<u8>> {
    let mut out = Cursor::new(vec![]);
    img.write_to(&mut out, ImageFormat::Png)?;
    Ok(out.into_inner())
}
pub(crate) fn scale(bytes: &[u8], res: u32, mode: &str, base_width: u32) -> Result<Vec<u8>> {
    ensure!(
        [16, 32, 64, 128, 256, 512].contains(&res),
        "Invalid resolution."
    );
    let img = decode(bytes)?;
    if mode == "original" {
        return Ok(bytes.to_vec());
    }
    let w = if base_width > 0 {
        base_width
    } else {
        img.width()
    }
    .checked_mul(res)
    .context("Too wide")?
        / 16;
    let h = (img.height() as u64 * w as u64).div_ceil(img.width() as u64);
    ensure!(
        w > 0 && w <= 32768 && h <= 65536 && w as u64 * h <= 32 * 1024 * 1024,
        "Output exceeds 32 megapixels. Pick a lower scale or Original."
    );
    let h = h as u32;
    if mode == "blank" {
        return png(&DynamicImage::new_rgba8(w, h));
    }
    if w == img.width() {
        return Ok(bytes.to_vec());
    }
    let filter = if mode == "smooth" {
        FilterType::Lanczos3
    } else {
        FilterType::Nearest
    };
    png(&img.resize_exact(w, h, filter))
}

impl Asset {
    fn vanilla(&self, key: &str) -> bool {
        !self.modded && !self.bytes.is_empty() && key.starts_with("assets/minecraft/textures/")
    }
    pub(crate) fn set_meta(&mut self, meta: Option<Vec<u8>>) {
        self.animated = meta
            .as_deref()
            .and_then(|m| serde_json::from_slice::<V>(m).ok())
            .is_some_and(|v| v.get("animation").is_some());
        self.meta = meta;
    }
    pub(crate) fn base_width(&self, key: &str) -> u32 {
        if let Some(w) = self.bytes.get(16..20) {
            u32::from_be_bytes(w.try_into().unwrap())
        } else if key.contains("/textures/block/") || key.contains("/textures/item/") {
            16
        } else {
            0
        }
    }
}

impl Pack {
    pub fn load(dir: PathBuf, mut p: Project, fresh: bool) -> Result<Self> {
        if p.mod_source {
            return Self::load_mod(dir, p);
        }
        let mut assets = BTreeMap::new();
        let mut models = BTreeMap::new();
        let mut warnings = vec![];
        let mut budget = 384 * 1024 * 1024;
        scan(&p.version.jar, false, &mut assets, &mut models, &mut budget)
            .context("Cannot load the Minecraft client JAR")?;
        if let Some(mods) = &p.mods {
            if !mods.is_dir() {
                warnings.push("Mods folder unavailable.".into())
            }
            for f in WalkDir::new(mods).max_depth(1).into_iter().flatten() {
                if f.path().extension().is_some_and(|x| x == "jar")
                    && let Err(e) = scan(f.path(), true, &mut assets, &mut models, &mut budget)
                {
                    warnings.push(format!("{}: {e}", f.file_name().to_string_lossy()));
                }
            }
        }
        let source = p.live.clone().unwrap_or_else(|| dir.join("Source"));
        if p.live.is_some() {
            let meta = metadata(&source)?;
            p.description = meta["pack"]["description"]
                .as_str()
                .unwrap_or_default()
                .to_string();
        }
        for key in files(&source)? {
            if crate::references::model_file(&key)
                && fs::metadata(source.join(&key))?.len() < 131072
                && let Ok(v) = serde_json::from_reader(File::open(source.join(&key))?)
            {
                models.insert(key, v);
                continue;
            }
            if !texture(&key) {
                continue;
            }
            let a = assets.entry(key.clone()).or_default();
            if p.live.is_some() {
                let s = p.states.entry(key.clone()).or_default();
                let revision = stamp(&source.join(&key));
                if !s.working {
                    s.imported = true;
                    s.prepared = revision;
                }
                s.working = true;
                s.included = true;
                s.pruned = false;
                a.imported = s.imported;
                a.stamp = revision;
            } else {
                a.imported = true;
            }
            a.set_meta(fs::read(source.join(format!("{key}.mcmeta"))).ok());
            if fresh {
                p.states.entry(key).or_default().included = true;
            }
        }
        if p.live.is_none() {
            for key in files(&dir.join("Work"))? {
                if texture(&key) {
                    assets.entry(key).or_default();
                }
            }
            for (k, a) in &mut assets {
                a.stamp = stamp(&dir.join("Work").join(k));
                if a.stamp != 0 {
                    a.set_meta(read_sidecar(&dir.join("Work").join(format!("{k}.mcmeta")))?);
                }
            }
        } else {
            for (key, s) in &mut p.states {
                if s.working && texture(key) && assets.get(key).is_none_or(|a| a.stamp == 0) {
                    s.included = false;
                    s.complete = false;
                    if dir.join("Excluded").join(key).exists() {
                        let a = assets.entry(key.clone()).or_default();
                        a.imported = s.imported;
                        a.set_meta(
                            fs::read(dir.join("Excluded").join(format!("{key}.mcmeta"))).ok(),
                        );
                    }
                }
            }
        }
        Ok(Self {
            p,
            dir,
            assets,
            warnings,
            models,
        })
    }
    pub fn save(&self) -> Result<()> {
        self.p.track(&self.dir)?;
        atomic(
            &self.dir.join("project.json"),
            &serde_json::to_vec_pretty(&self.p)?,
        )
    }
    pub fn item(&self, k: &str) -> V {
        let a = &self.assets[k];
        let state = self.p.states.get(k).cloned().unwrap_or_default();
        let excluded = !state.included
            && self.p.live.is_some()
            && a.stamp == 0
            && state.working
            && self.dir.join("Excluded").join(k).is_file();
        let saved = excluded
            || (!state.included
                && self.p.live.is_none()
                && (a.stamp != 0 || a.imported && self.dir.join("Source").join(k).is_file()));
        json!({"k":k,"base":a.base_width(k),"imported":a.imported,"modded":a.modded,"animated":a.animated,"stockAnimated":a.stock_animated,"rev":a.stamp,
            "scale":self.preview_scale(k),"library":!a.bytes.is_empty(),
            "canVanilla":!state.included && a.stamp==0 && a.vanilla(k),
            "canMod":!state.included && a.stamp==0 && a.modded && !a.bytes.is_empty(),
            "beforeSource":state.before_source.is_some() && state.included,
            "pruned":state.pruned && !state.included,
            "excluded":excluded,"canReinclude":saved,
            "modified":a.stamp!=0 && a.stamp!=state.prepared,"fav":state.favorite,"included":state.included,"done":state.complete})
    }
    pub fn overview(&self) -> V {
        json!({"id":self.dir,"modSource":self.p.mod_source,"items":self.assets.keys().map(|k|self.item(k)).collect::<Vec<_>>(),"name":self.p.name,
          "references":self.references(),"converted":self.dir.join("conversion.json").is_file(),
          "description":self.p.description,"version":self.p.version,"resolution":self.p.resolution,
          "mods":self.p.mods,"folder":self.p.live.as_ref().unwrap_or(&self.dir),"live":self.p.live.is_some(),
          "archive":self.p.archive,"blank":self.p.blank,"warnings":self.warnings,"icon":self.icon_path().exists()||self.dir.join("Source/pack.png").exists()})
    }
    pub fn work(&self, key: &str) -> PathBuf {
        self.p
            .live
            .as_ref()
            .map(|root| root.join(key))
            .unwrap_or_else(|| self.dir.join("Work").join(key))
    }
    // A pristine nearest-neighbor expansion has exactly the same appearance
    // in a pixelated preview. Keep giant sheets out of the browser's memory.
    pub fn preview_scale(&self, k: &str) -> u32 {
        if let Some(s) = self.p.states.get(k)
            && s.upscaled
            && let Some(a) = self.assets.get(k)
            && !a.bytes.is_empty()
            && s.prepared != 0
            && (a.stamp == s.prepared || (a.stamp == 0 && !s.included))
        {
            return if s.loaded_scale > 0 {
                s.loaded_scale
            } else {
                self.p.vanilla_scale.max(1)
            };
        }
        1
    }
    pub fn bytes(&self, k: &str, original: bool) -> Result<Vec<u8>> {
        let a = self.assets.get(k).context("Texture not found")?;
        if !original && self.work(k).is_file() {
            return Ok(fs::read(self.work(k))?);
        }
        if self.p.live.is_some() && !original && self.dir.join("Excluded").join(k).is_file() {
            return Ok(fs::read(self.dir.join("Excluded").join(k))?);
        }
        if a.imported && !self.p.states.get(k).is_some_and(|s| s.loaded_scale != 0) {
            if self.p.live.is_some() && !self.dir.join("Source").join(k).exists() {
                if !self.work(k).is_file() {
                    return Ok(fs::read(self.dir.join("Excluded").join(k))?);
                }
                return Ok(fs::read(self.work(k))?);
            }
            return Ok(fs::read(self.dir.join("Source").join(k))?);
        }
        ensure!(!a.bytes.is_empty(), "Source texture unavailable.");
        Ok(a.bytes.clone())
    }
    pub fn thumbnail(&self, k: &str) -> Result<Vec<u8>> {
        if self.preview_scale(k) > 1 {
            return Ok(self.assets[k].bytes.clone());
        }
        let raw = self.bytes(k, false)?;
        if raw.len() < 8192 {
            return Ok(raw);
        }
        let img = decode(&raw)?;
        if img.width() <= 160 && img.height() <= 160 {
            return Ok(raw);
        }
        png(&img.resize(160, 160, FilterType::Nearest))
    }
    // Keep removed artwork separate from the one-step editor undo buffer.
    pub(crate) fn preserve_removed(&self, key: &str) -> Result<Option<SavedTexture>> {
        let saved = self.dir.join("Excluded").join(key);
        let previous = self.dir.join("BeforeSource");
        let keep = !self.work(key).try_exists()?
            && saved.is_file()
            && !self
                .p
                .states
                .get(key)
                .is_some_and(|s| s.before_source.is_some());
        if keep {
            self.snapshot(key)?;
            atomic(&previous.join(key), &fs::read(saved)?)?;
            let saved_meta =
                read_sidecar(&self.dir.join("Excluded").join(format!("{key}.mcmeta")))?;
            set_sidecar(
                &previous.join(format!("{key}.mcmeta")),
                saved_meta.as_deref(),
            )?;
        }
        let s = self.p.states.get(key).cloned().unwrap_or_default();
        Ok(keep.then_some(SavedTexture {
            loaded_scale: s.loaded_scale,
            upscaled: s.upscaled,
            modified: s.prepared == 0,
        }))
    }
    fn load_source(
        &mut self,
        key: &str,
        from_mod: bool,
        resolution: u32,
        mode: &str,
    ) -> Result<()> {
        self.transfer_check(key)?;
        let a = &self.assets[key];
        if from_mod {
            ensure!(
                a.modded && !a.bytes.is_empty(),
                "No mod texture exists for this entry."
            );
        } else {
            ensure!(a.vanilla(key), "No vanilla texture exists for this entry.");
        }
        let file = self.work(key);
        let side = self.work(&format!("{key}.mcmeta"));
        ensure!(
            !self.p.states.get(key).is_some_and(|s| s.included)
                && !file.try_exists()?
                && !side.try_exists()?,
            "The texture or its metadata already exists. Refresh the pack before continuing."
        );
        ensure!(
            matches!(resolution, 16 | 32 | 64 | 128 | 256 | 512),
            "Choose a valid project resolution."
        );
        let factor = resolution / 16;
        let data = match mode {
            "pixel" => crate::upscale::expand(&a.bytes, factor, &Default::default())?,
            "smooth" | "blank" => scale(&a.bytes, resolution, mode, a.base_width(key))?,
            _ => bail!("Choose a preparation and scaling method."),
        };
        let meta = a
            .jar_meta
            .as_deref()
            .map(|m| crate::upscale::metadata(m, factor))
            .transpose()?;
        let saved = self.preserve_removed(key)?;
        // Stage the private editor snapshot before publishing the new pack entry.
        atomic(&self.dir.join("Last").join(key), &data)?;
        if let Some(raw) = &meta {
            write_new(&side, raw)?;
        }
        if let Err(e) = write_new(&file, &data) {
            if meta.is_some() {
                fs::remove_file(&side)?;
            }
            return Err(e);
        }
        let a = self.assets.get_mut(key).unwrap();
        a.set_meta(meta);
        a.stamp = stamp(&file);
        let s = self.p.states.entry(key.into()).or_default();
        if saved.is_some() {
            s.before_source = saved;
        }
        s.loaded_scale = factor;
        s.upscaled = mode == "pixel" && factor > 1;
        s.prepared = a.stamp;
        s.included = true;
        s.working = true;
        s.pruned = false;
        s.complete = false;
        Ok(())
    }
    // Both actions start from the JAR's dimensions and metadata. An imported
    // override or a removed PNG can have a different size and animation.
    fn start_texture(&mut self, key: &str, blank: bool) -> Result<()> {
        let a = &self.assets[key];
        let check = self.transfer_check(key)?;
        let included = self.p.states.get(key).is_some_and(|s| s.included);
        ensure!(
            included != blank && check["png"] == a.stamp,
            "This texture changed. Refresh the pack before continuing."
        );
        if self.p.live.is_some() {
            ensure!(
                if blank {
                    a.stamp == 0 && check["meta"] == 0
                } else {
                    a.stamp != 0
                },
                "Check the texture and its metadata before continuing."
            );
        }
        ensure!(!a.bytes.is_empty(), "Original texture unavailable.");
        let factor = self.p.resolution / 16;
        ensure!(
            matches!(factor, 1 | 2 | 4 | 8 | 16 | 32),
            "Invalid resolution."
        );
        let data = if blank {
            scale(&a.bytes, self.p.resolution, "blank", a.base_width(key))?
        } else {
            crate::upscale::expand(&a.bytes, factor, &Default::default())?
        };
        let meta = a
            .jar_meta
            .as_deref()
            .map(|m| crate::upscale::metadata(m, factor))
            .transpose()?;
        self.receive(key, &data, meta.as_deref(), &check)?;
        let s = self.p.states.get_mut(key).unwrap();
        s.loaded_scale = factor;
        s.upscaled = !blank && factor > 1;
        s.prepared = self.assets[key].stamp;
        Ok(())
    }
    fn restore_saved(&mut self, key: &str) -> Result<()> {
        let s = self.p.states.get(key).context("No saved PNG.")?;
        let saved = s.before_source.clone().context("No saved PNG.")?;
        let file = self.work(key);
        let side = self.work(&format!("{key}.mcmeta"));
        let a = &self.assets[key];
        ensure!(
            s.included && a.stamp != 0 && stamp(&file) == a.stamp,
            "Check the working texture before restoring."
        );
        let previous = self.dir.join("BeforeSource");
        let data = fs::read(previous.join(key))?;
        let meta = read_sidecar(&previous.join(format!("{key}.mcmeta")))?;
        let current_meta = read_sidecar(&side)?;
        ensure!(
            current_meta == a.meta,
            "The working metadata changed. Review the pack folder first."
        );
        atomic(&self.dir.join("Last").join(key), &data)?;
        set_sidecar(&side, meta.as_deref())?;
        if let Err(e) = atomic(&file, &data) {
            set_sidecar(&side, current_meta.as_deref())?;
            return Err(e);
        }
        let a = self.assets.get_mut(key).unwrap();
        a.set_meta(meta);
        a.stamp = stamp(&file);
        let s = self.p.states.get_mut(key).unwrap();
        s.before_source = None;
        s.loaded_scale = saved.loaded_scale;
        s.upscaled = saved.upscaled;
        s.prepared = if saved.modified { 0 } else { a.stamp };
        s.complete = false;
        Ok(())
    }
    pub fn change(
        &mut self,
        k: &str,
        op: &str,
        mode: &str,
        res: u32,
        replacement: Option<&[u8]>,
    ) -> Result<()> {
        let a = self.assets.get(k).context("Unknown texture")?;
        let file = self.work(k);
        match op {
            "loadVanilla" | "loadMod" => {
                return self.load_source(k, op == "loadMod", self.p.resolution, "pixel");
            }
            "prepareSource" => return self.load_source(k, a.modded, res, mode),
            "blankCanvas" | "replaceOriginal" => return self.start_texture(k, op == "blankCanvas"),
            "restoreSaved" => return self.restore_saved(k),
            "reinclude" => {
                ensure!(
                    self.item(k)["canReinclude"] == true,
                    "The saved PNG is no longer available."
                );
                if self.p.live.is_some() {
                    self.transfer_check(k)?;
                    self.reinclude_live(k)?;
                }
                let s = self.p.states.entry(k.to_owned()).or_default();
                s.included = true;
                s.pruned = false;
                s.complete = s.removed_completion.take().unwrap_or(false);
            }
            "undoRemove" => {
                let complete = self
                    .p
                    .states
                    .get(k)
                    .filter(|s| !s.included && !s.pruned)
                    .and_then(|s| s.removed_completion)
                    .context("This removal can no longer be undone.")?;
                if self.p.live.is_some() {
                    self.transfer_check(k)?;
                    self.reinclude_live(k)?;
                }
                let s = self.p.states.get_mut(k).unwrap();
                s.included = true;
                s.complete = complete;
                s.removed_completion = None;
            }
            "undo" if self.p.states.get(k).is_some_and(|s| s.undo_pair) => {
                return self.undo_transfer(k);
            }
            "favorite" => {
                let s = self.p.states.entry(k.into()).or_default();
                s.favorite = !s.favorite;
            }
            "remove" | "prune" => {
                let state = self
                    .p
                    .states
                    .get(k)
                    .context("Texture is not in the pack.")?;
                ensure!(state.included, "Texture is already outside this pack.");
                ensure!(op != "prune" || !state.complete, "Completed texture kept.");
                let modified = a.stamp != state.prepared;
                if self.p.live.is_some() {
                    ensure!(
                        a.stamp != 0 && stamp(&file) == a.stamp,
                        "PNG changed on disk. Review it before removing."
                    );
                    self.exclude_live(k)?;
                    self.assets.get_mut(k).unwrap().stamp = 0;
                }
                let s = self.p.states.entry(k.into()).or_default();
                if modified {
                    s.prepared = 0;
                    s.upscaled = false;
                }
                s.removed_completion = (op == "remove").then_some(s.complete);
                s.pruned = op == "prune";
                s.included = false;
                s.complete = false;
            }
            "done" | "markDone" => {
                let s = self.p.states.get_mut(k).context("Prepare a PNG first.")?;
                ensure!(
                    s.included
                        && (a.stamp != 0 && stamp(&file) == a.stamp
                            || self.p.live.is_none() && a.imported && !s.working),
                    "Refresh or prepare the texture first."
                );
                s.complete = op == "markDone" || !s.complete;
            }
            "recover" => {
                let s = self.p.states.get(k).context("No saved texture.")?;
                ensure!(
                    s.pruned && !s.included,
                    "This texture was not removed by cleanup."
                );
                if self.p.live.is_some() {
                    self.reinclude_live(k)?;
                }
                let s = self.p.states.get_mut(k).unwrap();
                s.pruned = false;
                s.included = true;
            }
            "prepare" | "restore" | "replace" | "undo" | "resize" => {
                if self.p.live.is_some()
                    && op == "prepare"
                    && !file.exists()
                    && self.dir.join("Excluded").join(k).is_file()
                {
                    self.reinclude_live(k)?;
                } else if op != "prepare" || !file.exists() {
                    self.snapshot(k)?;
                    let backup = self.dir.join("Backup").join(k);
                    let restore_scale = self.p.states.get(k).map_or(0, |s| s.loaded_scale);
                    let restore_scale = if restore_scale > 0 {
                        restore_scale
                    } else if !a.modded && !a.imported {
                        self.p.vanilla_scale
                    } else {
                        0
                    };
                    let data = match op {
                        "replace" => {
                            let data = replacement.context("Select a PNG")?;
                            crate::upscale::validate(data)?;
                            data.to_vec()
                        }
                        "undo" => fs::read(&backup).context("No previous copy available.")?,
                        "restore" if restore_scale > 1 => {
                            crate::upscale::expand(&a.bytes, restore_scale, &Default::default())?
                        }
                        "restore" => self.bytes(k, true)?,
                        "resize" => scale(&self.bytes(k, false)?, res, mode, a.base_width(k))?,
                        _ => scale(&self.bytes(k, true)?, res, mode, a.base_width(k))?,
                    };
                    if file.exists() {
                        atomic(&backup, &fs::read(&file)?)?
                    }
                    atomic(&file, &data)?;
                    atomic(&self.dir.join("Last").join(k), &data)?;
                    if let Some(meta) = &a.meta {
                        let path = self.work(&format!("{k}.mcmeta"));
                        if !path.exists() {
                            atomic(&path, meta)?
                        }
                    }
                    let rev = stamp(&file);
                    let expanded = op == "restore" && restore_scale > 1;
                    self.assets.get_mut(k).unwrap().stamp = rev;
                    let state = self.p.states.entry(k.into()).or_default();
                    state.undo_pair = false;
                    state.upscaled = expanded;
                    state.prepared = if op == "prepare" || op == "restore" {
                        rev
                    } else {
                        0
                    };
                    state.complete = false;
                }
                let state = self.p.states.entry(k.into()).or_default();
                state.pruned = false;
                state.included = true;
                state.working = true;
            }
            _ => bail!("Unknown action"),
        }
        Ok(())
    }
    pub fn refresh(&mut self) -> Result<Vec<V>> {
        if self.p.live.as_ref().is_some_and(|root| !root.is_dir()) {
            return Ok(vec![]);
        }
        let mut keys = vec![];
        let root = self.p.live.clone().unwrap_or_else(|| self.dir.join("Work"));
        for (key, s) in &mut self.p.states {
            if !s.working || !safe(key) {
                continue;
            }
            if let Some(a) = self.assets.get_mut(key) {
                let rev = stamp(&root.join(key));
                if rev != a.stamp {
                    if a.stamp != 0 && rev != 0 {
                        let current = root.join(key);
                        if let Ok(data) = fs::read(&current)
                            && crate::upscale::validate(&data).is_ok()
                        {
                            let last = self.dir.join("Last").join(key);
                            if let Ok(previous) = fs::read(&last)
                                && previous != data
                            {
                                atomic(&self.dir.join("Backup").join(key), &previous)?;
                                s.undo_pair = false;
                            }
                            atomic(&last, &data)?;
                        } else {
                            continue;
                        }
                    }
                    a.stamp = rev;
                    if rev != 0 {
                        s.pruned = false;
                        s.upscaled = false;
                    }
                    if self.p.live.is_some() {
                        s.included = rev != 0;
                    }
                    s.complete = false;
                    keys.push(key.clone());
                }
            }
        }
        if !keys.is_empty() {
            self.save()?
        }
        Ok(keys.iter().map(|k| self.item(k)).collect())
    }
    pub fn export(&self, target: &Path) -> Result<usize> {
        if let Some(root) = &self.p.live {
            return self.zip_folder(root, target);
        }
        let src = self.dir.join("Source");
        let mut meta = if src.is_dir() {
            metadata(&src)?
        } else {
            json!({"pack":{}})
        };
        let pack = meta["pack"].as_object_mut().context("Invalid pack")?;
        self.p.version.apply_format(pack);
        if !self.p.description.is_empty() || !pack.contains_key("description") {
            pack.insert("description".into(), json!(self.p.description));
        }
        let mut tmp = tempfile::NamedTempFile::new_in(target.parent().context("Invalid output")?)?;
        let mut count = 0;
        {
            let mut zip = ZipWriter::new(tmp.as_file_mut());
            let opt =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            zip.start_file("pack.mcmeta", opt)?;
            zip.write_all(&serde_json::to_vec_pretty(&meta)?)?;
            let icon = self.dir.join("pack.png");
            if icon.is_file() {
                zip.start_file("pack.png", opt)?;
                std::io::copy(&mut File::open(&icon)?, &mut zip)?;
            }
            for k in files(&src)? {
                if k == "pack.mcmeta"
                    || k == "pack.png" && icon.is_file()
                    || self.assets.contains_key(k.trim_end_matches(".mcmeta"))
                {
                    continue;
                }
                zip.start_file(&k, opt)?;
                std::io::copy(&mut File::open(src.join(k))?, &mut zip)?;
            }
            for (k, s) in &self.p.states {
                if !s.included {
                    continue;
                }
                ensure!(
                    self.assets.contains_key(k) && safe(k),
                    "Source not found: {k}"
                );
                let a = &self.assets[k];
                ensure!(
                    self.work(k).exists() || a.imported && !s.working,
                    "Missing working PNG: {k}. Prepare it again."
                );
                let bytes = self.bytes(k, false)?;
                decode(&bytes).with_context(|| format!("Invalid PNG: {k}"))?;
                zip.start_file(k, opt)?;
                zip.write_all(&bytes)?;
                count += 1;
                let side = format!("{k}.mcmeta");
                let meta = if self.work(&side).exists() {
                    Some(fs::read(self.work(&side))?)
                } else {
                    a.meta.clone()
                };
                if let Some(bytes) = meta {
                    serde_json::from_slice::<V>(&bytes).with_context(|| format!("Check {side}"))?;
                    zip.start_file(&side, opt)?;
                    zip.write_all(&bytes)?;
                }
            }
            ensure!(
                count > 0 || src.is_dir(),
                "Prepare at least one texture first."
            );
            zip.finish()?;
        }
        tmp.persist(target)?;
        Ok(count)
    }
}
