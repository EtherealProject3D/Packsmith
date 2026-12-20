//! Exercise the shipped HTML, scripts and protocol in an isolated WebView2 profile.
use super::*;
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use winit::platform::{pump_events::EventLoopExtPumpEvents, windows::EventLoopBuilderExtWindows};

#[test]
#[ignore = "Requires Windows WebView2 and a desktop session"]
#[allow(deprecated)] // Pump a bounded, hidden test window on the test thread.
fn webview_smoke() -> Result<()> {
    let temp = tempdir()?;
    let jar = temp.path().join("client.jar");
    let png = sample(16, 16)?;
    let keys: Vec<_> = (0..150)
        .flat_map(|i| {
            ["block", "item"]
                .map(|folder| format!("assets/minecraft/textures/{folder}/sample_{i}.png"))
        })
        .collect();
    let mut entries: Vec<_> = keys
        .iter()
        .map(|key| (key.as_str(), png.as_slice()))
        .collect();
    let panel = sample(256, 256)?;
    entries.push((
        "assets/minecraft/textures/gui/container/furnace.png",
        &panel,
    ));
    entries.push(("assets/minecraft/textures/block/iron_ore.png", &png));
    entries.push((STONE, &png));
    entries.push(("assets/minecraft/textures/item/iron_axe.png", &png));
    entries.push(("assets/minecraft/textures/item/iron_sword.png", &png));
    entries.push(("assets/minecraft/textures/block/glass.png", &png));
    entries.push((
        "version.json",
        br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
    ));
    archive(&jar, &entries)?;
    let root = temp.path().join("Private");
    let packs = temp.path().join("resourcepacks");
    let mut studio = Studio::new(root.clone());
    studio.versions = vec![inspect(&jar)?];
    let mods = temp.path().join("mods");
    fs::create_dir(&mods)?;
    let mod_jar = mods.join("sample.jar");
    archive(&mod_jar, &[
        (MOD, &png),
        ("assets/test_mod/models/item/combo.json", br#"{"textures":{"layer0":"minecraft:block/stone","layer1":"test_mod:item/apple","layer2":"test_mod:item/unknown"}}"#),
    ])?;
    let original = fs::read(&mod_jar)?;
    studio.mods = vec![mods.clone()];
    studio.location = Some(packs.clone());
    let resources = temp.path().join("TestMod/src/main/resources");
    atomic(&resources.join(MOD), &png)?;
    studio.open_mod(&resources)?;
    for name in ["Second", "First"] {
        studio.call(
            json!({"op":"create","kind":"blank","custom":true,"name":name,"version":0,"mods":0,"res":32}),
        )?;
    }
    drop(studio);
    let mut ev = EventLoop::<UserEvent>::with_user_event()
        .with_any_thread(true)
        .build()?;
    let window = ev.create_window(
        Window::default_attributes()
            .with_visible(false)
            .with_inner_size(LogicalSize::new(1200, 780)),
    )?;
    let mut context = WebContext::new(Some(temp.path().join("profile")));
    for (phase, width) in [1200, 1200, 2044, 920, 1366].into_iter().enumerate() {
        let mut app = Studio::new(root.clone());
        app.versions = vec![inspect(&jar)?];
        app.mods = vec![mods.clone()];
        let app = Mutex::new(app);
        let (tx, rx) = mpsc::channel();
        let on_error = "window.addEventListener('error',e=>window.ipc.postMessage(e.message+' line '+e.lineno))";
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_custom_protocol("studio".into(), move |_, req| {
                let script = req.uri().path() == "/app.js";
                let (status, mime, mut data) = match app.lock().unwrap().route(req) {
                    Ok((mime, data)) => (200, mime, data),
                    Err(e) => (400, "text/plain", e.to_string().into_bytes()),
                };
                if script {
                    data.extend_from_slice(format!("\nconst testPhase={phase};\n").as_bytes());
                    data.extend_from_slice(include_bytes!("webview.js"));
                }
                Response::builder()
                    .status(status)
                    .header("Content-Type", mime)
                    .header("Cache-Control", "no-store")
                    .body(data.into())
                    .unwrap()
            })
            .with_ipc_handler(move |message| {
                let _ = tx.send(message.into_body());
            })
            .with_initialization_script(on_error)
            .with_bounds(wry::Rect {
                position: LogicalPosition::new(0, 0).into(),
                size: LogicalSize::new(width, if width > 1600 { 1100 } else { 780 }).into(),
            })
            .with_url("studio://localhost/")
            .build_as_child(&window)?;
        let start = Instant::now();
        loop {
            ev.pump_events(Some(Duration::from_millis(20)), |_, _| {});
            if let Ok(result) = rx.try_recv() {
                if let Some(message) = result.strip_prefix("layout ") {
                    println!("{message}");
                    continue;
                }
                assert_eq!(result, "ok", "WebView phase {phase}");
                break;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(40),
                "WebView timed out (phase {phase})"
            );
        }
        drop(view);
    }
    linked_preview(&mut ev, &root, temp.path())?;
    assert_eq!(fs::read(&mod_jar)?, original);
    assert_eq!(fs::read(resources.join(MOD))?, png);
    assert_eq!(
        decode(&fs::read(
            packs.join("Renamed/assets/minecraft/textures/item/sample_1.png")
        )?)?
        .width(),
        32
    );
    assert_eq!(fs::read(packs.join("Renamed").join(MOD))?, png);
    assert!(!packs.join("Renamed").join(STONE).exists());
    let out = packs.join("Renamed/assets/minecraft/textures/item/sample_0.png");
    assert_eq!(decode(&fs::read(out)?)?.dimensions(), (32, 32));
    assert!(
        !packs
            .join("Second/assets")
            .join("minecraft/textures/item/sample_0.png")
            .exists()
    );
    Ok(())
}
#[allow(deprecated)]
fn linked_preview(ev: &mut EventLoop<UserEvent>, root: &Path, dir: &Path) -> Result<()> {
    let mut studio = Studio::new(root.into());
    let (tx, rx) = mpsc::channel::<(Request<Vec<u8>>, wry::RequestAsyncResponder)>();
    let mut host = App {
        proxy: ev.create_proxy(),
        window: None,
        view: None,
        panel: None,
        sender: Some(tx),
        progress: Arc::default(),
        context: Some(WebContext::new(Some(dir.join("viewer-profile")))),
    };
    let window = ev.create_window(
        Window::default_attributes()
            .with_visible(false)
            .with_inner_size(LogicalSize::new(1200, 780)),
    )?;
    std::thread::spawn(move || {
        for (req, reply) in rx {
            let script = req.uri().path() == "/app.js";
            let (status, mime, mut bytes) = match studio.route(req) {
                Ok((mime, b)) => (200, mime, b),
                Err(e) => (400, "text/plain", e.to_string().into_bytes()),
            };
            if script {
                bytes.extend_from_slice(include_bytes!("panel.js"));
            }
            reply.respond(
                Response::builder()
                    .status(status)
                    .header("Content-Type", mime)
                    .header("Cache-Control", "no-store")
                    .body(bytes)
                    .unwrap(),
            );
        }
    });
    host.view = Some(host.browser(&window, false)?);
    host.window = Some(window);
    let start = Instant::now();
    let mut finished = None;
    while finished.is_none() {
        ev.pump_events(Some(Duration::from_millis(16)), |event, el| {
            if let winit::event::Event::UserEvent(UserEvent::Panel(from, body)) = event {
                if let Some(result) = body.strip_prefix("result ") {
                    finished = Some(result.to_string());
                    return;
                }
                host.message(el, from, &body).unwrap();
            }
        });
        ensure!(
            start.elapsed() < Duration::from_secs(32),
            "Detached preview timed out"
        );
    }
    assert_eq!(finished.unwrap(), "ok");
    Ok(())
}
