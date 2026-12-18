//! Integer nearest-neighbor expansion. Only the source and one output row
//! have to fit in memory, even for large animated strips and 512× packs.
use crate::pack::{Asset, Pack, Status, decode, stamp};
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

#[derive(Default)]
pub struct Progress {
    pub done: AtomicUsize,
    pub total: AtomicUsize,
    pub cancel: AtomicBool,
}
impl Progress {
    pub fn reset(&self) {
        self.done.store(0, Relaxed);
        self.total.store(0, Relaxed);
        self.cancel.store(false, Relaxed);
    }
    pub fn status(&self) -> Value {
        json!({"done":self.done.load(Relaxed),"total":self.total.load(Relaxed)})
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Relaxed), "Pack creation canceled.");
        Ok(())
    }
}

pub fn expand(bytes: &[u8], factor: u32, progress: &Progress) -> Result<Vec<u8>> {
    ensure!([1, 2, 4, 8, 16, 32].contains(&factor), "Invalid scale.");
    if factor == 1 {
        return Ok(bytes.to_vec());
    }
    let source = decode(bytes)?.into_rgba8();
    let width = source.width() * factor;
    let height = source.height() * factor;
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    // Repeated rows become zeros with the PNG Up filter.
    encoder.set_filter(png::Filter::Up);
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer_with_size(65536)?;
    let mut row = vec![0u8; width as usize * 4];
    for pixels in source.rows() {
        progress.check()?;
        for (block, pixel) in row.chunks_exact_mut(factor as usize * 4).zip(pixels) {
            block.as_chunks_mut::<4>().0.fill(pixel.0);
        }
        for _ in 0..factor {
            stream.write_all(&row)?;
        }
    }
    stream.finish()?;
    writer.finish()?;
    Ok(data)
}

pub(crate) fn metadata(bytes: &[u8], factor: u32) -> Result<Vec<u8>> {
    metadata_ratio(bytes, factor, 1)
}
pub(crate) fn metadata_ratio(bytes: &[u8], factor: u32, divisor: u32) -> Result<Vec<u8>> {
    if factor == divisor {
        return Ok(bytes.to_vec());
    }
    let mut meta: Value = serde_json::from_slice(bytes)?;
    let mut changed = false;
    // Animation dimensions refer to source pixels. GUI slice sizes refer to
    // screen coordinates and must remain unchanged.
    if let Some(animation) = meta.get_mut("animation") {
        for axis in ["width", "height"] {
            if let Some(value) = animation.get_mut(axis)
                && let Some(n) = value.as_u64()
            {
                let scaled = n.checked_mul(factor.into()).context("Invalid frame size")?;
                anyhow::ensure!(
                    scaled.is_multiple_of(divisor.into()),
                    "Resizing would split animation frames. Keep the original resolution."
                );
                *value = json!(scaled / u64::from(divisor));
                changed = true;
            }
        }
    }
    if changed {
        Ok(serde_json::to_vec_pretty(&meta)?)
    } else {
        Ok(bytes.to_vec())
    }
}

pub fn write_vanilla(pack: &mut Pack, root: &Path, progress: &Progress) -> Result<()> {
    let factor = pack.p.resolution / 16;
    pack.p.vanilla_scale = factor;
    let todo: Vec<(&String, &mut Asset)> = pack
        .assets
        .iter_mut()
        .filter(|(k, a)| !a.modded && k.starts_with("assets/minecraft/textures/"))
        .collect();
    progress.total.store(todo.len(), Relaxed);
    let threads = std::thread::available_parallelism()
        .map_or(2, usize::from)
        .clamp(1, 6);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()?;
    let results: Vec<_> = pool.install(|| {
        todo.into_par_iter()
            .map(|(key, asset)| -> Result<_> {
                progress.check()?;
                let file = root.join(key);
                fs::create_dir_all(file.parent().unwrap())?;
                let data = expand(&asset.bytes, factor, progress)
                    .with_context(|| format!("Scaling {key}"))?;
                fs::write(&file, data).with_context(|| format!("Writing {key}"))?;
                if let Some(raw) = &mut asset.meta {
                    *raw = metadata(raw, factor)?;
                    fs::write(root.join(format!("{key}.mcmeta")), raw)?;
                }
                asset.stamp = stamp(&file);
                progress.done.fetch_add(1, Relaxed);
                Ok((
                    key.clone(),
                    Status {
                        upscaled: factor > 1,
                        included: true,
                        working: true,
                        prepared: asset.stamp,
                        ..Default::default()
                    },
                ))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    progress.check()?;
    pack.p.states.extend(results);
    Ok(())
}

// Decode large working PNGs one row at a time for validation and previews.
// The PNG sent to PhotoCraft and Minecraft always stays full resolution.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    Some((w, h))
}
pub fn large(bytes: &[u8]) -> bool {
    dimensions(bytes).is_some_and(|(w, h)| w as u64 * h as u64 > 16 * 1024 * 1024)
}
pub fn validate(bytes: &[u8]) -> Result<()> {
    if !large(bytes) {
        decode(bytes)?;
        return Ok(());
    }
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info()?;
    let (w, h) = reader.info().size();
    ensure!(
        w <= 65536 && h <= 131072 && w as u64 * h as u64 <= 512 * 1024 * 1024,
        "PNG exceeds supported sheet size."
    );
    while reader.next_row()?.is_some() {}
    reader.finish()?;
    Ok(())
}
