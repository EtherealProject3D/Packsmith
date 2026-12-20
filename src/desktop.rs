use crate::pack::{Pack, atomic};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    ptr::null,
};
use windows_sys::Win32::{
    System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
    UI::{
        Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems, ShellExecuteW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

/// Resolve both desktop actions from the same library entry. Asset keys use
/// archive separators, whereas Explorer expects a native Windows file path.
pub fn working_png(pack: &Pack, key: &str) -> Result<PathBuf> {
    ensure!(
        pack.assets.contains_key(key) && key.ends_with(".png"),
        "Unknown texture."
    );
    let path = std::path::absolute(pack.work(key))?;
    ensure!(
        path.is_file(),
        "Working PNG missing. Prepare the texture again.\n{}",
        path.display()
    );
    Ok(path)
}

fn shell(path: &Path, select: bool) -> Result<()> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // The request worker has no COM apartment of its own. Keep the path and
    // PIDL alive until the synchronous Shell call returns, then release both.
    unsafe {
        let hr = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        ensure!(hr >= 0, "Could not initialize the Windows Shell ({hr:#x}).");
        let ok = if select {
            let item = ILCreateFromPathW(wide.as_ptr());
            if item.is_null() {
                false
            } else {
                // A zero count selects this single item in its parent folder.
                let hr = SHOpenFolderAndSelectItems(item, 0, null(), 0);
                ILFree(item);
                hr >= 0
            }
        } else {
            ShellExecuteW(
                std::ptr::null_mut(),
                windows_sys::core::w!("open"),
                wide.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            ) as isize
                > 32
        };
        CoUninitialize();
        ensure!(ok, "Windows couldn't open {}", path.display());
    }
    Ok(())
}

pub fn reveal(path: &Path) -> Result<()> {
    if path.is_dir() {
        return shell(path, false);
    }
    ensure!(path.is_file(), "Working file missing: {}", path.display());
    if shell(path, true).is_err() {
        // Some Shell providers cannot select files. Still show their real parent.
        shell(path.parent().context("Missing parent folder")?, false)?;
    }
    Ok(())
}

pub struct Editor {
    settings: PathBuf,
    selected: Option<PathBuf>,
}

pub(crate) fn photocraft() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("ProgramFiles")?).join(r"PhotoCraft\photocraft.exe");
    path.is_file().then_some(path)
}

fn check_editor(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute()
            && path.is_file()
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("exe")),
        "Editor unavailable. Choose a different .exe under Default editor.\n{}",
        path.display()
    );
    ensure!(
        path != std::env::current_exe()?,
        "Select an image editor instead of Packsmith."
    );
    Ok(())
}

impl Editor {
    pub fn load(settings: PathBuf) -> Self {
        // An explicit null means Windows default. Only auto-detect on first use.
        let selected = fs::read(&settings)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Option<PathBuf>>(&bytes).ok())
            .unwrap_or_else(photocraft);
        Self { settings, selected }
    }

    pub fn info(&self) -> Value {
        let name = self
            .selected
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|n| n.to_str())
            .unwrap_or("Windows default");
        let label = if name.eq_ignore_ascii_case("photocraft") {
            "PhotoCraft"
        } else {
            name
        };
        json!({"label":label,"path":self.selected,"photocraft":photocraft()})
    }

    pub fn choose(&mut self, mode: &str) -> Result<Value> {
        // Custom programs can only come from the native file chooser. Projects
        // and the webview never specify an executable or command line.
        let path = match mode {
            "windows" => None,
            "photocraft" => {
                Some(photocraft().context("PhotoCraft was not found. Browse to its .exe.")?)
            }
            "browse" => {
                let Some(exe) = rfd::FileDialog::new()
                    .set_title("Choose the default PNG editor for Packsmith")
                    .add_filter("Image editor", &["exe"])
                    .pick_file()
                else {
                    return Ok(Value::Null);
                };
                Some(exe)
            }
            _ => anyhow::bail!("Unknown editor option."),
        };
        self.save(path)?;
        Ok(self.info())
    }

    pub(crate) fn save(&mut self, path: Option<PathBuf>) -> Result<()> {
        if let Some(editor) = &path {
            check_editor(editor)?;
        }
        atomic(&self.settings, &serde_json::to_vec(&path)?)?;
        self.selected = path;
        Ok(())
    }

    pub fn open(&self, png: &Path) -> Result<()> {
        if let Some(editor) = &self.selected {
            check_editor(editor)?;
            Command::new(editor).arg(png).spawn().with_context(|| {
                format!(
                    "Could not launch {}. Check Default editor.",
                    editor.display()
                )
            })?;
            Ok(())
        } else {
            shell(png, false)
        }
    }
}
