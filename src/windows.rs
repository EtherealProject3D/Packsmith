//! Windows own independent worker processes. Hold locks for inactive tabs too.
//! Windows closes the handles on process exit, even after a crash.
use crate::{Studio, location, pack::Project};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
};

pub fn launch(tab: Option<&Path>) -> Result<()> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--new-window");
    if let Some(path) = tab {
        command.arg(path);
    }
    command
        .spawn()
        .context("Cannot start another Packsmith window.")?;
    Ok(())
}
impl Studio {
    pub fn startup(&mut self) -> Result<Option<PathBuf>> {
        if !self.extra_window {
            return Ok(self.recent.first().cloned());
        }
        let Some(path) = self.detached.take() else {
            return Ok(None);
        };
        ensure!(
            self.known_dirs().contains(&path),
            "Detached project is no longer available."
        );
        Ok(Some(path))
    }
    fn lock_file(&self, name: &str) -> Result<File> {
        let locks = self.root.join(".locks");
        fs::create_dir_all(&locks)?;
        Ok(File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(locks.join(name))?)
    }
    pub fn sync_recents(&mut self) -> Result<File> {
        let lock = self.lock_file("recent")?;
        lock.lock()?;
        if let Ok(bytes) = fs::read(self.root.join("recent.json")) {
            self.recent = serde_json::from_slice(&bytes).unwrap_or_default();
        }
        Ok(lock)
    }
    pub fn claim_tab(&mut self, dir: &Path, p: &Project) -> Result<()> {
        if self.locks.contains_key(dir) {
            return Ok(());
        }
        let mut locks = Vec::new();
        for path in std::iter::once(dir).chain(p.original().map(PathBuf::as_path)) {
            let key =
                location::file_id(path).unwrap_or_else(|| path.to_string_lossy().to_lowercase());
            let f = self.lock_file(&format!("{:x}", Sha256::digest(key.as_bytes())))?;
            f.try_lock().context(
                "Already open in another Packsmith window. Close that tab before opening it here.",
            )?;
            locks.push(f);
        }
        self.locks.insert(dir.to_owned(), locks);
        Ok(())
    }
}
