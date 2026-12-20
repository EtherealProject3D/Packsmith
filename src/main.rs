#![windows_subsystem = "windows"]
mod desktop;
mod drag;
mod folders;
mod layouts;
mod location;
mod migrate;
mod mod_source;
mod pack;
mod panel;
mod psd;
mod references;
mod replacement;
mod templates;
#[cfg(test)]
mod tests;
mod transfer;
mod updates;
mod upscale;
mod windows;
use anyhow::{Context, Result, bail, ensure};
use desktop::{Editor, reveal, working_png};
use pack::*;
use rfd::FileDialog;
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, atomic::Ordering, mpsc},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalPosition, LogicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Icon, Theme, Window, WindowId},
};
use wry::{
    WebContext, WebView, WebViewBuilder,
    http::{Request, Response},
};

fn title(s: &str) -> String {
    let name = s
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
        .take(55)
        .collect::<String>();
    if name.trim().is_empty() {
        "Pack".to_owned()
    } else {
        name.trim().to_owned()
    }
}
fn unique(root: &Path, name: &str) -> PathBuf {
    let n = title(name);
    let mut d = root.join(&n);
    for i in 2.. {
        if !d.exists() {
            break;
        }
        d = root.join(format!("{n} ({i})"));
    }
    d
}
struct Studio {
    generation: u64,
    watches: HashMap<(PathBuf, String), templates::Watch>,
    outgoing: Option<tempfile::TempDir>,
    incoming: Option<drag::Pending>,
    locks: HashMap<PathBuf, Vec<fs::File>>,
    extra_window: bool,
    detached: Option<PathBuf>,
    replacement: Option<replacement::Pending>,
    update: Option<updates::Offer>,
    staged: Option<tempfile::TempPath>,
    parked: HashMap<PathBuf, Pack>,
    progress: Arc<upscale::Progress>,
    editor: Editor,
    root: PathBuf,
    versions: Vec<Version>,
    mods: Vec<PathBuf>,
    recent: Vec<PathBuf>,
    pack: Option<Pack>,
    source: Option<PathBuf>,
    icon: Option<PathBuf>,
    location: Option<PathBuf>,
}
impl Studio {
    fn new(root: PathBuf) -> Self {
        let (versions, mods) = discover();
        let recent: Vec<PathBuf> = fs::read(root.join("recent.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let studio = Self {
            generation: 1,
            watches: HashMap::new(),
            outgoing: None,
            incoming: None,
            locks: HashMap::new(),
            extra_window: false,
            detached: None,
            replacement: None,
            update: None,
            staged: None,
            parked: HashMap::new(),
            progress: Arc::default(),
            editor: Editor::load(
                PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
                    .join("Packsmith/editor.json"),
            ),
            root,
            versions,
            mods,
            recent,
            pack: None,
            source: None,
            icon: None,
            location: None,
        };
        studio.index_existing();
        studio
    }
    fn remember(&mut self) -> Result<()> {
        let _lock = self.sync_recents()?;
        if let Some(p) = &self.pack {
            self.recent.retain(|d| d != &p.dir);
            self.recent.insert(0, p.dir.clone());
            self.recent.truncate(30);
            atomic(
                &self.root.join("recent.json"),
                &serde_json::to_vec(&self.recent)?,
            )?;
        }
        Ok(())
    }
    fn activate(&mut self, pack: Pack) -> Result<()> {
        if let Some(current) = &self.pack
            && !current.dir.exists()
        {
            current.save()?;
        }
        self.claim_tab(&pack.dir, &pack.p)?;
        if let Some(previous) = self.pack.replace(pack) {
            self.parked.insert(previous.dir.clone(), previous);
        }
        self.remember()
    }
    fn switch(&mut self, dir: &Path) -> Result<()> {
        if let Some(current) = self.pack.as_ref().filter(|p| p.dir == dir) {
            return location::check_location(&current.dir, &current.p);
        }
        let tab = self
            .parked
            .get_mut(dir)
            .context("That project tab is no longer open.")?;
        location::check_location(&tab.dir, &tab.p)?;
        tab.refresh()?;
        let next = self.parked.remove(dir).unwrap();
        self.activate(next)
    }
    fn existing_tab(&self, dir: &Path) -> Option<PathBuf> {
        let path = dir.canonicalize().ok()?;
        self.pack
            .iter()
            .chain(self.parked.values())
            .find(|p| {
                location::check_location(&p.dir, &p.p).is_ok()
                    && [Some(&p.dir), p.p.live.as_ref(), p.p.archive.as_ref()]
                        .into_iter()
                        .flatten()
                        .any(|d| d.canonicalize().is_ok_and(|d| d == path))
            })
            .map(|p| p.dir.clone())
    }
    fn open(&mut self, dir: PathBuf) -> Result<()> {
        if let Some(id) = self.existing_tab(&dir) {
            return self.switch(&id);
        }
        let mut p: Project = serde_json::from_slice(&fs::read(dir.join("project.json"))?)?;
        location::check_location(&dir, &p)?;
        if let Some(src) = p.archive.as_ref().or(p.live.as_ref())
            && let Some(id) = self.existing_tab(src)
        {
            return self.switch(&id);
        }
        if !p.version.jar.is_file()
            && let Some(v) = self.versions.iter().find(|v| v.id == p.version.id)
        {
            p.version = v.clone()
        }
        self.activate(Pack::load(dir, p, false)?)
    }
    fn catalog(&self) -> V {
        json!({"layouts":layouts::all(),"versions":self.versions,"mods":self.mods,"recent":self.recent_packs(),"root":self.root,"editor":self.editor.info(),"defaultFolder":folders::vanilla_destination(),"destinations":self.mods.iter().map(|m|folders::profile_destination(m)).collect::<Vec<_>>()})
    }
    fn call(&mut self, v: V) -> Result<V> {
        let field = |k: &str| v[k].as_str().unwrap_or("");
        let op = field("op");
        if op == "viewerData" || op == "viewerModel" {
            return self.viewer_data(&v);
        }
        if let Some(id) = v["project"].as_str() {
            ensure!(
                self.pack.as_ref().is_some_and(|p| p.dir == Path::new(id)),
                "Project changed. Please retry in the active tab."
            );
        }
        let key = field("key");
        let mode = field("mode");
        let res = v["res"].as_u64().unwrap_or(16) as u32;
        let idx = |k: &str| v[k].as_u64().unwrap_or(u64::MAX) as usize;
        match op {
            "template" => return self.template(&v, key, mode),
            "syncTemplates" => return self.sync_templates(),
            "beginDrag" => return self.begin_drag(field("token"), &v["keys"]),
            "planDrop" => return self.plan_drop(field("token"), Path::new(field("to")), key),
            "copyDrop" => return self.finish_drop(field("token"), mode, v["overwrite"] == true),
            "cancelDrop" => {
                self.incoming = None;
                return Ok(V::Null);
            }
            "modEditor" => {
                let path = self.mod_edit_path(key, Path::new(field("to")))?;
                self.editor.open(&path)?;
                return Ok(V::Null);
            }
            "writePng" => return self.write_png(&v),
            "cancelPng" => {
                self.replacement = None;
                return Ok(V::Null);
            }
            "checkUpdates" => {
                self.update = None;
                let (info, offer) = updates::check(v["development"] == true)?;
                self.update = offer;
                return Ok(info);
            }
            "installUpdate" => {
                let offer = self
                    .update
                    .take()
                    .context("Check for updates before installing.")?;
                self.staged = Some(offer.download(field("version"))?);
                return Ok(V::Null);
            }
            "newWindow" => {
                windows::launch(None)?;
                return Ok(V::Null);
            }
            "init" => {
                let detached = self.detached.is_some();
                let mut error = None;
                if let Some(d) = self.startup()?
                    && let Err(e) = self.open(d)
                {
                    error = Some(format!("Could not reopen the last project. {e:#}"))
                }
                return Ok(
                    json!({"catalog":self.catalog(),"pack":self.pack.as_ref().map(Pack::overview),"error":error,"detached":detached}),
                );
            }
            "catalog" => {
                self.sync_recents()?;
                return Ok(self.catalog());
            }
            "openMod" => {
                let Some(path) = FileDialog::new()
                    .set_title("Select the mod project or source resources folder")
                    .pick_folder()
                else {
                    return Ok(V::Null);
                };
                return self.open_mod(&path);
            }
            "openPack" => return self.open_pack(idx("version"), v["confirmed"] == true),
            "transferTargets" => return self.transfer_targets(key),
            "transfer" => return self.transfer(key, &v),
            "conversionReport" => {
                let p = self.pack.as_ref().context("Open a pack first.")?;
                return Ok(serde_json::from_slice(&fs::read(
                    p.dir.join("conversion.json"),
                )?)?);
            }
            "switchTab" => {
                self.switch(Path::new(field("to")))?;
                return Ok(self.pack.as_ref().unwrap().overview());
            }
            "closeTab" | "detach" => {
                let target = Path::new(field("close"));
                let current = self.pack.as_ref().context("No active project.")?;
                let current_id = current.dir.clone();
                let moving = self
                    .pack
                    .iter()
                    .chain(self.parked.values())
                    .find(|p| p.dir == target)
                    .context("Choose an open project.")?;
                if op == "detach" {
                    location::check_location(&moving.dir, &moving.p)?;
                }
                if current_id == target {
                    if self.parked.is_empty() {
                        if op == "detach" {
                            windows::launch(Some(target))?;
                        }
                        self.pack = None;
                        self.watches.retain(|(d, _), _| d != target);
                        self.locks.remove(target);
                        return Ok(V::Null);
                    }
                    let next = Path::new(field("to"));
                    ensure!(self.parked.contains_key(next), "Select another open tab.");
                    self.switch(next)?;
                }
                if op == "detach"
                    && let Err(e) = windows::launch(Some(target))
                {
                    self.switch(&current_id)?;
                    return Err(e);
                }
                self.watches.retain(|(d, _), _| d != target);
                self.locks.remove(target);
                self.parked.remove(target).context("Project is not open.")?;
                return Ok(self.pack.as_ref().unwrap().overview());
            }
            "chooseEditor" => return self.editor.choose(mode),
            "open" => {
                let dir = self
                    .recent
                    .get(idx("idx"))
                    .context("Choose a recent pack.")?
                    .clone();
                self.open(dir)?;
                return Ok(self.pack.as_ref().unwrap().overview());
            }
            "pick" => {
                let dialog = FileDialog::new();
                let path = match mode {
                    "jar" => dialog.add_filter("Java game", &["jar"]).pick_file(),
                    "zip" => dialog.add_filter("Resource pack", &["zip"]).pick_file(),
                    "icon" => dialog.add_filter("PNG", &["png"]).pick_file(),
                    "folder" | "mods" | "location" => dialog.pick_folder(),
                    _ => bail!("Unknown picker"),
                };
                let Some(path) = path else { return Ok(V::Null) };
                match mode {
                    "jar" => {
                        self.versions.push(inspect(&path)?);
                    }
                    "mods" => self.mods.push(path.clone()),
                    "icon" => {
                        let img = decode(&fs::read(&path)?)?;
                        ensure!(img.width() == img.height(), "Choose a square PNG.");
                        self.icon = Some(path.clone());
                    }
                    "location" => self.location = Some(path.clone()),
                    _ => self.source = Some(path.clone()),
                }
                return Ok(json!({"path":path,"catalog":self.catalog()}));
            }
            "create" => {
                if field("kind") == "edit"
                    && let Some(src) = self.source.as_ref()
                    && let Some(id) = self.existing_tab(src)
                {
                    self.switch(&id)?;
                    return Ok(self.pack.as_ref().unwrap().overview());
                }
                ensure!(
                    !(v["current"] == true && self.pack.as_ref().is_some_and(|p| p.p.mod_source)),
                    "Open a resource pack to convert it."
                );
                self.progress.reset();
                let mut project = Project::new(
                    self.versions
                        .get(idx("version"))
                        .context("Select a Java version.")?
                        .clone(),
                    self.mods.get(idx("mods")).cloned(),
                );
                project.name = field("name").trim().into();
                project.description = field("desc").into();
                project.resolution = res;
                ensure!(
                    [16, 32, 64, 128, 256, 512].contains(&res),
                    "Choose a base resolution."
                );
                return self.create_folder(&v, project);
            }
            _ => {}
        }
        let pack = self.pack.as_mut().context("Start a project first.")?;
        if pack.p.mod_source {
            ensure!(
                matches!(
                    op,
                    "refresh"
                        | "model"
                        | "folder"
                        | "openEditor"
                        | "favorite"
                        | "done"
                        | "markDone"
                        | "undo"
                        | "resize"
                        | "replaceOriginal"
                ),
                "This action requires a resource pack."
            );
            if op == "openEditor" {
                pack.check_source(key)?;
            }
            if let Some(keys) = v["keys"].as_array() {
                for k in keys {
                    pack.check_source(k.as_str().unwrap_or(""))?;
                }
            }
        }
        if !matches!(op, "refresh" | "model") && pack.p.live.is_some() {
            location::check_location(&pack.dir, &pack.p)?;
        }
        match op {
            "renamePack" => {
                pack.rename_pack(field("name"))?;
                self.remember()?;
                return Ok(self.pack.as_ref().unwrap().overview());
            }
            "settings" => {
                ensure!(!field("name").trim().is_empty(), "Enter a pack name.");
                pack.update_description(field("desc"))?;
                pack.p.name = field("name").trim().into();
                pack.p.description = field("desc").into();
                pack.p.resolution = res;
                if v["icon"] == true {
                    atomic(
                        &pack.icon_path(),
                        &fs::read(self.icon.as_ref().context("Select icon")?)?,
                    )?;
                }
                pack.save()?;
                self.remember()?;
                return Ok(self.pack.as_ref().unwrap().overview());
            }
            // An external move can leave an unrelated folder under the old
            // name. Don't let background polling adopt its files or identity.
            "refresh" if location::check_location(&pack.dir, &pack.p).is_err() => {
                return Ok(json!([]));
            }
            "refresh" => return Ok(json!(pack.refresh()?)),
            "model" => return Ok(pack.models.get(key).cloned().unwrap_or(V::Null)),
            "folder" => {
                if key.is_empty() {
                    pack.save()?;
                    reveal(&std::path::absolute(
                        pack.p.live.as_ref().unwrap_or(&pack.dir),
                    )?)?
                } else {
                    reveal(&working_png(pack, key)?)?;
                }
            }
            "openEditor" => {
                let path = working_png(pack, key)?;
                pack.snapshot(key)?;
                self.editor.open(&path)?;
            }
            "saveArchive" => return pack.save_archive(),
            "export" => {
                let mut dialog = FileDialog::new()
                    .set_file_name(format!("{}.zip", title(&pack.p.name)))
                    .add_filter("Minecraft resource pack", &["zip"]);
                if let Some(mods) = &pack.p.mods
                    && let Some(parent) = mods.parent()
                {
                    let dest = parent.join("resourcepacks");
                    if dest.is_dir() {
                        dialog = dialog.set_directory(dest)
                    }
                }
                let Some(path) = dialog.save_file() else {
                    return Ok(V::Null);
                };
                ensure!(
                    path.extension()
                        .is_some_and(|x| x.eq_ignore_ascii_case("zip")),
                    "Save as a ZIP."
                );
                ensure!(
                    !path.starts_with(&pack.dir),
                    "Save the ZIP outside the project."
                );
                ensure!(
                    pack.p.archive.as_ref() != Some(&path),
                    "Use Save ZIP to update the original archive."
                );
                let count = pack.export(&path)?;
                return Ok(json!({"count":count,"path":path}));
            }
            "prepare" | "favorite" | "done" | "markDone" | "remove" | "prune" | "recover"
            | "undo" | "restore" | "resize" | "loadVanilla" | "loadMod" | "restoreSaved"
            | "prepareSource" | "reinclude" | "undoRemove" | "blankCanvas" | "replaceOriginal" => {
                let mut changed = vec![];
                let mut errors = vec![];
                for k in v["keys"]
                    .as_array()
                    .context("Select textures first.")?
                    .iter()
                    .filter_map(V::as_str)
                {
                    match pack.change(k, op, mode, res, None) {
                        Ok(()) => changed.push(pack.item(k)),
                        Err(e) => errors.push(format!("{k}: {e:#}")),
                    }
                }
                pack.save()?;
                self.remember()?;
                return Ok(json!({"changes":changed,"errors":errors}));
            }
            _ => bail!("Unknown operation"),
        }
        Ok(json!(true))
    }
    fn route(&mut self, request: Request<Vec<u8>>) -> Result<(&'static str, Vec<u8>)> {
        match request.uri().path() {
            "/" | "/index.html" => Ok((
                "text/html; charset=utf-8",
                include_bytes!("../ui/index.html").to_vec(),
            )),
            "/style.css" => Ok(("text/css", include_bytes!("../ui/style.css").to_vec())),
            "/categories.js" => Ok((
                "text/javascript",
                include_bytes!("../ui/categories.js").to_vec(),
            )),
            "/templates.js" => Ok((
                "text/javascript",
                include_bytes!("../ui/templates.js").to_vec(),
            )),
            "/game.js" => Ok(("text/javascript", include_bytes!("../ui/game.js").to_vec())),
            "/panel.js" => Ok(("text/javascript", include_bytes!("../ui/panel.js").to_vec())),
            "/app.js" => Ok(("text/javascript", include_bytes!("../ui/app.js").to_vec())),
            "/replacement" if request.method() == "POST" => {
                let (id, key) = request
                    .uri()
                    .query()
                    .and_then(|q| q.split_once('&'))
                    .context("Choose a texture.")?;
                let id = urlencoding::decode(id)?.into_owned();
                let (key, to) = key.split_once('&').unwrap_or((key, ""));
                let to = urlencoding::decode(to)?.into_owned();
                let key = urlencoding::decode(key)?.into_owned();
                Ok((
                    "application/json",
                    serde_json::to_vec(&if to.is_empty() {
                        self.inspect_png(&id, &key, request.into_body())?
                    } else {
                        self.inspect_for(&id, &key, request.into_body(), &to)?
                    })?,
                ))
            }
            "/api" if request.method() == "POST" => Ok(("application/json", {
                let v: V = serde_json::from_slice(request.body())?;
                let op = v["op"].as_str().unwrap_or("").to_string();
                let result = self.call(v)?;
                if !matches!(
                    op.as_str(),
                    "viewerData" | "viewerModel" | "catalog" | "model" | "checkUpdates"
                ) && (!matches!(op.as_str(), "refresh" | "syncTemplates")
                    || result.as_array().is_some_and(|a| !a.is_empty()))
                {
                    self.generation += 1;
                }
                serde_json::to_vec(&result)?
            })),
            "/img" | "/thumb" | "/reference" | "/original" => {
                let mut params = request.uri().query().unwrap_or("").split('&');
                let key = params.next().unwrap_or("");
                let pack = if let Some(id) = params.nth(1) {
                    let id = urlencoding::decode(id)?;
                    self.pack
                        .iter()
                        .chain(self.parked.values())
                        .find(|p| p.dir == Path::new(id.as_ref()))
                } else {
                    self.pack.as_ref()
                }
                .context("Project closed.")?;
                let key = urlencoding::decode(key)?;
                ensure!(pack.assets.contains_key(key.as_ref()), "Unknown texture.");
                let bytes = match request.uri().path() {
                    "/reference" => pack
                        .assets
                        .get(key.as_ref())
                        .context("Unknown reference.")?
                        .bytes
                        .clone(),
                    "/thumb" => pack.thumbnail(&key)?,
                    "/img" if pack.preview_scale(&key) > 1 => pack.assets[&*key].bytes.clone(),
                    other => pack.bytes(&key, other == "/original")?,
                };
                Ok(("image/png", bytes))
            }
            _ => bail!("Unknown request"),
        }
    }
}
type RequestSender = mpsc::Sender<(Request<Vec<u8>>, wry::RequestAsyncResponder)>;
enum UserEvent {
    Install(tempfile::TempPath, wry::RequestAsyncResponder),
    Panel(bool, String),
}
struct App {
    panel: Option<panel::Panel>,
    sender: Option<RequestSender>,
    progress: Arc<upscale::Progress>,
    context: Option<WebContext>,
    proxy: winit::event_loop::EventLoopProxy<UserEvent>,
    window: Option<Window>,
    view: Option<WebView>,
}
fn error(s: &str) {
    rfd::MessageDialog::new()
        .set_title("Packsmith")
        .set_description(s)
        .set_level(rfd::MessageLevel::Error)
        .show();
}
impl App {
    fn browser(&mut self, window: &Window, panel: bool) -> Result<WebView> {
        let tx = self.sender.as_ref().unwrap().clone();
        let progress = self.progress.clone();
        let proxy = self.proxy.clone();
        let view = WebViewBuilder::new_with_web_context(self.context.as_mut().unwrap())
            .with_asynchronous_custom_protocol("studio".into(), move |_, req, reply| {
                // Progress and cancel must stay responsive while the worker encodes PNGs.
                if req.uri().path() == "/progress" {
                    if req.method() == "POST" {
                        progress.cancel.store(true, Ordering::Relaxed);
                    }
                    reply.respond(
                        Response::builder()
                            .header("Content-Type", "application/json")
                            .header("Cache-Control", "no-store")
                            .body(progress.status().to_string().into_bytes())
                            .unwrap(),
                    );
                    return;
                }
                let _ = tx.send((req, reply));
            })
            .with_navigation_handler(|url| {
                url.starts_with("http://studio.localhost/")
                    || url.starts_with("studio://localhost/")
            })
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_background_color((17, 19, 23, 255))
            .with_ipc_handler(move |req| {
                let _ = proxy.send_event(UserEvent::Panel(panel, req.into_body()));
            })
            .with_url(if panel {
                "studio://localhost/?preview"
            } else {
                "studio://localhost/"
            })
            .build_as_child(window)?;
        Ok(view)
    }
    fn run(&mut self, event: &ActiveEventLoop) -> Result<()> {
        let root = std::env::current_exe()?.parent().unwrap().join("Packs");
        let img = image::load_from_memory_with_format(
            include_bytes!("../Packsmith.ico"),
            image::ImageFormat::Ico,
        )?
        .to_rgba8();
        let icon = Icon::from_rgba(img.clone().into_raw(), img.width(), img.height())?;
        let extra_window = std::env::args_os()
            .nth(1)
            .is_some_and(|arg| arg == "--new-window");
        let window = event.create_window(
            Window::default_attributes()
                .with_title(concat!(
                    "Packsmith ",
                    env!("CARGO_PKG_VERSION"),
                    " · Resource Pack Studio"
                ))
                .with_theme(Some(Theme::Dark))
                .with_inner_size(LogicalSize::new(1420, 900))
                .with_min_inner_size(LogicalSize::new(920, 620))
                .with_window_icon(Some(icon))
                .with_maximized(!extra_window),
        )?;
        let (tx, rx) = mpsc::channel::<(Request<Vec<u8>>, wry::RequestAsyncResponder)>();
        let progress = Arc::<upscale::Progress>::default();
        let worker_progress = progress.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let mut studio = Studio::new(root);
            studio.progress = worker_progress;
            studio.extra_window = extra_window;
            if extra_window {
                studio.detached = std::env::args_os().nth(2).map(PathBuf::from);
            }
            for (req, reply) in rx {
                let (status, mime, data) = match studio.route(req) {
                    Ok((m, b)) => (200, m, b),
                    Err(e) => (400, "text/plain", format!("{e:#}").into_bytes()),
                };
                if let Some(file) = studio.staged.take() {
                    let _ = proxy.send_event(UserEvent::Install(file, reply));
                    continue;
                }
                reply.respond(Response::builder().status(status).header("Content-Type",mime).header("Cache-Control","no-store")
                    .header("Content-Security-Policy","default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'")
                    .body(data).unwrap());
            }
        });
        self.context = Some(WebContext::new(Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
                .join("Packsmith/WebView"),
        )));
        self.sender = Some(tx);
        self.progress = progress;
        let view = self.browser(&window, false)?;
        self.window = Some(window);
        self.view = Some(view);
        Ok(())
    }
}
impl ApplicationHandler<UserEvent> for App {
    fn user_event(&mut self, event: &ActiveEventLoop, msg: UserEvent) {
        let (file, reply) = match msg {
            UserEvent::Panel(from_panel, body) => {
                if let Err(e) = self.message(event, from_panel, &body) {
                    error(&format!("{e:#}"))
                }
                return;
            }
            UserEvent::Install(file, reply) => (file, reply),
        };
        // Serialize replacement with window closing, after all downloads finish.
        match updates::restart(file) {
            Ok(()) => {
                reply.respond(Response::builder().body(b"true".to_vec()).unwrap());
                event.exit();
            }
            Err(e) => reply.respond(
                Response::builder()
                    .status(400)
                    .body(format!("{e:#}").into_bytes())
                    .unwrap(),
            ),
        }
    }
    fn resumed(&mut self, event: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.run(event)
        {
            error(&format!("{e:#}"));
            event.exit()
        }
    }
    fn window_event(&mut self, event: &ActiveEventLoop, id: WindowId, msg: WindowEvent) {
        if self.panel_event(id, &msg) {
            return;
        }
        match msg {
            WindowEvent::CloseRequested => event.exit(),
            WindowEvent::Resized(size) => {
                if let Some(view) = &self.view {
                    let _ = view.set_bounds(wry::Rect {
                        position: LogicalPosition::new(0, 0).into(),
                        size: size.into(),
                    });
                }
            }
            _ => {}
        }
    }
}
fn main() {
    if let Err(e) = EventLoop::<UserEvent>::with_user_event()
        .build()
        .and_then(|ev| {
            let mut app = App {
                panel: None,
                sender: None,
                progress: Arc::default(),
                context: None,
                proxy: ev.create_proxy(),
                window: None,
                view: None,
            };
            ev.run_app(&mut app)
        })
    {
        error(&e.to_string())
    }
}
