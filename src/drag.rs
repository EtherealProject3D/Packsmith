//! Only an opaque drag ID crosses the OS drag boundary. The source snapshots
//! files privately and the receiver keeps its own bytes during confirmation.
use crate::{Studio, pack::*, upscale};
use anyhow::{Context, Result, ensure};
use serde_json::{Value as V, json};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

struct Entry {
    key: String,
    png: Vec<u8>,
    meta: Option<Vec<u8>>,
    base: u32,
    width: u32,
    target: u32,
    check: V,
}
pub struct Pending {
    to: PathBuf,
    token: String,
    res: u32,
    files: Vec<Entry>,
}
fn folder(token: &str) -> Result<String> {
    ensure!(
        token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid drag ID."
    );
    Ok(format!(".drag-{token}"))
}
fn size_ok(bytes: usize) -> Result<()> {
    ensure!(
        bytes <= 256 * 1024 * 1024,
        "Copy fewer textures at once (256 MB per selection)."
    );
    Ok(())
}
impl Studio {
    pub fn begin_drag(&mut self, token: &str, keys: &V) -> Result<V> {
        let p = self.pack.as_ref().context("Open a pack.")?;
        crate::location::check_location(&p.dir, &p.p)?;
        let keys = keys.as_array().context("Select textures.")?;
        ensure!(!keys.is_empty(), "Choose at least one texture.");
        let stage = tempfile::Builder::new()
            .prefix(&folder(token)?)
            .rand_bytes(0)
            .tempdir_in(&self.root)?;
        let mut list = vec![];
        let mut size = 0;
        for (i, name) in keys.iter().enumerate() {
            let k = name.as_str().context("Select textures.")?;
            let a = p.assets.get(k).context("Unknown texture.")?;
            ensure!(texture(k), "Invalid texture path.");
            if p.p.mod_source {
                p.check_source(k)?;
            }
            let (png, meta) = if p.p.states.get(k).is_some_and(|s| s.included) {
                ensure!(
                    p.work(k).is_file(),
                    "Source PNG moved. Refresh the project."
                );
                (
                    p.bytes(k, false)?,
                    read_sidecar(&p.work(&format!("{k}.mcmeta")))?,
                )
            } else {
                ensure!(!a.bytes.is_empty(), "Cannot copy a blank placeholder.");
                (a.bytes.clone(), a.jar_meta.clone())
            };
            size += png.len() + meta.as_ref().map_or(0, Vec::len);
            size_ok(size)?;
            fs::write(stage.path().join(format!("{i}.png")), png)?;
            if let Some(meta) = meta {
                fs::write(stage.path().join(format!("{i}.mcmeta")), meta)?;
            }
            list.push(json!({"key":k,"base":a.base_width(k)}));
        }
        atomic(
            &stage.path().join("ready.json"),
            &serde_json::to_vec(&json!({"id":p.dir,"files":list}))?,
        )?;
        self.outgoing = Some(stage);
        Ok(V::Null)
    }
    fn destination(&mut self, id: &Path) -> Result<&mut Pack> {
        self.pack
            .iter_mut()
            .chain(self.parked.values_mut())
            .find(|p| p.dir == id)
            .context("Destination tab closed.")
    }
    pub fn plan_drop(&mut self, token: &str, to: &Path, tile: &str) -> Result<V> {
        self.incoming = None;
        let stage = self.root.join(folder(token)?);
        let ready = stage.join("ready.json");
        if !ready.try_exists()? {
            return Ok(V::Null);
        }
        let manifest: V = serde_json::from_slice(&fs::read(ready)?)?;
        let list = manifest["files"].as_array().context("Incomplete drag.")?;
        ensure!(
            !list.is_empty() && (tile.is_empty() || list.len() == 1),
            "Drop a selection on empty space or a project tab."
        );
        let dest = self.destination(to)?;
        let res = dest.p.resolution;
        let mut files = vec![];
        let mut names = HashSet::new();
        let mut preview = vec![];
        let mut size = 0;
        for (i, item) in list.iter().enumerate() {
            let original = item["key"].as_str().context("Missing source name.")?;
            let key = if tile.is_empty() { original } else { tile };
            ensure!(
                texture(key) && names.insert(key.to_lowercase()),
                "Invalid or duplicate texture name."
            );
            ensure!(
                manifest["id"] != json!(to) || !original.eq_ignore_ascii_case(key),
                "Choose a different project or texture."
            );
            let check = dest.transfer_check(key)?;
            let png = fs::read(stage.join(format!("{i}.png")))?;
            let meta = read_sidecar(&stage.join(format!("{i}.mcmeta")))?;
            size += png.len() + meta.as_ref().map_or(0, Vec::len);
            size_ok(size)?;
            upscale::validate(&png)?;
            if let Some(bytes) = &meta {
                serde_json::from_slice::<V>(bytes).context("Invalid animation metadata.")?;
            }
            let (width, height) = upscale::dimensions(&png).context("Invalid PNG.")?;
            let base = dest
                .assets
                .get(key)
                .map(|a| a.base_width(key))
                .filter(|n| *n > 0)
                .or_else(|| item["base"].as_u64()?.try_into().ok())
                .filter(|n| *n > 0)
                .unwrap_or(16);
            let target = base.checked_mul(res).context("Invalid size.")? / 16;
            preview.push(json!({"from":original,"key":key,"path":dest.work(key),"conflict":check["conflict"],"width":width,"height":height,"target":target}));
            files.push(Entry {
                key: key.into(),
                png,
                meta,
                base,
                width,
                target,
                check,
            });
        }
        self.incoming = Some(Pending {
            to: to.into(),
            token: token.into(),
            res,
            files,
        });
        Ok(json!(preview))
    }
    pub fn finish_drop(&mut self, token: &str, mode: &str, overwrite: bool) -> Result<V> {
        let pending = self.incoming.take().context("Drag the textures again.")?;
        ensure!(
            token == pending.token,
            "This selection changed. Drag again."
        );
        let active = self.pack.as_ref().is_some_and(|p| p.dir == pending.to);
        let p = self.destination(&pending.to)?;
        ensure!(
            p.p.resolution == pending.res,
            "Resolution changed. Drag again."
        );
        let mut size = 0;
        let mut files = pending.files;
        for f in &mut files {
            ensure!(
                overwrite || f.check["conflict"] != true,
                "Confirm replacement first."
            );
            ensure!(
                p.transfer_check(&f.key)? == f.check,
                "Destination changed. Review the texture and try again."
            );
            if f.width != f.target {
                ensure!(matches!(mode, "keep" | "resize"), "Choose a resolution.");
                if mode == "resize" {
                    f.png = scale(&f.png, pending.res, "pixel", f.base)?;
                    if let Some(meta) = &f.meta {
                        f.meta = Some(upscale::metadata_ratio(meta, f.target, f.width)?);
                    }
                }
            }
            size += f.png.len();
            size_ok(size)?;
        }
        for (n, f) in files.iter().enumerate() {
            if let Err(e) = p.receive(&f.key, &f.png, f.meta.as_deref(), &f.check) {
                p.save()?;
                return Err(e.context(format!(
                    "Copied {n} of {} textures before stopping.",
                    files.len()
                )));
            }
        }
        p.save()?;
        Ok(if active { p.overview() } else { V::Null })
    }
}
