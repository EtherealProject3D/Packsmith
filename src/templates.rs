use crate::{Studio, layouts, pack::*, psd, upscale};
use anyhow::{Context, Result, ensure};
use serde_json::{Value as V, json};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

fn cli() -> Result<PathBuf> {
    let path = crate::desktop::photocraft()
        .context("Install PhotoCraft to edit layered templates.")?
        .with_file_name("photocraft-cli.exe");
    ensure!(
        path.is_file(),
        "PhotoCraft CLI is required to render layered templates."
    );
    Ok(path)
}
fn flatten(doc: &Path) -> Result<Vec<u8>> {
    let tmp = tempfile::tempdir()?;
    let png = tmp.path().join("render.png");
    let mut cmd = Command::new(cli()?);
    cmd.creation_flags(0x08000000)
        .arg("run")
        .arg(doc)
        .arg("--no-gpu");
    for name in psd::HELPERS {
        cmd.args([
            "--cmd",
            "layer.select",
            "--params",
            &json!({"name":name}).to_string(),
            "--cmd",
            "layer.setProps",
            "--params",
            r#"{"visible":false}"#,
        ]);
    }
    let result = cmd.arg("--out").arg(&png).output()?;
    ensure!(
        result.status.success(),
        "Could not render the saved PSD. Keep the two Packsmith helper layers with their original names. {}",
        String::from_utf8_lossy(&result.stderr)
            .chars()
            .take(260)
            .collect::<String>()
    );
    let bytes = fs::read(png)?;
    upscale::validate(&bytes)?;
    Ok(bytes)
}
pub struct Watch {
    stamp: u64,
    check: V,
}
fn draft(pack: &Pack, key: &str) -> PathBuf {
    pack.dir.join("Templates").join(key).with_extension("psd")
}
fn apply(p: &mut Pack, key: &str, check: &V) -> Result<()> {
    ensure!(
        !p.p.mod_source && p.transfer_check(key)? == *check,
        "Destination changed. Review the PNG before applying this template."
    );
    let path = draft(p, key);
    let before = stamp(&path);
    let png = flatten(&path)?;
    ensure!(
        before != 0 && stamp(&path) == before,
        "PSD changed while rendering. Save again."
    );
    let l = layouts::all()
        .remove(key)
        .context("Unsupported template.")?;
    let (w, h) = upscale::dimensions(&png).context("Missing dimensions.")?;
    let [x, y] = l.size;
    ensure!(
        w.is_multiple_of(x) && w / x == h / y && h.is_multiple_of(y),
        "Keep the original template canvas proportions."
    );
    let side = p.work(&format!("{key}.mcmeta"));
    let meta = if side.is_file() {
        read_sidecar(&side)?
    } else {
        p.assets[key].jar_meta.clone()
    };
    p.receive(key, &png, meta.as_deref(), check)?;
    p.save()
}
impl Studio {
    pub fn template(&mut self, v: &V, key: &str, mode: &str) -> Result<V> {
        let p = self.pack.as_mut().context("Open a resource pack.")?;
        let layout = layouts::all()
            .remove(key)
            .context("Unsupported template.")?;
        ensure!(
            !p.p.mod_source && p.assets.contains_key(key),
            "Choose a supported resource pack UI texture."
        );
        let path = draft(p, key);
        let id = (p.dir.clone(), key.to_string());
        let check = p.transfer_check(key)?;
        if mode == "info" {
            return Ok(
                json!({"path":path,"exists":path.is_file(),"check":check,"sync":self.watches.contains_key(&id)}),
            );
        }
        if mode == "stop" {
            self.watches.remove(&id);
            return Ok(V::Null);
        }
        ensure!(
            v["check"] == check,
            "PNG changed. Reopen the template dialog."
        );
        if mode == "apply" {
            ensure!(
                check["conflict"] != true || v["confirmed"] == true,
                "Confirm replacing the working PNG."
            );
            self.watches.remove(&id);
            apply(p, key, &check)?;
            return Ok(p.item(key));
        }
        let sync = v["sync"] == true;
        ensure!(
            !sync || check["conflict"] != true || v["confirmed"] == true,
            "Confirm syncing to the existing PNG."
        );
        let program = crate::desktop::photocraft().context("PhotoCraft is not installed.")?;
        cli()?;
        if mode != "resume" {
            ensure!(
                matches!(mode, "blank" | "vanilla" | "current"),
                "Choose a template starting point."
            );
            let vanilla = decode(&p.assets[key].bytes)?.into_rgba8();
            let current = if mode == "current" {
                ensure!(
                    check["overwrite"] == true,
                    "This texture is not in the pack."
                );
                Some(decode(&p.bytes(key, false)?)?.into_rgba8())
            } else {
                None
            };
            let scale = if let Some(image) = &current {
                let [w, h] = layout.size;
                let n = image.width() / w;
                ensure!(
                    image.dimensions() == (w * n, h * n),
                    "Existing image uses different proportions. Choose a blank or vanilla template."
                );
                n
            } else {
                p.p.resolution / 16
            };
            let data = psd::document(
                &layout,
                current.as_ref().unwrap_or(&vanilla),
                &vanilla,
                scale,
                mode == "blank",
            )?;
            if path.exists() {
                ensure!(
                    v["rebuild"] == true,
                    "Reopen the existing draft or confirm creating another."
                );
                let backup = path.with_extension(format!("{}.psd", stamp(&path)));
                ensure!(!backup.exists(), "A backup with this name exists.");
                fs::copy(&path, backup)?;
            }
            self.watches.remove(&id);
            atomic(&path, &data)?;
        }
        ensure!(
            path.is_file() && !path.is_symlink(),
            "Cannot find the saved PSD."
        );
        let revision = stamp(&path);
        Command::new(program).arg(&path).spawn()?;
        self.watches.remove(&id);
        if sync {
            self.watches.insert(
                id,
                Watch {
                    stamp: revision,
                    check,
                },
            );
        }
        Ok(V::Null)
    }
    pub fn sync_templates(&mut self) -> Result<V> {
        let mut changes = vec![];
        for id in self.watches.keys().cloned().collect::<Vec<_>>() {
            let Some(p) = self
                .pack
                .iter_mut()
                .chain(self.parked.values_mut())
                .find(|p| p.dir == id.0)
            else {
                self.watches.remove(&id);
                continue;
            };
            let key = &id.1;
            let now = stamp(&draft(p, key));
            if now == 0 || now == self.watches[&id].stamp {
                continue;
            }
            let watch = self.watches.remove(&id).unwrap();
            apply(p, key, &watch.check)
                .with_context(|| format!("Template sync paused for {key}"))?;
            changes.push(json!({"project":p.dir,"item":p.item(key)}));
            let check = p.transfer_check(key)?;
            self.watches.insert(id, Watch { stamp: now, check });
        }
        Ok(json!(changes))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires PhotoCraft CLI"]
    fn photocraft_layers() -> Result<()> {
        let t = tempfile::tempdir()?;
        let key = "assets/minecraft/textures/gui/container/furnace.png";
        let l = layouts::all().remove(key).unwrap();
        let img =
            image::RgbaImage::from_fn(256, 256, |x, y| image::Rgba([x as u8, y as u8, 123, 255]));
        for blank in [false, true] {
            let doc = t.path().join("layers.psd");
            fs::write(&doc, psd::document(&l, &img, &img, 2, blank)?)?;
            let info = Command::new(cli()?).arg("info").arg(&doc).output()?;
            let tree = String::from_utf8_lossy(&info.stdout);
            ensure!(
                info.status.success()
                    && tree.contains("Inventory (27)")
                    && tree.contains("Hotbar (9)")
                    && tree.contains("Flame"),
                "{} {}",
                tree,
                String::from_utf8_lossy(&info.stderr)
            );
            let saved = t.path().join(format!("saved-{blank}.psd"));
            let result = Command::new(cli()?)
                .arg("run")
                .arg(&doc)
                .args([
                    "--cmd",
                    "layer.select",
                    "--params",
                    r#"{"name":"Packsmith Guides"}"#,
                    "--cmd",
                    "layer.setProps",
                    "--params",
                    r#"{"visible":true}"#,
                    "--out",
                ])
                .arg(&saved)
                .output()?;
            ensure!(
                result.status.success(),
                "PhotoCraft save failed. {}",
                String::from_utf8_lossy(&result.stderr)
            );
            let data = flatten(&saved)?;
            let pixels = decode(&data)?.into_rgba8();
            assert_eq!(pixels.dimensions(), (512, 512));
            for (x, y, p) in pixels.enumerate_pixels() {
                if blank {
                    assert_eq!(p[3], 0);
                } else {
                    assert_eq!(p, img.get_pixel(x / 2, y / 2));
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod integration {
    use super::*;
    #[test]
    #[ignore = "Requires installed Java clients and PhotoCraft CLI"]
    fn java_templates_and_sync() -> Result<()> {
        let t = tempfile::tempdir()?;
        let mut studio = Studio::new(t.path().join("private"));
        let layouts = layouts::all();
        let mut tested = 0;
        for version in &studio.versions {
            let mut jar = zip::ZipArchive::new(fs::File::open(&version.jar)?)?;
            let mut count = 0;
            for (key, l) in &layouts {
                let Ok(mut f) = jar.by_name(key) else {
                    continue;
                };
                let mut bytes = vec![];
                std::io::Read::read_to_end(&mut f, &mut bytes)?;
                let img = decode(&bytes)?.into_rgba8();
                assert_eq!(
                    img.dimensions(),
                    (l.size[0], l.size[1]),
                    "{key} {}",
                    version.id
                );
                for r in &l.regions {
                    let [x, y, w, h] = r.rect;
                    assert!(x + w <= l.size[0] && y + h <= l.size[1]);
                    if l.kind == "hotbar" {
                        assert_eq!(l.size, [182, 22]);
                        if r.name == "Hotbar (9)" {
                            assert_eq!(r.rect, [1, 1, 180, 20]);
                        }
                    } else if r.name == "Inventory (27)" || r.name == "Hotbar (9)" {
                        for i in 0..r.grid[0] {
                            for j in 0..r.grid[1] {
                                assert_eq!(
                                    img.get_pixel(x + i * 18, y + j * 18).0[0],
                                    55,
                                    "{key} {} slot {i},{j}",
                                    version.id
                                );
                            }
                        }
                    }
                }
                if tested == 0 {
                    let path = t.path().join("test.psd");
                    atomic(&path, &psd::document(l, &img, &img, 1, false)?)?;
                    let output = decode(&flatten(&path)?)?.into_rgba8();
                    for (a, b) in img.pixels().zip(output.pixels()) {
                        assert!(
                            a == b || a[3] == 0 && b[3] == 0,
                            "{key} pixel {a:?} != {b:?}"
                        );
                    }
                }
                count += 1;
            }
            println!("{} · {count} supported GUI assets", version.id);
            if count > 0 {
                tested += 1;
            }
        }
        ensure!(tested > 0, "No matching Java assets.");
        let key = "assets/minecraft/textures/gui/container/inventory.png";
        studio.location = Some(t.path().join("game"));
        studio.call(
            json!({"op":"create","kind":"blank","name":"Test","custom":true,"version":0,"res":32}),
        )?;
        let p = studio.pack.as_ref().unwrap();
        let id = (p.dir.clone(), key.to_string());
        let doc = draft(p, key);
        let output = p.work(key);
        let source = decode(&p.assets[key].bytes)?.into_rgba8();
        let factor = std::env::var("PACKSMITH_UI_SCALE").map_or(2, |s| s.parse::<u32>().unwrap());
        let layered = psd::document(&layouts[key], &source, &source, factor, false)?;
        atomic(&doc, &layered)?;
        let check = p.transfer_check(key)?;
        assert!(!output.exists());
        studio.watches.insert(id.clone(), Watch { stamp: 0, check });
        assert_eq!(studio.sync_templates()?.as_array().unwrap().len(), 1);
        assert_eq!(
            upscale::dimensions(&fs::read(&output)?).unwrap().0,
            256 * factor
        );
        assert!(studio.sync_templates()?.as_array().unwrap().is_empty());
        atomic(&output, &studio.pack.as_ref().unwrap().assets[key].bytes)?;
        atomic(&doc, &layered)?;
        assert!(studio.sync_templates().is_err());
        assert!(!studio.watches.contains_key(&id));
        assert_eq!(decode(&fs::read(output)?)?.width(), 256);
        Ok(())
    }
}
