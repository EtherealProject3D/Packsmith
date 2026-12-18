//! A playable pack lives in its own directory. The project file, snapshots and
//! excluded assets always stay in Packsmith's private project directory.
use super::{Studio, unique};
use crate::pack::*;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value as V, json};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use zip::{ZipWriter, write::SimpleFileOptions};

pub fn vanilla_destination() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r".minecraft\resourcepacks")
}
pub fn profile_destination(mods: &Path) -> PathBuf {
    let path = mods.parent().unwrap_or(mods).join("resourcepacks");
    std::path::absolute(&path).unwrap_or(path)
}
fn valid_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && !name.contains('/')
            && safe(name)
            && !name.chars().any(char::is_control),
        "Enter a valid folder name without slashes, reserved names or a trailing period."
    );
    Ok(())
}

impl Studio {
    /// Reuse project records (especially ZIP working copies) when a pack is
    /// opened by its game path rather than by its private project.json.
    pub fn open_pack(&mut self, version: usize, confirmed: bool) -> Result<V> {
        let path = self
            .source
            .as_ref()
            .context("Choose a pack folder or ZIP.")?
            .clone();
        if let Some(id) = self.existing_tab(&path) {
            self.switch(&id)?;
            return Ok(self.pack.as_ref().unwrap().overview());
        }
        let canonical = path.canonicalize()?;
        if let Some(dir) = self.recognize(&path, false)? {
            self.reopen_at(dir, &path)?;
            return Ok(self.pack.as_ref().unwrap().overview());
        }
        let meta = if path.is_dir() {
            metadata(&path)?
        } else {
            let mut zip = zip::ZipArchive::new(File::open(&path)?)?;
            let root = archive_root(&zip)?;
            serde_json::from_reader(
                zip.by_name(&format!("{root}pack.mcmeta"))?
                    .take(4 * 1024 * 1024),
            )?
        };
        if !confirmed {
            return Ok(
                json!({"unfamiliar":true,"name":path.file_name().unwrap_or_default().to_string_lossy(),"path":path,"zip":path.is_file()}),
            );
        }
        let detected = crate::migrate::format_of(&meta);
        let ver = self
            .versions
            .get(version)
            .or_else(|| {
                self.versions
                    .iter()
                    .find(|v| Some((v.major, v.minor)) == detected)
            })
            .or_else(|| self.versions.first())
            .context("Select a Minecraft Java client JAR first.")?
            .clone();
        let mods = self
            .mods
            .iter()
            .find(|m| profile_destination(m).canonicalize().ok().as_deref() == canonical.parent())
            .or_else(|| {
                self.mods
                    .iter()
                    .find(|m| m.to_string_lossy().contains(&ver.id))
            })
            .cloned();
        self.create_folder(&json!({"kind":"edit"}), Project::new(ver, mods))
    }

    pub fn create_folder(&mut self, request: &V, mut project: Project) -> Result<V> {
        let kind = request["kind"]
            .as_str()
            .context("Choose a starting point.")?;
        let mut conversion = None;
        let export_dir;
        let exported;
        let source = match kind {
            "convert" if request["current"] == true => {
                let active = self.pack.as_ref().context("Open a pack first.")?;
                if let Some(live) = &active.p.live {
                    Some(live)
                } else {
                    export_dir = tempfile::tempdir()?;
                    exported = export_dir.path().join("pack.zip");
                    active.export(&exported)?;
                    Some(&exported)
                }
            }
            "copy" | "edit" | "convert" => Some(
                self.source
                    .as_ref()
                    .context("Choose a folder or ZIP first.")?,
            ),
            "blank" | "vanilla" => None,
            _ => bail!("Choose a starting point."),
        };
        project.blank = kind == "blank";
        if project.blank {
            ensure!(
                matches!(
                    request["res"].as_u64(),
                    Some(16 | 32 | 64 | 128 | 256 | 512)
                ),
                "Choose a base resolution for your blank pack."
            );
        }
        if kind == "edit" {
            let src = source.unwrap();
            project.name = src
                .file_name()
                .context("Choose a pack.")?
                .to_string_lossy()
                .into_owned();
            project.description.clear();
        } else {
            valid_name(&project.name)?;
        }
        fs::create_dir_all(&self.root)?;
        // Reserve a first-run project's path before choosing the new directory.
        if let Some(p) = &self.pack
            && !p.dir.exists()
        {
            p.save()?;
        }
        let private = unique(&self.root, &project.name);
        let state = tempfile::tempdir_in(&self.root)?;
        let mut staging = None;
        let mut destination = None;
        let mut live;
        if kind == "edit" {
            let src = source.unwrap();
            if src.is_dir() {
                // Opening an existing pack must not rewrite any file in it.
                metadata(src)?;
                ensure!(
                    !self.root.canonicalize()?.starts_with(src.canonicalize()?),
                    "Select a pack outside the Packsmith state directory."
                );
                live = src.clone();
            } else {
                ensure!(
                    src.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("zip")),
                    "Only a ZIP can be saved as an archive."
                );
                live = state.path().join("Work");
                fs::create_dir(&live)?;
                import(src, &live)?;
                project.archive = Some(src.clone());
                project.archive_stamp = stamp(src);
            }
        } else {
            let root = if request["custom"] == true {
                self.location
                    .clone()
                    .context("Choose your resourcepacks folder.")?
            } else if let Some(index) = request["profile"].as_u64() {
                profile_destination(self.mods.get(index as usize).context("Select a profile.")?)
            } else {
                vanilla_destination()
            };
            let target = root.join(&project.name);
            ensure!(
                !target.exists(),
                "A folder or file named “{}” already exists here. Choose a different name or use Open Pack.",
                project.name
            );
            fs::create_dir_all(&root)?;
            ensure!(
                root.canonicalize()? != self.root.canonicalize()?,
                "Choose the game's resourcepacks folder instead of Packsmith's project directory."
            );
            if let Some(src) = source
                && src.is_dir()
            {
                ensure!(
                    !root.canonicalize()?.starts_with(src.canonicalize()?),
                    "Choose a destination outside the original pack."
                );
            }
            // Stage on the same volume, then publish the complete folder at once.
            let stage = tempfile::tempdir_in(&root)?;
            live = stage.path().to_owned();
            let mut meta = if let Some(src) = source {
                import(src, &live)?
            } else {
                let mut value = json!({"pack":{}});
                project
                    .version
                    .apply_format(value["pack"].as_object_mut().unwrap());
                value
            };
            if kind == "convert" {
                let report =
                    crate::migrate::convert(&live, &mut meta, &project.version, &self.versions)?;
                atomic(
                    &state.path().join("conversion.json"),
                    &serde_json::to_vec_pretty(&report)?,
                )?;
                conversion = Some(report);
            }
            if source.is_none() || !project.description.is_empty() {
                meta["pack"]["description"] = json!(project.description);
            }
            if source.is_none() || !project.description.is_empty() || kind == "convert" {
                atomic(
                    &live.join("pack.mcmeta"),
                    &serde_json::to_vec_pretty(&meta)?,
                )?;
            }
            fs::create_dir_all(live.join("assets/minecraft/textures"))?;
            if request["icon"] == true {
                let bytes = fs::read(self.icon.as_ref().context("Choose a pack icon.")?)?;
                atomic(&live.join("pack.png"), &bytes)?;
            }
            staging = Some(stage);
            destination = Some(target);
        }
        project.live = Some(live.clone());
        let mut pack = Pack::load(state.path().into(), project, true)?;
        if kind == "vanilla" {
            crate::upscale::write_vanilla(&mut pack, &live, &self.progress)?;
        }
        if let Some(target) = destination {
            live = target;
        } else if pack.p.archive.is_some() {
            live = private.join("Work");
        }
        pack.p.live = Some(live.clone());
        pack.save()?;
        if let Some(stage) = staging {
            ensure!(!live.exists(), "Destination already exists.");
            fs::rename(stage.path(), &live)
                .context("Could not finish creating the resource pack folder")?;
        }
        fs::rename(state.path(), &private)
            .context("Could not finish saving the Packsmith project")?;
        pack.dir = private;
        pack.p.track(&pack.dir)?;
        self.activate(pack)?;
        let mut overview = self.pack.as_ref().unwrap().overview();
        if let Some(report) = conversion {
            overview["report"] = report;
        }
        Ok(overview)
    }
}

impl Pack {
    pub fn icon_path(&self) -> PathBuf {
        self.p.live.as_ref().unwrap_or(&self.dir).join("pack.png")
    }
    pub fn update_description(&self, text: &str) -> Result<()> {
        if let Some(live) = &self.p.live
            && text != self.p.description
        {
            let mut value = metadata(live)?;
            value["pack"]["description"] = json!(text);
            atomic(
                &live.join("pack.mcmeta"),
                &serde_json::to_vec_pretty(&value)?,
            )?;
        }
        Ok(())
    }
    /// Snapshot on first edit, not when browsing a potentially multi-GB pack.
    pub fn snapshot(&self, key: &str) -> Result<()> {
        let a = self.assets.get(key).context("Unknown texture")?;
        if self.p.live.is_none() {
            return Ok(());
        }
        let mut png = self.work(key);
        if !png.is_file() {
            png = self.dir.join("Excluded").join(key);
            if !png.is_file() {
                return Ok(());
            }
        }
        let source = self.dir.join("Source").join(key);
        let last = self.dir.join("Last").join(key);
        if a.imported && !source.exists() {
            if self.p.mod_source {
                let meta = read_sidecar(&self.work(&format!("{key}.mcmeta")))?;
                set_sidecar(&source.with_extension("png.mcmeta"), meta.as_deref())?;
            }
            atomic(&source, &fs::read(&png)?)?;
        }
        if !last.exists() {
            atomic(&last, &fs::read(&png)?)?;
        }
        Ok(())
    }
    pub fn exclude_live(&self, key: &str) -> Result<()> {
        // The saved PNG itself can serve as the source until the first edit.
        // Avoid duplicating an entire imported pack in Source and Last.
        let file = self.work(key);
        let copy = self.dir.join("Excluded").join(key);
        let side = self.work(&format!("{key}.mcmeta"));
        let meta = self.dir.join("Excluded").join(format!("{key}.mcmeta"));
        atomic(&copy, &fs::read(&file)?)?;
        if side.try_exists()? {
            atomic(&meta, &fs::read(&side)?)?;
        } else if meta.try_exists()? {
            fs::remove_file(&meta)?;
        }
        ensure!(
            stamp(&file) == self.assets[key].stamp,
            "PNG changed while saving. Try again."
        );
        if meta.is_file() {
            fs::remove_file(&side)?;
        }
        if let Err(e) = fs::remove_file(&file) {
            if meta.exists() {
                atomic(&side, &fs::read(meta)?)?;
            }
            return Err(e.into());
        }
        Ok(())
    }
    pub fn reinclude_live(&mut self, key: &str) -> Result<()> {
        let excluded = self.dir.join("Excluded");
        let file = self.work(key);
        let meta = excluded.join(format!("{key}.mcmeta"));
        let side = self.work(&format!("{key}.mcmeta"));
        let restore = |src: &Path, dest: &Path| -> Result<()> {
            let dir = dest.parent().context("Missing directory")?;
            fs::create_dir_all(dir)?;
            let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
            io::copy(&mut File::open(src)?, tmp.as_file_mut())?;
            tmp.persist_noclobber(dest)?;
            Ok(())
        };
        ensure!(
            !file.try_exists()? && !side.try_exists()?,
            "A file already exists here. Review the pack folder first."
        );
        let with_meta = meta.try_exists()?;
        if with_meta {
            restore(&meta, &side)?;
        }
        if let Err(error) = restore(&excluded.join(key), &file) {
            if with_meta {
                fs::remove_file(&side)?;
            }
            return Err(error);
        }
        let rev = stamp(&file);
        self.assets.get_mut(key).unwrap().stamp = rev;
        let s = self.p.states.entry(key.into()).or_default();
        if s.prepared != 0 {
            s.prepared = rev;
        }
        Ok(())
    }
    pub fn zip_folder(&self, root: &Path, target: &Path) -> Result<usize> {
        metadata(root)?;
        ensure!(
            !target.starts_with(root),
            "Choose a ZIP outside the pack folder."
        );
        let mut tmp = tempfile::NamedTempFile::new_in(target.parent().context("Invalid output")?)?;
        let mut count = 0;
        {
            let mut zip = ZipWriter::new(tmp.as_file_mut());
            let opt =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for key in files(root)? {
                let path = root.join(&key);
                zip.start_file(&key, opt)?;
                if texture(&key) {
                    let bytes = fs::read(path)?;
                    crate::upscale::validate(&bytes)
                        .with_context(|| format!("Invalid PNG: {key}"))?;
                    zip.write_all(&bytes)?;
                    count += 1;
                } else {
                    io::copy(&mut File::open(path)?, &mut zip)?;
                }
            }
            zip.finish()?;
        }
        tmp.persist(target)?;
        Ok(count)
    }
    pub fn save_archive(&mut self) -> Result<V> {
        let path = self
            .p
            .archive
            .clone()
            .context("This project is a folder.")?;
        ensure!(
            path.extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
                && path.is_file(),
            "The original ZIP is unavailable. Export a new ZIP instead."
        );
        ensure!(
            stamp(&path) == self.p.archive_stamp,
            "The ZIP changed outside Packsmith. Use Export ZIP to save a separate copy."
        );
        let backup = self.dir.join("Original.zip");
        if !backup.exists() {
            let mut tmp = tempfile::NamedTempFile::new_in(&self.dir)?;
            io::copy(&mut File::open(&path)?, tmp.as_file_mut())?;
            tmp.persist_noclobber(&backup)?;
        }
        let count = self.zip_folder(
            self.p.live.as_ref().context("Missing working folder.")?,
            &path,
        )?;
        self.p.archive_stamp = stamp(&path);
        self.save()?;
        Ok(json!({"path":path,"backup":backup,"count":count}))
    }
}

// MoveFileW refuses to overwrite even if a target appears between the dialog
// and the rename. The private state directory (and therefore its id) stays put.
fn rename_pack_path(from: &Path, to: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let (a, b) = (wide(from), wide(to));
    // Both paths are nul-terminated and valid for the duration of this call.
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(a.as_ptr(), b.as_ptr()) } == 0 {
        return Err(io::Error::last_os_error()).context(
            "Rename failed. Check the name, permissions and whether the target already exists.",
        );
    }
    Ok(())
}
impl Pack {
    pub fn rename_pack(&mut self, name: &str) -> Result<()> {
        let old = self
            .p
            .original()
            .context("This legacy project has no pack folder.")?
            .clone();
        let mut leaf = name.trim().to_owned();
        valid_name(&leaf)?;
        if self.p.archive.is_some() {
            ensure!(
                stamp(&old) == self.p.archive_stamp,
                "The ZIP changed outside Packsmith."
            );
            if !leaf.to_ascii_lowercase().ends_with(".zip") {
                leaf.push_str(".zip");
            }
            ensure!(leaf.len() > 4, "Enter a ZIP name.");
        }
        let dest = old.with_file_name(&leaf);
        if dest == old {
            return Ok(());
        }
        let previous = self.p.clone();
        rename_pack_path(&old, &dest)?;
        if self.p.archive.is_some() {
            self.p.archive = Some(dest.clone())
        } else {
            self.p.live = Some(dest.clone())
        }
        self.p.name = leaf;
        if let Err(e) = self.save() {
            rename_pack_path(&dest, &old).with_context(|| {
                format!(
                    "Could not restore the old name. The pack is at {}",
                    dest.display()
                )
            })?;
            self.p = previous;
            self.p.track(&self.dir)?;
            return Err(e);
        }
        Ok(())
    }
}
