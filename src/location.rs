//! Private pack identities survive renames without putting marker files in game packs.
use crate::{Studio, pack::*};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, GetFileInformationByHandle,
};

pub(crate) fn file_id(path: &Path) -> Option<String> {
    let f = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // The handle remains owned by f throughout this synchronous call.
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
        return None;
    }
    let created = info.ftCreationTime;
    Some(format!(
        "{}:{}:{}:{}:{}",
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        created.dwHighDateTime,
        created.dwLowDateTime
    ))
}

#[derive(Serialize, Deserialize)]
struct Location {
    #[serde(default)]
    mod_source: bool,
    path: PathBuf,
    id: Option<String>,
    signature: String,
    archive: bool,
    name: String,
}
fn record(dir: &Path) -> Option<Location> {
    serde_json::from_slice(&fs::read(dir.join("location.json")).ok()?).ok()
}
fn signature(path: &Path) -> Result<String> {
    let file = if path.is_dir() {
        path.join("pack.mcmeta")
    } else {
        path.to_owned()
    };
    let mut f = fs::File::open(&file)?;
    let mut digest = Sha256::new();
    digest.update(f.metadata()?.len().to_le_bytes());
    digest.update(stamp(&file).to_le_bytes());
    std::io::copy(&mut (&mut f).take(65536), &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}
impl Project {
    pub fn original(&self) -> Option<&PathBuf> {
        self.archive.as_ref().or(self.live.as_ref())
    }
    pub fn track(&self, dir: &Path) -> Result<()> {
        if let Some(path) = self.original()
            && path.exists()
        {
            let loc = Location {
                path: path.clone(),
                name: self.name.clone(),
                archive: self.archive.is_some(),
                id: file_id(path),
                mod_source: self.mod_source,
                signature: if self.mod_source {
                    String::new()
                } else {
                    signature(path)?
                },
            };
            let bytes = serde_json::to_vec(&loc)?;
            let out = dir.join("location.json");
            if fs::read(&out).ok().as_ref() != Some(&bytes) {
                atomic(&out, &bytes)?;
            }
        }
        Ok(())
    }
}
impl Studio {
    pub fn known_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = self.recent.clone();
        if let Ok(entries) = fs::read_dir(&self.root) {
            for e in entries.flatten() {
                let d = e.path();
                if d.join("project.json").is_file() && !dirs.contains(&d) {
                    dirs.push(d)
                }
            }
        }
        dirs
    }
    pub fn index_existing(&self) {
        for dir in self.known_dirs() {
            if !dir.join("location.json").exists()
                && let Ok(raw) = fs::read(dir.join("project.json"))
                && let Ok(p) = serde_json::from_slice::<Project>(&raw)
            {
                let _ = p.track(&dir);
            }
        }
    }
    pub fn recent_packs(&self) -> Vec<Value> {
        self.recent.iter().map(|d|{
            if let Some(l)=record(d){json!({"modSource":l.mod_source,"name":l.name,"path":l.path,"available":l.path.exists()})}
            else{json!({"name":d.file_name().unwrap_or_default().to_string_lossy(),"path":d,"available":true})}
        }).collect()
    }

    pub fn recognize(&self, path: &Path, mod_source: bool) -> Result<Option<PathBuf>> {
        let id = file_id(path);
        let actual = path.canonicalize()?;
        let mut candidates = vec![];
        for dir in self.known_dirs() {
            let Some(l) = record(&dir) else { continue };
            if l.mod_source != mod_source || l.archive != path.is_file() {
                continue;
            }
            if id.is_some() && id == l.id
                || (id.is_none() || l.id.is_none())
                    && l.path.canonicalize().ok().as_ref() == Some(&actual)
            {
                return Ok(Some(dir));
            }
            // A copy must never inherit another pack's history while the original exists.
            if !l.path.exists() {
                candidates.push((dir, l.signature))
            }
        }
        if mod_source || candidates.is_empty() {
            return Ok(None);
        }
        let sig = signature(path)?;
        candidates.retain(|(_, s)| *s == sig);
        if candidates.len() == 1 {
            let dir = candidates.remove(0).0;
            if path.is_dir() {
                let p: Project = serde_json::from_slice(&fs::read(dir.join("project.json"))?)?;
                let names = files(path)?;
                let known: std::collections::HashSet<_> = p
                    .states
                    .iter()
                    .filter(|(_, v)| v.included)
                    .map(|(k, _)| k)
                    .collect();
                let found: std::collections::HashSet<_> =
                    names.iter().filter(|k| texture(k)).collect();
                if known != found {
                    return Ok(None);
                }
            }
            return Ok(Some(dir));
        }
        Ok(None)
    }

    pub fn reopen_at(&mut self, dir: PathBuf, path: &Path) -> Result<()> {
        let mut p: Project = serde_json::from_slice(&fs::read(dir.join("project.json"))?)?;
        if p.archive.is_some() {
            ensure!(
                stamp(path) == p.archive_stamp,
                "The ZIP changed outside Packsmith. Your working files are safe. Open the changed ZIP as a new copy."
            );
        }
        if p.original().is_some_and(|src| src != path) {
            p.name = path
                .file_name()
                .context("Invalid pack name.")?
                .to_string_lossy()
                .into_owned();
            if p.archive.is_some() {
                p.archive = Some(path.into())
            } else {
                p.live = Some(path.into())
            }
            let next = Pack::load(dir.clone(), p, false)?;
            self.claim_tab(&dir, &next.p)?;
            next.save()?;
            self.parked.remove(&dir);
            if self.pack.as_ref().is_some_and(|current| current.dir == dir) {
                self.pack = Some(next);
                return self.remember();
            }
            return self.activate(next);
        }
        self.open(dir)
    }
}
pub fn check_location(dir: &Path, p: &Project) -> Result<()> {
    if let Some(src) = p.original() {
        ensure!(
            src.exists(),
            "Pack moved or unavailable. Use Open Pack to select the folder or ZIP at its new location."
        );
        if let Some(loc) = record(dir)
            && let Some(expected) = loc.id
            && let Some(actual) = file_id(src)
        {
            ensure!(
                actual == expected,
                "A different pack now occupies this path. Select it with Open Pack."
            );
        }
    }
    Ok(())
}
