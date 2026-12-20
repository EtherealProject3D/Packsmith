//! The preview is a second native window using the existing project's
//! worker, so a pinned view never needs to open a second editable project.
use crate::{App, Studio, location, pack::atomic};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value as V, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use winit::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Theme, Window, WindowId},
};
use wry::WebView;

impl Studio {
    pub fn viewer_data(&mut self, v: &V) -> Result<V> {
        let dir = Path::new(v["project"].as_str().context("Choose a project.")?);
        let parked = self.parked.contains_key(dir);
        let Some(p) = self
            .pack
            .iter_mut()
            .chain(self.parked.values_mut())
            .find(|p| p.dir == dir)
        else {
            return Ok(json!({"closed":true}));
        };
        if v["op"] == "viewerModel" {
            return Ok(p
                .models
                .get(v["key"].as_str().unwrap_or(""))
                .cloned()
                .unwrap_or(V::Null));
        }
        if parked && location::check_location(&p.dir, &p.p).is_ok() && !p.refresh()?.is_empty() {
            self.generation += 1;
        }
        if v["generation"] == self.generation {
            return Ok(V::Null);
        }
        let items:Vec<_>=p.assets.iter().map(|(k,a)|{
   let included=p.p.states.get(k).is_some_and(|s|s.included);
   json!({"k":k,"rev":a.stamp,"library":!a.bytes.is_empty(),"included":included,"animated":a.animated,"stockAnimated":a.stock_animated,"scale":p.preview_scale(k),"canVanilla":!included&&!a.bytes.is_empty()})
  }).collect();
        Ok(
            json!({"generation":self.generation,"id":p.dir,"name":p.p.name,"modSource":p.p.mod_source,"items":items}),
        )
    }
}
#[derive(Serialize, Deserialize)]
struct Placement {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    maximized: bool,
}
fn settings() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Packsmith/preview.json")
}
impl Placement {
    fn load(event: &ActiveEventLoop) -> Option<Self> {
        let p: Self = serde_json::from_slice(&fs::read(settings()).ok()?).ok()?;
        if !(320..=20000).contains(&p.w) || !(280..=12000).contains(&p.h) {
            return None;
        }
        event
            .available_monitors()
            .any(|m| {
                let (a, s) = (m.position(), m.size());
                p.x >= a.x - 20
                    && p.y >= a.y - 20
                    && p.x < a.x + s.width as i32 - 100
                    && p.y < a.y + s.height as i32 - 60
            })
            .then_some(p)
    }
}
pub struct Panel {
    view: WebView,
    window: Window,
    normal: Option<Placement>,
}
impl Panel {
    fn capture(&mut self) {
        if self.window.fullscreen().is_some() || self.window.is_minimized() == Some(true) {
            return;
        }
        let maximized = self.window.is_maximized();
        if maximized {
            if let Some(p) = &mut self.normal {
                p.maximized = true
            }
        } else if let Ok(pos) = self.window.outer_position() {
            let size = self.window.inner_size();
            self.normal = Some(Placement {
                x: pos.x,
                y: pos.y,
                w: size.width,
                h: size.height,
                maximized,
            });
        }
    }
    fn save(&mut self) {
        if cfg!(test) {
            return;
        }
        self.capture();
        if let Some(p) = &self.normal {
            let _ = atomic(&settings(), &serde_json::to_vec(p).unwrap());
        }
    }
}
impl App {
    fn dock(&mut self) {
        if let Some(mut panel) = self.panel.take() {
            panel.save();
        }
        if let Some(v) = &self.view {
            let _ = v.evaluate_script("window.panelDocked()");
        }
    }
    pub fn message(&mut self, event: &ActiveEventLoop, from_panel: bool, body: &str) -> Result<()> {
        let msg: V = serde_json::from_str(body)?;
        match (from_panel, msg["type"].as_str()) {
            (false, Some("pop")) => {
                if let Some(p) = &self.panel {
                    p.window.focus_window();
                    return Ok(());
                }
                let placement = if cfg!(test) {
                    None
                } else {
                    Placement::load(event)
                };
                let mut attr = Window::default_attributes()
                    .with_visible(!cfg!(test))
                    .with_theme(Some(Theme::Dark))
                    .with_title("Packsmith · Preview")
                    .with_inner_size(LogicalSize::new(820, 720))
                    .with_min_inner_size(LogicalSize::new(390, 350));
                if let Some(p) = &placement {
                    attr = attr
                        .with_position(PhysicalPosition::new(p.x, p.y))
                        .with_inner_size(PhysicalSize::new(p.w, p.h))
                        .with_maximized(p.maximized);
                }
                let window = event.create_window(attr)?;
                let view = self.browser(&window, true)?;
                self.panel = Some(Panel {
                    view,
                    window,
                    normal: placement,
                });
            }
            (_, Some("fullscreen")) => {
                let window = if from_panel {
                    self.panel.as_ref().map(|p| &p.window)
                } else {
                    self.window.as_ref()
                };
                if let Some(w) = window {
                    w.set_fullscreen(
                        (msg["enabled"] == true)
                            .then(|| winit::window::Fullscreen::Borderless(w.current_monitor())),
                    );
                }
            }
            (_, Some("dock")) => self.dock(),
            (true, Some("ready")) => {
                if let Some(main) = &self.view {
                    main.evaluate_script("window.panelReady()")?;
                }
            }
            (false, Some("selection")) => {
                if let Some(panel) = &self.panel {
                    panel
                        .view
                        .evaluate_script(&format!("window.receiveSelection({msg})"))?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn panel_event(&mut self, id: WindowId, msg: &WindowEvent) -> bool {
        let Some(p) = self.panel.as_mut() else {
            return false;
        };
        if p.window.id() != id {
            if matches!(msg, WindowEvent::CloseRequested) {
                p.save()
            }
            return false;
        }
        match msg {
            WindowEvent::CloseRequested => self.dock(),
            WindowEvent::Moved(_) => p.capture(),
            WindowEvent::Resized(size) => {
                let _ = p.view.set_bounds(wry::Rect {
                    position: PhysicalPosition::new(0, 0).into(),
                    size: (*size).into(),
                });
                p.capture();
            }
            _ => {}
        }
        true
    }
}
