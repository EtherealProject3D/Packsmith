//! Both PNG pickers and drops use this two-stage transaction. Keep the bytes
//! in memory until confirmation and recheck the destination at commit time.
use crate::{Studio, pack::*, upscale};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::PathBuf;

pub struct Pending {
    dir: PathBuf,
    key: String,
    raw: Vec<u8>,
    base: u32,
    resolution: u32,
    check: Value,
    mismatch: bool,
}

impl Studio {
    pub fn inspect_png(&mut self, id: &str, key: &str, raw: Vec<u8>) -> Result<Value> {
        self.replacement = None;
        let pack = self.pack.as_ref().context("Open a pack first.")?;
        ensure!(
            pack.dir == std::path::Path::new(id),
            "Active pack changed. Choose the texture again."
        );
        let asset = pack.assets.get(key).context("Select a known texture.")?;
        let check = pack.transfer_check(key)?;
        ensure!(raw.len() <= 64 * 1024 * 1024, "Select a PNG up to 64 MB.");
        upscale::validate(&raw)?;
        let (w, h) = upscale::dimensions(&raw).context("Choose a PNG image.")?;
        let resolution = pack.p.resolution;
        let base = match asset.base_width(key) {
            0 => 16,
            n => n,
        };
        let width = base.checked_mul(resolution).context("Target too wide.")? / 16;
        let height = (h as u64 * width as u64).div_ceil(w as u64);
        let mismatch = w != width;
        let info = json!({"original":[w,h],"target":[width,height],"mismatch":mismatch,
            "overwrite":check["overwrite"],"done":check["done"],"canResize":width<=32768&&height<=65536&&width as u64*height<=32*1024*1024});
        self.replacement = Some(Pending {
            dir: pack.dir.clone(),
            key: key.into(),
            raw,
            base,
            resolution,
            check,
            mismatch,
        });
        Ok(info)
    }
    pub fn write_png(&mut self, req: &Value) -> Result<Value> {
        let pending = self.replacement.take().context("Select the PNG again.")?;
        let pack = self.pack.as_mut().context("No open pack.")?;
        let key = &pending.key;
        ensure!(
            pack.dir == pending.dir
                && req["key"] == *key
                && pack.p.resolution == pending.resolution,
            "The pack or texture changed. Choose the PNG again."
        );
        crate::location::check_location(&pack.dir, &pack.p)?;
        ensure!(
            pending.check["overwrite"] != true || req["overwrite"] == true,
            "Confirm replacement of the existing texture."
        );
        let resize = req["mode"] == "resize";
        ensure!(
            !pending.mismatch || resize || req["mode"] == "keep",
            "Choose whether to keep or resize the PNG."
        );
        let png = if resize {
            scale(&pending.raw, pending.resolution, "pixel", pending.base)?
        } else {
            pending.raw
        };
        let width = upscale::dimensions(&png).unwrap().0;
        let asset = &pack.assets[key];
        let side = pack.work(&format!("{key}.mcmeta"));
        let original = if pending.check["overwrite"] == true {
            &asset.meta
        } else {
            &asset.jar_meta
        };
        let meta = if side.try_exists()? {
            read_sidecar(&side)?
        } else if let Some(meta) = original
            && !asset.imported
            && width.is_multiple_of(pending.base)
        {
            Some(upscale::metadata(meta, width / pending.base)?)
        } else {
            original.clone()
        };
        pack.receive(key, &png, meta.as_deref(), &pending.check)?;
        pack.save()?;
        let result = pack.item(key);
        self.remember()?;
        Ok(result)
    }
}
