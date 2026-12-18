//! Copy exact working pixels to other open tabs. A destination is rechecked
//! against the versions of both files shown in the confirmation dialog.
use crate::{Studio, pack::*};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value as V, json};
use std::{collections::HashSet, fs, path::Path};

impl Studio {
    pub fn transfer_targets(&self, key: &str) -> Result<V> {
        let source = self.pack.as_ref().context("Open a project first.")?;
        crate::location::check_location(&source.dir, &source.p)?;
        ensure!(
            texture(key) && source.assets.contains_key(key),
            "Choose a texture."
        );
        let mut out = vec![];
        for p in self.parked.values().filter(|p| !p.p.mod_source) {
            let dest = if !p.assets.contains_key(key) {
                crate::migrate::mapped(key, |k| {
                    p.assets
                        .get(k)
                        .is_some_and(|a| !a.bytes.is_empty() && !a.modded)
                })
            } else {
                None
            }
            .unwrap_or_else(|| key.to_owned());
            let check = match p.transfer_check(&dest) {
                Ok(check) => check,
                Err(_) => json!({"unavailable":true}),
            };
            out.push(json!({"id":p.dir,"name":p.p.name,"folder":p.p.archive.as_ref().or(p.p.live.as_ref()).unwrap_or(&p.dir),
                "version":p.p.version.id,"archive":p.p.archive.is_some(),"key":dest,"check":check}));
        }
        out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        Ok(json!(out))
    }
    pub fn transfer(&mut self, key: &str, request: &V) -> Result<V> {
        let choices = request["targets"]
            .as_array()
            .context("Select a destination.")?;
        ensure!(!choices.is_empty(), "Select a destination.");
        let plans = self.transfer_targets(key)?;
        let source = self.pack.as_ref().context("No active project.")?;
        let a = &source.assets[key];
        let file = source.work(key);
        let working = file.try_exists()?;
        // A working file can disappear while the project picker is open.
        // Never fall back to reference pixels for a selected working PNG.
        ensure!(
            working
                || a.stamp == 0
                    && !source
                        .p
                        .states
                        .get(key)
                        .is_some_and(|s| s.working && s.included),
            "Source PNG disappeared. Refresh the source project and select the texture again."
        );
        // A removed override can still be saved for Undo. In Mods the user
        // sees the original, so transfer its pixels and metadata together.
        let reference = request["reference"] == true;
        let png = if reference {
            ensure!(
                !a.bytes.is_empty() && !source.p.states.get(key).is_some_and(|s| s.included),
                "The displayed original changed. Choose the texture again."
            );
            a.bytes.clone()
        } else if working {
            fs::read(&file)?
        } else {
            source.bytes(key, false)?
        };
        crate::upscale::validate(&png)?;
        let meta = if reference {
            a.jar_meta.clone()
        } else if working {
            read_sidecar(&source.work(&format!("{key}.mcmeta")))?
        } else {
            a.meta.clone()
        };
        if let Some(raw) = &meta {
            serde_json::from_slice::<V>(raw).context("Invalid source texture metadata.")?;
        }
        let mut seen = HashSet::new();
        for t in choices {
            let id = t["id"].as_str().context("Choose an open project.")?;
            ensure!(seen.insert(id), "Duplicate destination.");
            let plan = plans
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == t["id"])
                .context("The destination tab is no longer open.")?;
            ensure!(
                plan["check"]["unavailable"] != true,
                "That project folder is unavailable."
            );
            ensure!(
                plan["key"] == t["key"] && plan["check"] == t["check"],
                "Destination changed. Reopen Use in to review it."
            );
            ensure!(
                plan["check"]["conflict"] != true || t["replace"] == true,
                "Confirm replacement in the destination project."
            );
        }
        let mut copied = vec![];
        let mut errors = vec![];
        for t in choices {
            let p = self
                .parked
                .get_mut(Path::new(t["id"].as_str().unwrap()))
                .unwrap();
            let dest = t["key"].as_str().unwrap();
            match p
                .receive(dest, &png, meta.as_deref(), &t["check"])
                .and_then(|_| p.save())
            {
                Ok(()) => copied.push(p.p.name.clone()),
                Err(e) => errors.push(format!("{} · {e:#}", p.p.name)),
            }
        }
        Ok(json!({"copied":copied,"errors":errors}))
    }
}

impl Pack {
    pub(crate) fn transfer_check(&self, key: &str) -> Result<V> {
        crate::location::check_location(&self.dir, &self.p)?;
        ensure!(texture(key), "Invalid texture path.");
        if self.p.mod_source {
            self.check_source(key)?;
        }
        let file = self.work(key);
        let side = self.work(&format!("{key}.mcmeta"));
        let root = self.p.live.as_ref().unwrap_or(&self.dir);
        let mut parent = file.parent().unwrap();
        while !parent.try_exists()? {
            parent = parent.parent().context("Pack folder unavailable.")?;
        }
        ensure!(
            parent.canonicalize()?.starts_with(root.canonicalize()?)
                && !file.is_symlink()
                && !side.is_symlink(),
            "Check the destination texture folder."
        );
        let state = self.p.states.get(key);
        // Cross-pack transfers also protect saved copies and sidecars. The
        // local picker and drop target only replace a PNG in the active pack.
        let exists = file.try_exists()?;
        let overwrite = if self.p.live.is_some() {
            exists
        } else {
            state.is_some_and(|s| s.included)
                && (exists || self.dir.join("Source").join(key).is_file())
        };
        let conflict = exists
            || side.try_exists()?
            || state.is_some_and(|s| s.included)
            || self.dir.join("Excluded").join(key).is_file();
        Ok(
            json!({"png":stamp(&file),"meta":stamp(&side),"conflict":conflict,"overwrite":overwrite,
            "done":state.is_some_and(|s|s.complete)}),
        )
    }
    pub(crate) fn receive(
        &mut self,
        key: &str,
        png: &[u8],
        meta: Option<&[u8]>,
        check: &V,
    ) -> Result<()> {
        ensure!(
            self.transfer_check(key)? == *check,
            "The destination changed. Please retry."
        );
        let file = self.work(key);
        let side = self.work(&format!("{key}.mcmeta"));
        let prev = self.dir.join("Excluded").join(key);
        let previous = if file.is_file() {
            Some((fs::read(&file)?, read_sidecar(&side)?))
        } else if self.p.live.is_some() && prev.is_file() {
            Some((
                fs::read(prev)?,
                read_sidecar(&self.dir.join("Excluded").join(format!("{key}.mcmeta")))?,
            ))
        } else if self.p.live.is_none() && self.assets.get(key).is_some_and(|a| a.imported) {
            Some((self.bytes(key, true)?, self.assets[key].meta.clone()))
        } else {
            None
        };
        if self.assets.contains_key(key) {
            self.snapshot(key)?;
        }
        let saved = self.preserve_removed(key)?;
        let backup = self.dir.join("Backup");
        if let Some((data, old_meta)) = &previous {
            atomic(&backup.join(key), data)?;
            set_sidecar(&backup.join(format!("{key}.mcmeta")), old_meta.as_deref())?;
        }
        let custom = self
            .assets
            .get(key)
            .is_none_or(|a| a.bytes.is_empty() && !a.imported);
        if custom {
            atomic(&self.dir.join("Source").join(key), png)?;
            set_sidecar(&self.dir.join("Source").join(format!("{key}.mcmeta")), meta)?;
        }
        atomic(&self.dir.join("Last").join(key), png)?;
        ensure!(
            self.transfer_check(key)? == *check,
            "The destination changed while copying."
        );
        let old_side = read_sidecar(&side)?;
        if old_side.is_none()
            && let Some(raw) = meta
        {
            write_new(&side, raw)?
        } else if old_side.as_deref() != meta {
            set_sidecar(&side, meta)?;
        }
        let result = if check["png"] == 0 {
            write_new(&file, png)
        } else {
            atomic(&file, png)
        };
        if let Err(e) = result {
            set_sidecar(&side, old_side.as_deref())?;
            bail!(e)
        }
        let a = self.assets.entry(key.into()).or_default();
        a.imported |= custom;
        a.set_meta(meta.map(Vec::from));
        a.stamp = stamp(&file);
        let s = self.p.states.entry(key.into()).or_default();
        if saved.is_some() {
            s.before_source = saved;
        }
        s.imported = a.imported;
        s.included = true;
        s.working = true;
        s.complete = false;
        s.pruned = false;
        s.prepared = 0;
        s.upscaled = false;
        s.undo_pair = previous.is_some();
        Ok(())
    }

    pub fn undo_transfer(&mut self, key: &str) -> Result<()> {
        let backup = self.dir.join("Backup");
        let png = fs::read(backup.join(key))?;
        let meta = read_sidecar(&backup.join(format!("{key}.mcmeta")))?;
        let check = self.transfer_check(key)?;
        ensure!(
            check["png"] == self.assets[key].stamp && check["png"] != 0,
            "The working texture changed. Refresh before using Undo."
        );
        self.receive(key, &png, meta.as_deref(), &check)
    }
}
