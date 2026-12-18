use super::*;
use image::{GenericImageView, ImageFormat};
use std::io::{Read, Write};
use tempfile::tempdir;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const STONE: &str = "assets/minecraft/textures/block/stone.png";
const MOD: &str = "assets/test_mod/textures/item/apple.png";
const SIDE: &str = "assets/test_mod/textures/item/apple.png.mcmeta";
const MODEL: &str = "assets/minecraft/models/block/stone.json";
fn sample(w: u32, h: u32) -> Result<Vec<u8>> {
    let mut c = std::io::Cursor::new(vec![]);
    let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 100, 255]));
    img.write_to(&mut c, ImageFormat::Png)?;
    Ok(c.into_inner())
}
fn archive(path: &Path, files: &[(&str, &[u8])]) -> Result<()> {
    let mut w = ZipWriter::new(fs::File::create(path)?);
    for (name, data) in files {
        w.start_file(*name, SimpleFileOptions::default())?;
        w.write_all(data)?;
    }
    w.finish()?;
    Ok(())
}
fn client(dir: &Path) -> Result<Version> {
    let path = dir.join("client.jar");
    archive(
        &path,
        &[
            (
                "version.json",
                br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &sample(16, 16)?),
            (MODEL, b"{}"),
        ],
    )?;
    inspect(&path)
}
#[test]
fn explorer_and_editor_resolve_only_the_working_png() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path().join("My Pack, 64× (test)");
    let mut p = Pack::load(dir.clone(), Project::new(client(tmp.path())?, None), true)?;
    ensure!(working_png(&p, STONE).is_err());
    p.change(STONE, "prepare", "pixel", 64, None)?;
    let resolved = working_png(&p, STONE)?;
    assert_eq!(
        resolved,
        dir.join(r"Work\assets\minecraft\textures\block\stone.png")
    );
    assert!(!resolved.to_string_lossy().contains('/'));
    assert_eq!(decode(&fs::read(resolved)?)?.width(), 64);
    assert!(working_png(&p, "../Source/stone.png").is_err());
    assert!(working_png(&p, MOD).is_err());
    Ok(())
}

#[test]
fn default_editor_persists_outside_the_pack() -> Result<()> {
    let tmp = tempdir()?;
    let settings = tmp.path().join("Packsmith/editor.json");
    let fake = tmp.path().join("Test Image Editor.exe");
    fs::write(&fake, [])?;
    let mut editor = Editor::load(settings.clone());
    editor.save(Some(fake.clone()))?;
    assert_eq!(Editor::load(settings.clone()).info()["path"], json!(fake));
    assert!(editor.save(Some(settings.clone())).is_err());
    assert_eq!(Editor::load(settings.clone()).info()["path"], json!(fake));
    editor.save(None)?;
    assert_eq!(Editor::load(settings).info()["label"], "Windows default");
    Ok(())
}
#[test]
fn native_pipeline() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    let v = client(dir)?;
    let mods = dir.join("mods");
    fs::create_dir(&mods)?;
    archive(
        &mods.join("mod.jar"),
        &[(MOD, &sample(16, 32)?), (SIDE, br#"{"animation":{}}"#)],
    )?;
    let mut studio = Studio::new(dir.join("Packs"));
    studio.versions = vec![v];
    studio.mods = vec![mods];
    let ui = studio.call(json!({"op":"create","kind":"blank","profile":0,"name":"Sample","version":0,"mods":0,"res":64}))?;
    assert_eq!(ui["items"].as_array().unwrap().len(), 2);
    let changes =
        studio.call(json!({"op":"prepare","keys":[STONE,MOD],"res":512,"mode":"pixel"}))?;
    assert_eq!(changes["errors"], json!([]));
    let p = studio.pack.as_ref().unwrap();
    assert_eq!(decode(&p.bytes(STONE, false)?)?.dimensions(), (512, 512));
    assert_eq!(decode(&p.bytes(MOD, false)?)?.dimensions(), (512, 1024));
    let copy = p.work(STONE);
    let old = fs::read(&copy)?;
    std::thread::sleep(std::time::Duration::from_millis(15));
    atomic(&copy, &sample(32, 32)?)?;
    assert_eq!(studio.call(json!({"op":"refresh"}))?[0]["modified"], true);
    studio.call(json!({"op":"open","idx":0}))?;
    let p = studio.pack.as_mut().unwrap();
    p.change(STONE, "prepare", "blank", 16, None)?;
    assert_eq!(decode(&fs::read(&copy)?)?.width(), 32);
    p.change(STONE, "undo", "", 16, None)?;
    assert_eq!(fs::read(&copy)?, old);
    p.change(STONE, "remove", "", 16, None)?;
    let path = dir.join("out.zip");
    assert_eq!(p.export(&path)?, 1);
    let mut z = ZipArchive::new(fs::File::open(&path)?)?;
    assert_eq!(z.len(), 3);
    assert!(z.by_name(STONE).is_err());
    assert!(z.by_name(SIDE).is_ok());
    let meta: V = serde_json::from_reader(z.by_name("pack.mcmeta")?)?;
    assert_eq!(meta["pack"]["min_format"], json!([97, 1]));
    assert!(meta["pack"]["pack_format"].is_null());
    drop(z);
    let good = fs::read(&path)?;
    atomic(&p.work(MOD), b"bad")?;
    assert!(p.export(&path).is_err());
    assert_eq!(fs::read(&path)?, good);
    Ok(())
}
#[test]
fn imports_from_zip_and_folder() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    let v = client(dir)?;
    let src = dir.join("example.zip");
    let original = sample(128, 128)?;
    archive(
        &src,
        &[
            (
                "wrapper/pack.mcmeta",
                br#"{"pack":{"description":"Hi","pack_format":55}}"#,
            ),
            (&format!("wrapper/{STONE}"), &original),
            (&format!("wrapper/{MODEL}"), b"{}"),
            ("wrapper/credits.txt", b"Author"),
        ],
    )?;
    let extracted = dir.join("old");
    fs::create_dir(&extracted)?;
    import(&src, &extracted)?;
    let mut studio = Studio::new(dir.join("Packs"));
    studio.versions = vec![v];
    for source in [src, extracted] {
        studio.source = Some(source);
        let name = if studio.source.as_ref().unwrap().is_dir() {
            "From Folder"
        } else {
            "From ZIP"
        };
        studio.location = Some(dir.join("resourcepacks"));
        studio.call(
            json!({"op":"create","name":name,"version":0,"kind":"copy","custom":true,"res":64}),
        )?;
        let p = studio.pack.as_mut().unwrap();
        assert_eq!(
            p.work(STONE),
            dir.join("resourcepacks").join(name).join(STONE)
        );
        assert_eq!(p.bytes(STONE, true)?, original);
        p.change(STONE, "prepare", "pixel", 64, None)?;
        assert_eq!(decode(&p.bytes(STONE, false)?)?.width(), 128);
        p.change(STONE, "resize", "pixel", 64, None)?;
        assert_eq!(decode(&p.bytes(STONE, false)?)?.width(), 64);
        assert_eq!(p.bytes(STONE, true)?, original);
        p.change(STONE, "resize", "smooth", 32, None)?;
        assert_eq!(decode(&p.bytes(STONE, false)?)?.width(), 32);
        let path = dir.join("out.zip");
        p.export(&path)?;
        let mut z = ZipArchive::new(fs::File::open(path)?)?;
        let mut text = String::new();
        z.by_name("credits.txt")?.read_to_string(&mut text)?;
        assert_eq!(text, "Author");
        assert!(z.by_name(MODEL).is_ok());
        assert_eq!(z.len(), 4);
        if studio.source.as_ref().unwrap().is_dir() {
            assert_eq!(
                fs::read(studio.source.as_ref().unwrap().join(STONE))?,
                original
            );
        }
    }
    Ok(())
}
#[test]
fn blank_requires_resolution_and_writes_transparent_files() -> Result<()> {
    let tmp = tempdir()?;
    let mut studio = Studio::new(tmp.path().join("Packs"));
    studio.versions = vec![client(tmp.path())?];
    let profile = tmp.path().join("Example profile");
    studio.mods = vec![profile.join("mods")];
    let mut request =
        json!({"op":"create","kind":"blank","name":"My pack","profile":0,"version":0});
    assert!(studio.call(request.clone()).is_err());
    request["res"] = json!(128);
    let ui = studio.call(request.clone())?;
    let root = profile.join("resourcepacks").join("My pack");
    assert_eq!(ui["folder"], json!(root));
    assert_eq!(ui["blank"], true);
    assert_eq!(metadata(&root)?["pack"]["min_format"], json!([97, 1]));
    assert!(!root.join(STONE).exists());
    assert!(studio.call(request).is_err());
    studio.call(json!({"op":"prepare","mode":"blank","res":128,"keys":[STONE]}))?;
    let png = decode(&fs::read(root.join(STONE))?)?;
    assert_eq!(png.dimensions(), (128, 128));
    assert!(png.to_rgba8().pixels().all(|p| p[3] == 0));
    studio.call(json!({"op":"open","idx":0}))?;
    let pack = studio.pack.as_ref().unwrap();
    assert_eq!(working_png(pack, STONE)?, root.join(STONE));
    assert!(pack.p.blank);
    assert!(!root.join("project.json").exists());
    Ok(())
}
#[test]
fn vanilla_copies_every_texture_without_mods() -> Result<()> {
    let tmp = tempdir()?;
    let base = tmp.path();
    let jar = base.join("example.jar");
    let hud = "assets/minecraft/textures/gui/sprites/hud/icon.png";
    let png = sample(9, 9)?;
    archive(
        &jar,
        &[
            (
                "version.json",
                br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &sample(16, 16)?),
            (hud, &png),
            (&format!("{hud}.mcmeta"), b"{}"),
            (MODEL, b"{}"),
        ],
    )?;
    let mods = base.join("mods");
    fs::create_dir(&mods)?;
    archive(&mods.join("mod.jar"), &[(MOD, &png)])?;
    let mut studio = Studio::new(base.join("Packs"));
    studio.versions = vec![inspect(&jar)?];
    studio.mods = vec![mods];
    studio.call(json!({"op":"create","kind":"vanilla","name":"Originals","profile":0,"mods":0,"version":0,"res":16}))?;
    let root = base.join("resourcepacks/Originals");
    assert_eq!(fs::read(root.join(hud))?, png);
    assert_eq!(fs::read(root.join(format!("{hud}.mcmeta")))?, b"{}");
    assert!(root.join(STONE).exists());
    assert!(!root.join(MOD).exists());
    assert!(!root.join(MODEL).exists());
    studio.call(json!({"op":"open","idx":0}))?;
    assert_eq!(studio.pack.as_ref().unwrap().p.states.len(), 2);
    studio.call(json!({"op":"remove","keys":[hud]}))?;
    assert!(!root.join(hud).exists());
    studio.call(json!({"op":"open","idx":0}))?;
    studio.call(json!({"op":"prepare","keys":[hud]}))?;
    assert_eq!(fs::read(root.join(hud))?, png);
    assert!(root.join(format!("{hud}.mcmeta")).is_file());
    Ok(())
}
#[test]
fn editing_imported_folder_or_archive() -> Result<()> {
    let tmp = tempdir()?;
    let base = tmp.path();
    let zip = base.join("original.zip");
    let folder = base.join("original");
    let original = sample(32, 32)?;
    let meta = br#"{"pack":{"pack_format":55,"description":{"text":"Original"}},"language":{}}"#;
    archive(
        &zip,
        &[
            ("pack.mcmeta", meta),
            (STONE, &original),
            ("readme.txt", b"test"),
        ],
    )?;
    let initial = fs::read(&zip)?;
    fs::create_dir(&folder)?;
    import(&zip, &folder)?;
    let mut studio = Studio::new(base.join("Packs"));
    studio.versions = vec![client(base)?];
    for src in [&folder, &zip] {
        studio.source = Some(src.to_path_buf());
        studio.call(json!({"op":"create","kind":"edit","version":0,"res":16}))?;
        let pack = studio.pack.as_mut().unwrap();
        assert_eq!(fs::read(pack.work("pack.mcmeta"))?, meta);
        assert_eq!(fs::read(pack.work(STONE))?, original);
        pack.change(STONE, "resize", "pixel", 64, None)?;
        assert_eq!(pack.bytes(STONE, true)?, original);
        if src.is_dir() {
            assert_eq!(pack.work(STONE), folder.join(STONE));
            assert_eq!(decode(&fs::read(folder.join(STONE))?)?.width(), 64);
            assert_eq!(files(&folder)?.len(), 3);
        } else {
            assert_eq!(fs::read(&zip)?, initial);
            pack.save_archive()?;
            assert_eq!(fs::read(pack.dir.join("Original.zip"))?, initial);
            let mut z = ZipArchive::new(fs::File::open(&zip)?)?;
            let mut data = vec![];
            z.by_name(STONE)?.read_to_end(&mut data)?;
            assert_eq!(decode(&data)?.width(), 64);
            assert!(z.by_name("readme.txt").is_ok());
            assert_eq!(z.len(), 3);
        }
    }
    Ok(())
}
#[test]
fn partial_pack_cleanup_is_reversible_across_restarts() -> Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    let src = root.join("input.zip");
    let glass = "assets/minecraft/textures/block/glass.png";
    let original = sample(32, 64)?;
    let edited = sample(64, 128)?;
    let animation = br#"{"animation":{"frametime":2}}"#;
    archive(
        &src,
        &[
            (
                "pack.mcmeta",
                br#"{"pack":{"description":"test","pack_format":55}}"#,
            ),
            (glass, &sample(32, 32)?),
            (MOD, &original),
            (SIDE, animation),
            (MODEL, b"{}"),
            ("credits.txt", b"Artist"),
        ],
    )?;
    let input = fs::read(&src)?;
    let mut studio = Studio::new(root.join("Private"));
    studio.versions = vec![client(root)?];
    studio.location = Some(root.join("resourcepacks"));
    studio.source = Some(src.clone());
    studio.call(json!({"op":"create","kind":"copy","version":0,"name":"Partial","custom":true}))?;
    let pack = studio.pack.as_mut().unwrap();
    let project = pack.dir.clone();
    let live = pack.p.live.clone().unwrap();
    assert_eq!(pack.item(STONE)["included"], false);
    assert_eq!(decode(&pack.bytes(STONE, false)?)?.width(), 16);
    assert!(!live.join(STONE).exists());
    pack.change(MOD, "replace", "", 16, Some(&edited))?;
    for _ in 0..2 {
        let result = studio.call(json!({"op":"markDone","keys":[glass]}))?;
        assert_eq!(result["changes"][0]["done"], true);
    }
    let result = studio.call(json!({"op":"prune","keys":[glass,MOD,STONE]}))?;
    assert_eq!(result["errors"].as_array().unwrap().len(), 2);
    assert_eq!(result["changes"][0]["pruned"], true);
    assert!(live.join(glass).is_file());
    assert!(!live.join(MOD).exists() && !live.join(SIDE).exists());
    let output = root.join("partial.zip");
    assert_eq!(studio.pack.as_ref().unwrap().export(&output)?, 1);
    let mut zip = ZipArchive::new(fs::File::open(output)?)?;
    for path in [glass, MODEL, "credits.txt", "pack.mcmeta"] {
        assert!(zip.by_name(path).is_ok());
    }
    for path in [STONE, MOD, SIDE] {
        assert!(zip.by_name(path).is_err());
    }
    drop(studio);
    let mut studio = Studio::new(root.join("Private"));
    studio.open(project)?;
    let pack = studio.pack.as_mut().unwrap();
    assert_eq!(pack.item(glass)["done"], true);
    assert_eq!(pack.item(MOD)["pruned"], true);
    assert_eq!(pack.item(MOD)["animated"], true);
    assert_eq!(pack.bytes(MOD, false)?, edited);
    assert_eq!(pack.bytes(MOD, true)?, original);
    let result = studio.call(json!({"op":"recover","keys":[MOD]}))?;
    assert_eq!(result["changes"][0]["modified"], true);
    assert_eq!(result["changes"][0]["pruned"], false);
    assert_eq!(fs::read(live.join(MOD))?, edited);
    assert_eq!(fs::read(live.join(SIDE))?, animation);
    assert_eq!(fs::read(src)?, input);
    Ok(())
}

#[test]
fn vanilla_placeholder_uses_client_pixels_and_metadata_and_preserves_saved_edits() -> Result<()> {
    let temp = tempdir()?;
    let jar = temp.path().join("client.jar");
    let side = format!("{STONE}.mcmeta");
    let native = sample(16, 32)?;
    archive(
        &jar,
        &[
            (
                "version.json",
                br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &native),
            (
                &side,
                br#"{"animation":{"width":16,"height":16,"frametime":2}}"#,
            ),
        ],
    )?;
    let source = temp.path().join("input.zip");
    let imported = sample(8, 8)?;
    let edited = sample(12, 12)?;
    let custom = br#"{"texture":{"blur":true}}"#;
    archive(
        &source,
        &[
            (
                "pack.mcmeta",
                br#"{"pack":{"description":"partial","pack_format":55}}"#,
            ),
            (STONE, &imported),
            (&side, custom),
            (MOD, &imported),
        ],
    )?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.versions = vec![inspect(&jar)?];
    studio.location = Some(temp.path().join("live"));
    studio.source = Some(source);
    studio.call(
        json!({"op":"create","kind":"copy","version":0,"res":64,"name":"Saved","custom":true}),
    )?;
    let p = studio.pack.as_mut().unwrap();
    let project = p.dir.clone();
    assert_eq!(p.item(STONE)["canVanilla"], false);
    p.change(STONE, "replace", "", 16, Some(&edited))?;
    p.change(STONE, "prune", "", 16, None)?;
    p.change(MOD, "remove", "", 16, None)?;
    assert_eq!(p.item(STONE)["canVanilla"], true);
    assert_eq!(p.item(MOD)["canVanilla"], false);
    assert!(p.change(MOD, "loadVanilla", "", 16, None).is_err());
    let result = studio.call(json!({"op":"loadVanilla","keys":[STONE],"mode":"blank","res":16}))?;
    assert_eq!(result["errors"], json!([]));
    let item = &result["changes"][0];
    assert_eq!(item["beforeSource"], true);
    assert_eq!(item["scale"], 4);
    assert_eq!(item["included"], true);
    assert_eq!(item["done"], false);
    assert_eq!(item["pruned"], false);
    assert_eq!(item["animated"], true);
    let p = studio.pack.as_mut().unwrap();
    let output = decode(&fs::read(p.work(STONE))?)?;
    assert_eq!(output.dimensions(), (64, 128));
    assert_eq!(output.get_pixel(19, 127), decode(&native)?.get_pixel(4, 31));
    let meta: V = serde_json::from_slice(&fs::read(p.work(&side))?)?;
    assert_eq!(meta["animation"]["width"], 64);
    assert_eq!(meta["animation"]["height"], 64);
    assert_eq!(meta["animation"]["frametime"], 2);
    assert!(p.change(STONE, "loadVanilla", "", 16, None).is_err());
    assert_eq!(p.thumbnail(STONE)?, native);
    drop(studio);
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.open(project)?;
    let p = studio.pack.as_mut().unwrap();
    assert_eq!(p.item(STONE)["beforeSource"], true);
    assert_eq!(p.bytes(STONE, true)?, native);
    p.change(STONE, "restoreSaved", "", 16, None)?;
    assert_eq!(fs::read(p.work(STONE))?, edited);
    assert_eq!(p.bytes(STONE, true)?, imported);
    assert_eq!(fs::read(p.work(&side))?, custom);
    assert_eq!(p.item(STONE)["animated"], false);
    assert_eq!(p.item(STONE)["beforeSource"], false);
    Ok(())
}

#[test]
fn load_vanilla_into_blank_pack_skips_conflicts_and_mod_textures() -> Result<()> {
    let temp = tempdir()?;
    let mods = temp.path().join("mods");
    fs::create_dir(&mods)?;
    let custom = "assets/minecraft/textures/block/new_mod.png";
    archive(&mods.join("mod.jar"), &[(custom, &sample(16, 16)?)])?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.versions = vec![client(temp.path())?];
    studio.mods = vec![mods];
    studio.call(json!({"op":"create","kind":"blank","version":0,"profile":0,"mods":0,"name":"Blank","res":16}))?;
    let p = studio.pack.as_mut().unwrap();
    assert_eq!(p.item(custom)["canVanilla"], false);
    assert!(p.change(custom, "loadVanilla", "", 16, None).is_err());
    assert_eq!(p.item(custom)["canMod"], true);
    p.change(custom, "loadMod", "", 16, None)?;
    assert_eq!(fs::read(p.work(custom))?, sample(16, 16)?);
    assert!(p.change(STONE, "loadMod", "", 16, None).is_err());
    let file = p.work(STONE);
    let side = p.work(&format!("{STONE}.mcmeta"));
    atomic(&side, b"{}")?;
    assert!(p.change(STONE, "loadVanilla", "", 16, None).is_err());
    assert_eq!(fs::read(&side)?, b"{}");
    assert!(!file.exists());
    fs::remove_file(side)?;
    let external = sample(5, 5)?;
    atomic(&file, &external)?;
    assert!(p.change(STONE, "loadVanilla", "", 16, None).is_err());
    assert_eq!(fs::read(&file)?, external);
    fs::remove_file(&file)?;
    p.change(STONE, "loadVanilla", "blank", 512, None)?;
    assert_eq!(fs::read(file)?, sample(16, 16)?);
    assert_eq!(p.item(STONE)["beforeSource"], false);
    assert_eq!(p.item(STONE)["canVanilla"], false);
    Ok(())
}

#[test]
fn cleanup_does_not_overwrite_external_files_or_restore_manual_exclusions() -> Result<()> {
    let temp = tempdir()?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.versions = vec![client(temp.path())?];
    studio.location = Some(temp.path().join("resourcepacks"));
    studio.call(
        json!({"op":"create","kind":"vanilla","version":0,"name":"Fresh","custom":true,"res":64}),
    )?;
    let p = studio.pack.as_mut().unwrap();
    p.change(STONE, "remove", "", 16, None)?;
    assert!(p.change(STONE, "recover", "", 16, None).is_err());
    p.change(STONE, "prepare", "", 16, None)?;
    p.change(STONE, "prune", "", 16, None)?;
    assert_eq!(p.item(STONE)["scale"], 4);
    let file = p.work(STONE);
    let external = sample(12, 12)?;
    fs::write(&file, &external)?;
    assert!(p.change(STONE, "recover", "", 16, None).is_err());
    assert_eq!(fs::read(&file)?, external);
    p.refresh()?;
    assert_eq!(p.item(STONE)["included"], true);
    assert_eq!(p.item(STONE)["pruned"], false);
    std::thread::sleep(std::time::Duration::from_millis(20));
    atomic(&file, &sample(8, 8)?)?;
    assert!(p.change(STONE, "prune", "", 16, None).is_err());
    assert!(file.is_file());
    Ok(())
}

#[test]
fn open_directly_reuses_folder_and_zip_work_without_rewriting_originals() -> Result<()> {
    let tmp = tempdir()?;
    let base = tmp.path();
    let root = base.join("Private");
    let jar = client(base)?;
    let zip = base.join("Direct.zip");
    let folder = base.join("Direct");
    let meta = br#"{"pack":{"description":"hello","min_format":[97,1],"max_format":[97,1]}}"#;
    let png = sample(32, 32)?;
    archive(
        &zip,
        &[
            ("folder/pack.mcmeta", meta),
            (&format!("folder/{STONE}"), &png),
        ],
    )?;
    let original = fs::read(&zip)?;
    fs::create_dir(&folder)?;
    import(&zip, &folder)?;
    let mut studio = Studio::new(root.clone());
    studio.versions = vec![jar];
    studio.source = Some(folder.clone());
    assert_eq!(studio.call(json!({"op":"openPack"}))?["unfamiliar"], true);
    assert!(studio.pack.is_none());
    let direct = studio.call(json!({"op":"openPack","confirmed":true}))?;
    assert_eq!(direct["folder"], json!(folder));
    assert_eq!(studio.call(json!({"op":"openPack"}))?["id"], direct["id"]);
    assert_eq!(fs::read(folder.join("pack.mcmeta"))?, meta);
    assert_eq!(fs::read(folder.join(STONE))?, png);
    assert_eq!(files(&folder)?.len(), 2);
    studio.source = Some(zip.clone());
    assert_eq!(studio.call(json!({"op":"openPack"}))?["zip"], true);
    let z = studio.call(json!({"op":"openPack","confirmed":true}))?;
    let replacement = sample(20, 20)?;
    studio
        .pack
        .as_mut()
        .unwrap()
        .change(STONE, "replace", "", 16, Some(&replacement))?;
    studio.pack.as_ref().unwrap().save()?;
    assert_eq!(studio.parked.len(), 1);
    drop(studio);
    let mut again = Studio::new(root);
    again.source = Some(zip.clone());
    let reopened = again.call(json!({"op":"openPack"}))?;
    assert_eq!(reopened["id"], z["id"]);
    assert_eq!(
        again.pack.as_ref().unwrap().bytes(STONE, false)?,
        replacement
    );
    assert_eq!(fs::read(zip)?, original);
    Ok(())
}

#[test]
fn copy_between_tabs_preserves_source_handles_conflicts_and_undo() -> Result<()> {
    let tmp = tempdir()?;
    let mut studio = Studio::new(tmp.path().join("Private"));
    studio.location = Some(tmp.path().join("live"));
    studio.versions = vec![client(tmp.path())?];
    let mut tabs = vec![];
    for name in ["A", "B", "C"] {
        let r = studio.call(
            json!({"op":"create","name":name,"kind":"blank","version":0,"res":16,"custom":true}),
        )?;
        tabs.push(r["id"].clone());
        if name == "A" {
            studio.call(json!({"op":"prepare","keys":[STONE],"mode":"pixel","res":64}))?;
            studio.call(json!({"op":"done","keys":[STONE]}))?;
        }
    }
    let p = studio.pack.as_mut().unwrap();
    let png = sample(32, 64)?;
    let side = format!("{STONE}.mcmeta");
    let anim = br#"{"animation":{"frametime":3}}"#;
    p.change(STONE, "replace", "", 16, Some(&png))?;
    atomic(&p.work(&side), anim)?;
    let mut plans = studio.call(json!({"op":"transferTargets","key":STONE}))?;
    assert_eq!(plans[0]["check"]["done"], true);
    assert_eq!(plans[1]["check"]["conflict"], false);
    let send = |plans: &V| json!({"op":"transfer","key":STONE,"targets":plans,"project":tabs[2]});
    assert!(studio.call(send(&plans)).is_err());
    assert!(!tmp.path().join("live/B").join(STONE).exists());
    plans[0]["replace"] = json!(true);
    let file = studio.pack.as_ref().unwrap().work(STONE);
    let moved = tmp.path().join("moved.png");
    fs::rename(&file, &moved)?;
    assert!(
        studio
            .call(send(&plans))
            .unwrap_err()
            .to_string()
            .contains("Source PNG disappeared")
    );
    assert!(!tmp.path().join("live/B").join(STONE).exists());
    fs::rename(&moved, &file)?;
    let r = studio.call(send(&plans))?;
    assert_eq!(r["errors"], json!([]));
    assert_eq!(r["copied"], json!(["A", "B"]));
    assert_eq!(studio.pack.as_ref().unwrap().bytes(STONE, false)?, png);
    assert!(studio.call(send(&plans)).is_err());
    for id in &tabs[..2] {
        studio.call(json!({"op":"switchTab","to":id}))?;
        let p = studio.pack.as_ref().unwrap();
        assert_eq!(p.bytes(STONE, false)?, png);
        assert_eq!(fs::read(p.work(&side))?, anim);
        assert_eq!(p.item(STONE)["done"], false);
        assert_eq!(p.item(STONE)["animated"], true);
    }
    studio.call(json!({"op":"switchTab","to":tabs[0]}))?;
    let p = studio.pack.as_mut().unwrap();
    p.change(STONE, "undo", "", 16, None)?;
    assert_eq!(decode(&p.bytes(STONE, false)?)?.width(), 64);
    assert!(!p.work(&side).exists());
    p.change(STONE, "undo", "", 16, None)?;
    assert_eq!(p.bytes(STONE, false)?, png);
    assert_eq!(fs::read(p.work(&side))?, anim);
    Ok(())
}

#[test]
fn conversion_maps_old_paths_rewrites_refs_and_reports_uncertain_files() -> Result<()> {
    let tmp = tempdir()?;
    let base = tmp.path();
    let mut studio = Studio::new(base.join("Private"));
    let old = base.join("Old.zip");
    let target = base.join("New.jar");
    let oldclient = base.join("Previous.jar");
    let glass = "assets/minecraft/textures/blocks/glass_silver.png";
    let dest = "assets/minecraft/textures/block/light_gray_stained_glass.png";
    let mystery = "assets/minecraft/textures/entity/old_name.png";
    let renamed = "assets/minecraft/textures/entity/new_name.png";
    let unrecognized = "assets/minecraft/textures/gui/unknown.png";
    let conflict = "assets/minecraft/textures/blocks/stone.png";
    let png = sample(32, 32)?;
    let side = br#"{"animation":{}}"#;
    archive(
        &oldclient,
        &[
            (
                "version.json",
                br#"{"id":"old","pack_version":{"resource":3}}"#,
            ),
            (STONE, &sample(16, 16)?),
            (mystery, &sample(7, 7)?),
        ],
    )?;
    archive(
        &target,
        &[
            (
                "version.json",
                br#"{"id":"new","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &sample(16, 16)?),
            (dest, &sample(9, 9)?),
            (renamed, &sample(7, 7)?),
        ],
    )?;
    archive(
        &old,
        &[
            (
                "pack.mcmeta",
                br#"{"pack":{"pack_format":3,"description":{"text":"Original"}},"language":{}}"#,
            ),
            (glass, &png),
            (&format!("{glass}.mcmeta"), side),
            (mystery, &png),
            (unrecognized, &png),
            (
                MODEL,
                br##"{"textures":{"all":"minecraft:blocks/glass_silver","particle":"#all"}}"##,
            ),
            (STONE, &sample(16, 16)?),
            (conflict, &png),
            (MOD, &png),
            ("credits.txt", b"Credit"),
        ],
    )?;
    let original = fs::read(&old)?;
    studio.location = Some(base.join("live"));
    studio.versions = vec![inspect(&target)?, inspect(&oldclient)?];
    studio.source = Some(old.clone());
    let opened = studio.call(json!({"op":"openPack","confirmed":true}))?;
    assert_eq!(opened["version"]["id"], "old");
    let result=studio.call(json!({"op":"create","kind":"convert","current":true,"custom":true,"name":"Updated","version":0}))?;
    let report = studio.call(json!({"op":"conversionReport"}))?;
    assert_eq!(result["report"], report);
    assert_eq!(report["moved"][glass], dest);
    assert_eq!(report["moved"][mystery], renamed);
    assert_eq!(report["models"], 1);
    assert_eq!(report["review"].as_array().unwrap().len(), 2);
    let live = base.join("live/Updated");
    assert_eq!(fs::read(live.join(dest))?, png);
    assert_eq!(fs::read(live.join(format!("{dest}.mcmeta")))?, side);
    assert!(!live.join(glass).exists());
    for k in [unrecognized, conflict, renamed, MOD] {
        assert_eq!(fs::read(live.join(k))?, png);
    }
    assert_eq!(fs::read(live.join(STONE))?, sample(16, 16)?);
    assert_eq!(fs::read(live.join("credits.txt"))?, b"Credit");
    let m = metadata(&live)?;
    assert_eq!(m["pack"]["description"]["text"], "Original");
    assert_eq!(m["pack"]["min_format"], json!([97, 1]));
    assert_eq!(m["pack"]["max_format"], json!([97, 1]));
    assert!(m["pack"].get("pack_format").is_none());
    let model: V = serde_json::from_slice(&fs::read(live.join(MODEL))?)?;
    assert_eq!(
        model["textures"]["all"],
        "minecraft:block/light_gray_stained_glass"
    );
    assert_eq!(model["textures"]["particle"], "#all");
    assert_eq!(fs::read(&old)?, original);
    let direct = studio.call(
        json!({"op":"create","kind":"convert","custom":true,"name":"From ZIP","version":0}),
    )?;
    assert_eq!(direct["report"]["moved"][glass], dest);
    assert!(
        studio
            .call(
                json!({"op":"create","kind":"convert","custom":true,"name":"Updated","version":0})
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn rejects_escaping_archive_paths() -> Result<()> {
    let temp = tempdir()?;
    let path = temp.path().join("example.zip");
    archive(&path, &[("pack.mcmeta", b"{}"), ("../escaped.png", b"bad")])?;
    let out = temp.path().join("out");
    fs::create_dir(&out)?;
    assert!(import(&path, &out).is_err());
    assert!(!temp.path().join("escaped.png").exists());
    Ok(())
}
#[test]
fn resolutions_and_legacy_format() -> Result<()> {
    let temp = tempdir()?;
    let dir = temp.path();
    let path = dir.join("legacy.jar");
    archive(
        &path,
        &[
            (
                "version.json",
                br#"{"id":"1.21.5","pack_version":{"resource":55}}"#,
            ),
            (STONE, &sample(16, 16)?),
        ],
    )?;
    let mut p = Pack::load(
        dir.join("Project"),
        Project::new(inspect(&path)?, None),
        true,
    )?;
    for res in [16, 32, 64, 128, 256, 512] {
        p.change(STONE, "resize", "pixel", res, None)?;
        assert_eq!(decode(&p.bytes(STONE, false)?)?.dimensions(), (res, res));
    }
    let out = dir.join("pack.zip");
    p.export(&out)?;
    let mut z = ZipArchive::new(fs::File::open(out)?)?;
    let meta: V = serde_json::from_reader(z.by_name("pack.mcmeta")?)?;
    assert_eq!(meta["pack"]["pack_format"], 55);
    Ok(())
}
#[test]
fn upscale_and_project_tabs_are_independent() -> Result<()> {
    let temp = tempdir()?;
    let jar = temp.path().join("client.jar");
    let anim = "assets/minecraft/textures/gui/sprites/hud/test.png";
    let side = format!("{anim}.mcmeta");
    let stone = sample(16, 16)?;
    let strip = sample(8, 48)?;
    let meta=br#"{"animation":{"height":12,"width":8,"frametime":5},"gui":{"scaling":{"type":"tile","width":8,"height":12}}}"#;
    archive(
        &jar,
        &[
            (
                "version.json",
                br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &stone),
            (anim, &strip),
            (&side, meta),
        ],
    )?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.versions = vec![inspect(&jar)?];
    studio.location = Some(temp.path().join("resourcepacks"));
    let mut tabs = vec![];
    for n in [16, 32, 64, 128, 256, 512] {
        let info=studio.call(json!({"op":"create","kind":"vanilla","version":0,"custom":true,"name":format!("Vanilla {n}"),"res":n}))?;
        tabs.push(info["id"].clone());
        let p = studio.pack.as_ref().unwrap();
        let png = decode(&fs::read(p.work(STONE))?)?;
        assert_eq!(png.dimensions(), (n, n));
        assert_eq!(png.get_pixel(n / 2, n - 1).0, [8, 15, 100, 255]);
        let ui = decode(&fs::read(p.work(anim))?)?;
        assert_eq!(ui.dimensions(), (n / 2, 3 * n));
        let m: V = serde_json::from_slice(&fs::read(p.work(&side))?)?;
        assert_eq!(m["animation"]["width"], n / 2);
        assert_eq!(m["animation"]["height"], 12 * n / 16);
        assert_eq!(m["animation"]["frametime"], 5);
        assert_eq!(m["gui"]["scaling"]["width"], 8);
    }
    assert_eq!(studio.parked.len(), 5);
    let select = |to: &V| json!({"op":"switchTab","to":to});
    studio.call(select(&tabs[1]))?;
    studio.call(json!({"op":"favorite","keys":[STONE],"project":tabs[1]}))?;
    assert_eq!(studio.pack.as_ref().unwrap().item(STONE)["fav"], true);
    studio.call(select(&tabs[3]))?;
    assert_eq!(studio.pack.as_ref().unwrap().item(STONE)["fav"], false);
    assert!(
        studio
            .call(json!({"op":"favorite","keys":[STONE],"project":tabs[1]}))
            .is_err()
    );
    studio.call(json!({"op":"closeTab","close":tabs[3],"to":tabs[1]}))?;
    assert_eq!(studio.pack.as_ref().unwrap().item(STONE)["fav"], true);
    let closed = PathBuf::from(tabs[3].as_str().unwrap());
    studio.open(closed.clone())?;
    studio.open(closed)?;
    assert_eq!(studio.parked.len(), 5);
    let p = studio.pack.as_mut().unwrap();
    p.change(STONE, "restore", "", 16, None)?;
    assert_eq!(decode(&p.bytes(STONE, false)?)?.dimensions(), (128, 128));
    assert_eq!(p.item(STONE)["scale"], 8);
    Ok(())
}

#[test]
#[ignore = "Builds a full upscaled pack in an isolated temporary directory"]
fn full_upscale() -> Result<()> {
    let temp = tempdir()?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.location = Some(temp.path().join("resourcepacks"));
    let n = std::env::var("PACKSMITH_TEST_RES")
        .unwrap_or_else(|_| "64".into())
        .parse::<u32>()?;
    let start = std::time::Instant::now();
    studio.call(json!({"op":"create","kind":"vanilla","version":0,"custom":true,"name":"Upscale test","res":n}))?;
    let pack = studio.pack.as_ref().unwrap();
    let mut size = 0;
    for (k, a) in &pack.assets {
        if !k.starts_with("assets/minecraft/textures/") {
            continue;
        }
        let (w, h) = upscale::dimensions(&a.bytes).unwrap();
        let data = fs::read(pack.work(k))?;
        assert_eq!(
            upscale::dimensions(&data),
            Some((w * n / 16, h * n / 16)),
            "{k}"
        );
        upscale::validate(&data).with_context(|| format!("Failed to read {k}"))?;
        size += data.len();
    }
    println!(
        "Verified {} textures at {n}x, {} MiB, {:?}",
        pack.p.states.len(),
        size / 1048576,
        start.elapsed()
    );
    Ok(())
}
#[test]
fn cancel_scaling_keeps_current_tab_and_does_not_publish_a_pack() -> Result<()> {
    let dir = tempdir()?;
    let base = dir.path();
    let mut studio = Studio::new(base.join("Private"));
    studio.versions = vec![client(base)?];
    studio.location = Some(base.join("resourcepacks"));
    let req =
        json!({"op":"create","kind":"vanilla","name":"First","res":16,"custom":true,"version":0});
    let first = studio.call(req.clone())?;
    let mut second = Project::new(studio.versions[0].clone(), None);
    second.name = "Second".into();
    second.resolution = 512;
    studio.progress.cancel.store(true, Ordering::Relaxed);
    assert!(studio.create_folder(&req, second).is_err());
    assert!(!base.join("resourcepacks/Second").exists());
    assert_eq!(studio.pack.as_ref().unwrap().overview()["id"], first["id"]);
    let closed = studio.call(json!({"op":"closeTab","close":first["id"]}))?;
    assert_eq!(closed, V::Null);
    assert!(studio.pack.is_none());
    assert_eq!(
        studio.call(json!({"op":"open","idx":0}))?["id"],
        first["id"]
    );
    Ok(())
}
#[test]
#[ignore = "Checks the most recent installed Java client in a temporary destination"]
fn full_vanilla_folder() -> Result<()> {
    let temp = tempdir()?;
    let mut studio = Studio::new(temp.path().join("Packs"));
    let v = studio
        .versions
        .first()
        .context("Missing game client")?
        .clone();
    let jar = ZipArchive::new(fs::File::open(&v.jar)?)?;
    let expected: Vec<_> = jar
        .file_names()
        .flatten()
        .filter(|name| name.starts_with("assets/minecraft/textures/") && !name.ends_with('/'))
        .map(|name| name.into_owned())
        .collect();
    let dest = temp.path().join("resourcepacks");
    studio.location = Some(dest.clone());
    studio.call(
        json!({"op":"create","version":0,"custom":true,"kind":"vanilla","name":"Vanilla test"}),
    )?;
    let live = dest.join("Vanilla test");
    for name in &expected {
        ensure!(live.join(name).is_file(), "Missing {name}");
    }
    assert_eq!(files(&live)?.len(), expected.len() + 1);
    let start = std::time::Instant::now();
    let changes = studio.call(json!({"op":"refresh"}))?;
    assert_eq!(changes, json!([]));
    println!(
        "Verified {} files from Java {}. Refresh took {:?}.",
        expected.len(),
        v.id,
        start.elapsed()
    );
    studio.call(json!({"op":"open","idx":0}))?;
    let p = studio.pack.as_ref().unwrap();
    assert!(
        p.p.states
            .values()
            .all(|s| s.working && s.included && !s.imported)
    );
    assert!(p.p.states.contains_key(STONE));
    let (glass, other): (Vec<_>, Vec<_>) =
        p.p.states
            .keys()
            .cloned()
            .partition(|k| k.contains("/block/") && k.contains("glass"));
    assert!(!glass.is_empty());
    assert_eq!(
        studio.call(json!({"op":"markDone","keys":glass}))?["errors"],
        json!([])
    );
    let result = studio.call(json!({"op":"prune","keys":other}))?;
    assert_eq!(result["errors"], json!([]));
    let remaining: Vec<_> = files(&live)?.into_iter().filter(|k| texture(k)).collect();
    assert_eq!(remaining.len(), glass.len());
    assert!(remaining.iter().all(|k| glass.contains(k)));
    assert_eq!(
        studio.call(json!({"op":"recover","keys":other}))?["errors"],
        json!([])
    );
    assert_eq!(files(&live)?.len(), expected.len() + 1);
    println!(
        "Kept {} glass textures, then restored {} other textures.",
        glass.len(),
        other.len()
    );
    Ok(())
}
#[test]
#[ignore = "Checks a real upgrade in a temporary resourcepacks directory"]
fn installed_upgrade() -> Result<()> {
    let temp = tempdir()?;
    let mut studio = Studio::new(temp.path().join("Private"));
    studio.location = Some(temp.path().join("game/resourcepacks"));
    let Some(older) = studio.versions.iter().position(|v| v.id == "1.21.5") else {
        return Ok(());
    };
    let Some(newer) = studio.versions.iter().position(|v| v.id == "26.3") else {
        return Ok(());
    };
    let info = studio.call(
        json!({"op":"create","name":"Old","version":older,"custom":true,"kind":"vanilla","res":16}),
    )?;
    let path = PathBuf::from(info["folder"].as_str().unwrap());
    let old = files(&path)?;
    let result=studio.call(json!({"op":"create","name":"Upgraded","version":newer,"custom":true,"kind":"convert","current":true}))?;
    let p = studio.pack.as_ref().unwrap();
    let moves = result["report"]["moved"].as_object().unwrap();
    assert_eq!(
        moves["assets/minecraft/textures/block/chain.png"],
        "assets/minecraft/textures/block/iron_chain.png"
    );
    let dest = p.p.live.as_ref().unwrap();
    for file in &old {
        if file == "pack.mcmeta" {
            continue;
        }
        let base = file.trim_end_matches(".mcmeta");
        let next = moves.get(base).and_then(V::as_str).unwrap_or(base);
        assert_eq!(
            fs::read(path.join(file))?,
            fs::read(dest.join(format!("{next}{}", &file[base.len()..])))?
        );
    }
    assert_eq!(files(dest)?.len(), old.len());
    println!(
        "Java 1.21.5 to 26.3: {} files, {} moved textures, {} review items",
        old.len(),
        moves.len(),
        result["report"]["review"].as_array().unwrap().len()
    );
    println!(
        "Review sample: {:?}",
        result["report"]["review"]
            .as_array()
            .unwrap()
            .iter()
            .take(12)
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
#[ignore = "Uses locally installed Minecraft Java versions and Modrinth mods"]
fn local_versions() -> Result<()> {
    let temp = tempdir()?;
    let (versions, mods) = discover();
    ensure!(!versions.is_empty(), "No local versions");
    for v in versions {
        let m = mods
            .iter()
            .find(|p| p.to_string_lossy().contains(&v.id))
            .cloned();
        let p = Pack::load(temp.path().into(), Project::new(v, m), true)?;
        println!(
            "{}: {} textures, {} models, {} warnings",
            p.p.version.id,
            p.assets.len(),
            p.models.len(),
            p.warnings.len()
        );
        let cabinet = "assets/mcwfurnitures/models/block/cabinet/oak_double_kitchen_cabinet.json";
        if p.models.contains_key(cabinet) {
            let refs = p.references();
            for key in [
                "assets/minecraft/textures/block/oak_log.png",
                "assets/mcwfurnitures/textures/block/oak_handle.png",
            ] {
                assert!(
                    refs[key]["mcwfurnitures"]
                        .contains(&("block/cabinet/oak_double_kitchen_cabinet", true))
                );
            }
            println!(
                "Verified mixed oak cabinet and {} referenced paths",
                refs.len()
            );
        }
        for (k, a) in &p.assets {
            decode(&a.bytes).with_context(|| k.clone())?;
        }
    }
    Ok(())
}
#[test]
fn moving_packs_preserves_identity_and_an_independent_copy_does_not_inherit_it() -> Result<()> {
    let tmp = tempdir()?;
    let root = tmp.path().join("private");
    let jar = client(tmp.path())?;
    let zip = tmp.path().join("source.zip");
    archive(
        &zip,
        &[
            (
                "pack.mcmeta",
                br#"{"pack":{"description":"test","pack_format":42}}"#,
            ),
            (STONE, &sample(16, 16)?),
        ],
    )?;
    let old = tmp.path().join("old");
    fs::create_dir(&old)?;
    import(&zip, &old)?;
    for src in [old, zip] {
        let mut app = Studio::new(root.clone());
        app.versions = vec![jar.clone()];
        app.source = Some(src.clone());
        let r = app.call(json!({"op":"openPack","confirmed":true}))?;
        app.call(json!({"op":"favorite","keys":[STONE]}))?;
        app.call(json!({"op":"done","keys":[STONE]}))?;
        drop(app);
        let moved = tmp.path().join(if src.is_dir() {
            "new folder"
        } else {
            "new.zip"
        });
        fs::rename(&src, &moved)?;
        let mut app = Studio::new(root.clone());
        app.versions = vec![jar.clone()];
        app.source = Some(moved.clone());
        let result = app.call(json!({"op":"openPack"}))?;
        assert_eq!(result["id"], r["id"]);
        let p = app.pack.as_ref().unwrap();
        assert!(p.p.states[STONE].favorite && p.p.states[STONE].complete);
        assert_eq!(app.recent_packs()[0]["path"], json!(moved));
        app.location = Some(tmp.path().join("output"));
        let name = if moved.is_dir() { "a" } else { "b" };
        let copy =
            app.call(json!({"op":"create","kind":"copy","name":name,"version":0,"custom":true}))?;
        assert_ne!(copy["id"], r["id"]);
        assert!(!app.pack.as_ref().unwrap().p.states[STONE].favorite);
    }
    Ok(())
}
#[test]
fn rename_on_disk_is_non_clobbering_and_reopens_by_the_same_id() -> Result<()> {
    let tmp = tempdir()?;
    let root = tmp.path().join("private");
    let zip = tmp.path().join("example.zip");
    archive(
        &zip,
        &[
            (
                "pack.mcmeta",
                br#"{"pack":{"description":"test","pack_format":42}}"#,
            ),
            (STONE, &sample(16, 16)?),
        ],
    )?;
    let old = tmp.path().join("old");
    fs::create_dir(&old)?;
    import(&zip, &old)?;
    for src in [old, zip] {
        let mut studio = Studio::new(root.clone());
        studio.versions = vec![client(tmp.path())?];
        studio.source = Some(src.clone());
        let r = studio.call(json!({"op":"openPack","confirmed":true}))?;
        studio.call(json!({"op":"favorite","keys":[STONE]}))?;
        let new = tmp.path().join(if src.is_dir() {
            "renamed"
        } else {
            "renamed.zip"
        });
        let occupied = tmp
            .path()
            .join(if src.is_dir() { "exists" } else { "exists.zip" });
        fs::write(&occupied, b"keep")?;
        for bad in ["../unsafe", "CON", "exists", ""] {
            assert!(studio.call(json!({"op":"renamePack","name":bad})).is_err());
            assert!(src.exists());
            assert_eq!(fs::read(&occupied)?, b"keep");
        }
        let renamed = studio.call(json!({"op":"renamePack","name":"renamed"}))?;
        assert_eq!(renamed["id"], r["id"]);
        assert!(!src.exists() && new.exists());
        assert_eq!(studio.recent_packs()[0]["path"], json!(new));
        drop(studio);
        let mut reopened = Studio::new(root.clone());
        reopened.source = Some(new);
        assert_eq!(reopened.call(json!({"op":"openPack"}))?["id"], r["id"]);
        assert!(reopened.pack.as_ref().unwrap().p.states[STONE].favorite);
    }
    Ok(())
}
#[test]
fn shared_mod_references_include_inherited_textures_and_keep_one_copy() -> Result<()> {
    let d = tempdir()?;
    let dir = d.path();
    let mods = dir.join("mods");
    fs::create_dir(&mods)?;
    let jar = mods.join("furniture.jar");
    let handle = "assets/furniture/textures/block/handle.png";
    archive(&jar,&[
 ("assets/furniture/models/block/base.json",br##"{"textures":{"wood":"minecraft:block/stone","knob":"furniture:block/old","alias":"#wood"}}"##),
 ("assets/furniture/models/block/cabinet.json",br#"{"parent":"furniture:block/base","textures":{"knob":"furniture:block/handle"}}"#),
 ("assets/furniture/models/item/cabinet.json",br#"{"parent":"furniture:block/cabinet"}"#),
 (handle,&sample(16,16)?)])?;
    let original = fs::read(&jar)?;
    let mut s = Studio::new(dir.join("private"));
    s.location = Some(dir.join("packs"));
    s.versions = vec![client(dir)?];
    s.mods = vec![mods];
    let result=s.call(json!({"op":"create","kind":"blank","version":0,"mods":0,"custom":true,"res":16,"name":"Test"}))?;
    let refs = &result["references"];
    for k in [STONE, handle] {
        assert!(
            refs[k]["furniture"]
                .as_array()
                .unwrap()
                .contains(&json!(["block/cabinet", true]))
        );
    }
    assert_eq!(refs[handle]["furniture"].as_array().unwrap().len(), 2);
    assert_eq!(
        refs["assets/furniture/textures/block/old.png"]["furniture"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let p = s.pack.as_mut().unwrap();
    p.change(handle, "loadMod", "", 16, None)?;
    assert!(p.work(handle).exists() && !p.work(STONE).exists());
    p.change(STONE, "loadVanilla", "", 16, None)?;
    assert!(p.work(STONE).exists());

    // Removing an override leaves a saved PNG for Undo. Use in must copy the
    // stock image being shown in Mods, without the removed image's metadata.
    p.change(handle, "remove", "", 16, None)?;
    p.change(handle, "blankCanvas", "", 16, None)?;
    let side = format!("{handle}.mcmeta");
    fs::write(p.work(&side), br#"{"texture":{"blur":true}}"#)?;
    p.change(handle, "remove", "", 16, None)?;
    p.save()?;
    let source = p.dir.clone();
    let target=s.call(json!({"op":"create","kind":"blank","version":0,"mods":0,"custom":true,"res":16,"name":"Target"}))?;
    s.switch(&source)?;
    let plans = s.transfer_targets(handle)?;
    let sent = s.transfer(handle, &json!({"reference":true,"targets":plans}))?;
    assert_eq!(sent["errors"], json!([]));
    s.switch(Path::new(target["id"].as_str().unwrap()))?;
    let p = s.pack.as_ref().unwrap();
    assert_eq!(fs::read(p.work(handle))?, sample(16, 16)?);
    assert!(!p.work(&side).exists());
    assert_eq!(fs::read(&jar)?, original);
    Ok(())
}
#[test]
fn png_replacement_waits_for_consent_and_scales_without_touching_source() -> Result<()> {
    let tmp = tempdir()?;
    let mut s = Studio::new(tmp.path().join("private"));
    s.versions = vec![client(tmp.path())?];
    s.location = Some(tmp.path().join("live"));
    let r = s.call(
        json!({"op":"create","kind":"blank","name":"PNG","version":0,"custom":true,"res":64}),
    )?;
    let id = r["id"].as_str().unwrap();
    let dest = s.pack.as_ref().unwrap().work(STONE);
    let file = tmp.path().join("Other name.png");
    let orig = sample(128, 256)?;
    fs::write(&file, &orig)?;
    let inspect = |s: &mut Studio| s.inspect_png(id, STONE, orig.clone());
    let info = inspect(&mut s)?;
    assert_eq!(info["target"], json!([64, 128]));
    assert_eq!(info["overwrite"], false);
    s.call(json!({"op":"cancelPng"}))?;
    assert!(!dest.exists());
    assert!(s.inspect_png(id, STONE, vec![0; 80]).is_err());
    assert!(
        s.inspect_png(id, "assets/../textures/block/no.png", orig.clone())
            .is_err()
    );
    inspect(&mut s)?;
    s.call(json!({"op":"writePng","key":STONE,"mode":"resize"}))?;
    assert_eq!(upscale::dimensions(&fs::read(&dest)?), Some((64, 128)));
    assert_eq!(inspect(&mut s)?["overwrite"], true);
    assert!(
        s.call(json!({"op":"writePng","key":STONE,"mode":"keep"}))
            .is_err()
    );
    assert_ne!(fs::read(&dest)?, orig);
    inspect(&mut s)?;
    s.call(json!({"op":"writePng","key":STONE,"mode":"keep","overwrite":true}))?;
    assert_eq!(fs::read(&dest)?, orig);
    s.call(json!({"op":"undo","keys":[STONE]}))?;
    assert_eq!(upscale::dimensions(&fs::read(&dest)?), Some((64, 128)));
    inspect(&mut s)?;
    fs::remove_file(&dest)?;
    assert!(
        s.call(json!({"op":"writePng","key":STONE,"mode":"keep","overwrite":true}))
            .is_err()
    );
    assert!(!dest.exists());
    assert_eq!(fs::read(file)?, orig);
    Ok(())
}

mod webview;

#[test]
fn replacing_an_open_folder_requires_new_edit_consent() -> Result<()> {
    let tmp = tempdir()?;
    let mut app = Studio::new(tmp.path().join("private"));
    app.versions = vec![client(tmp.path())?];
    app.location = Some(tmp.path().join("packs"));
    let pack=app.call(json!({"op":"create","version":0,"kind":"vanilla","name":"Original","custom":true,"res":16}))?;
    let folder = tmp.path().join("packs/Original");
    let moved = tmp.path().join("moved");
    fs::rename(&folder, &moved)?;
    fs::create_dir(&folder)?;
    fs::copy(moved.join("pack.mcmeta"), folder.join("pack.mcmeta"))?;
    assert_eq!(app.call(json!({"op":"refresh"}))?, json!([]));
    assert!(app.pack.as_ref().unwrap().transfer_check(STONE).is_err());
    app.source = Some(folder.clone());
    assert_eq!(app.call(json!({"op":"openPack"}))?["unfamiliar"], true);
    assert!(!folder.join(STONE).exists());
    app.source = Some(moved);
    assert_eq!(app.call(json!({"op":"openPack"}))?["id"], pack["id"]);
    Ok(())
}

#[test]
fn remove_undo_and_original_preserve_texture_pairs() -> Result<()> {
    let tmp = tempdir()?;
    let mut studio = Studio::new(tmp.path().join("Private"));
    studio.versions = vec![client(tmp.path())?];
    studio.location = Some(tmp.path().join("live"));
    studio.call(
        json!({"op":"create","kind":"blank","version":0,"res":64,"name":"test","custom":true}),
    )?;
    let pack = studio.pack.as_mut().unwrap();
    let file = pack.work(STONE);
    let side = pack.work(&format!("{STONE}.mcmeta"));
    let meta = br#"{"texture":{"blur":true}}"#;
    pack.change(STONE, "blankCanvas", "", 16, None)?;
    let blank = fs::read(&file)?;
    let image = decode(&blank)?;
    assert_eq!(image.dimensions(), (64, 64));
    assert!(image.to_rgba8().pixels().all(|p| p[3] == 0));
    assert!(pack.change(STONE, "blankCanvas", "", 16, None).is_err());
    fs::write(&side, meta)?;
    pack.change(STONE, "markDone", "", 16, None)?;
    pack.change(STONE, "remove", "", 16, None)?;
    assert!(!file.exists() && !side.exists());
    assert!(pack.change(STONE, "replaceOriginal", "", 16, None).is_err());
    fs::write(&side, b"external")?;
    assert!(pack.change(STONE, "undoRemove", "", 16, None).is_err());
    assert_eq!(fs::read(&side)?, b"external");
    fs::remove_file(&side)?;
    pack.change(STONE, "undoRemove", "", 16, None)?;
    assert_eq!(fs::read(&file)?, blank);
    assert_eq!(fs::read(&side)?, meta);
    assert_eq!(pack.item(STONE)["done"], true);
    pack.change(STONE, "replaceOriginal", "", 16, None)?;
    assert!(!side.exists());
    assert_eq!(pack.item(STONE)["included"], true);
    assert_eq!(pack.item(STONE)["done"], false);
    assert_eq!(
        decode(&fs::read(&file)?)?.get_pixel(4, 4).0,
        [1, 1, 100, 255]
    );
    pack.change(STONE, "undo", "", 16, None)?;
    assert_eq!(fs::read(&file)?, blank);
    assert_eq!(fs::read(&side)?, meta);
    Ok(())
}

#[test]
fn png_addition_preserves_saved_copies_and_orphan_metadata() -> Result<()> {
    let tmp = tempdir()?;
    let mut studio = Studio::new(tmp.path().join("Private"));
    studio.versions = vec![client(tmp.path())?];
    studio.location = Some(tmp.path().join("live"));
    let r = studio.call(
        json!({"op":"create","kind":"blank","version":0,"res":32,"name":"test","custom":true}),
    )?;
    let id = r["id"].as_str().unwrap();
    let file = studio.pack.as_ref().unwrap().work(STONE);
    let side = file.with_extension("png.mcmeta");
    let meta = br#"{"texture":{"blur":true}}"#;
    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(&side, meta)?;
    let inspect = |studio: &mut Studio, n| studio.inspect_png(id, STONE, sample(n, n)?);
    let write =
        |studio: &mut Studio| studio.call(json!({"op":"writePng","key":STONE,"mode":"keep"}));
    assert_eq!(inspect(&mut studio, 32)?["overwrite"], false);
    write(&mut studio)?;
    assert_eq!(fs::read(&side)?, meta);
    assert_eq!(inspect(&mut studio, 32)?["overwrite"], true);
    assert!(write(&mut studio).is_err());
    studio.call(json!({"op":"remove","keys":[STONE]}))?;
    let check = inspect(&mut studio, 16)?;
    assert_eq!(check["overwrite"], false);
    assert_eq!(check["mismatch"], true);
    fs::write(&file, b"external change")?;
    assert!(write(&mut studio).is_err());
    assert_eq!(fs::read(&file)?, b"external change");
    fs::remove_file(&file)?;
    assert_eq!(inspect(&mut studio, 16)?["overwrite"], false);
    assert_eq!(write(&mut studio)?["beforeSource"], true);
    assert_eq!(fs::read(&file)?, sample(16, 16)?);
    assert!(!side.exists());
    studio.call(json!({"op":"restoreSaved","keys":[STONE]}))?;
    assert_eq!(fs::read(file)?, sample(32, 32)?);
    assert_eq!(fs::read(side)?, meta);
    Ok(())
}

#[test]
fn preview_preparation_uses_selected_scale_original_and_metadata() -> Result<()> {
    let tmp = tempdir()?;
    let jar = tmp.path().join("client.jar");
    let side = format!("{STONE}.mcmeta");
    let stock = sample(16, 32)?;
    archive(
        &jar,
        &[
            (
                "version.json",
                br#"{"id":"26.3","pack_version":{"resource_major":97,"resource_minor":1}}"#,
            ),
            (STONE, &stock),
            (&side, br#"{"animation":{"height":16,"width":16}}"#),
        ],
    )?;
    let mut studio = Studio::new(tmp.path().join("Private"));
    studio.versions = vec![inspect(&jar)?];
    studio.location = Some(tmp.path().join("live"));
    studio.call(
        json!({"op":"create","kind":"blank","version":0,"res":32,"name":"preview","custom":true}),
    )?;
    let pack = studio.pack.as_mut().unwrap();
    for mode in ["blank", "smooth", "pixel"] {
        pack.change(STONE, "prepareSource", mode, 64, None)?;
        let actual = decode(&fs::read(pack.work(STONE))?)?;
        assert_eq!(actual.dimensions(), (64, 128));
        let expected = decode(&scale(&stock, 64, mode, 16)?)?;
        assert_eq!(actual.to_rgba8(), expected.to_rgba8());
        let meta: V = serde_json::from_slice(&fs::read(pack.work(&side))?)?;
        assert_eq!(meta["animation"]["height"], 64);
        assert_eq!(
            pack.preview_scale(STONE),
            if mode == "pixel" { 4 } else { 1 }
        );
        assert!(
            pack.change(STONE, "prepareSource", "pixel", 32, None)
                .is_err()
        );
        pack.change(STONE, "remove", "", 16, None)?;
    }
    pack.change(STONE, "reinclude", "", 16, None)?;
    assert_eq!(
        decode(&fs::read(pack.work(STONE))?)?.dimensions(),
        (64, 128)
    );
    Ok(())
}

#[test]
fn mod_source_roundtrip() -> Result<()> {
    let t = tempdir()?;
    let source = t.path().join("chair");
    let root = source.join("src/main/resources");
    for k in [MOD, STONE] {
        atomic(&root.join(k), &sample(16, 16)?)?
    }
    atomic(&root.join(SIDE), b"{}")?;
    let mut studio = Studio::new(t.path().join("private"));
    studio.versions.clear();
    let result = studio.open_mod(&source)?;
    assert_eq!(result["items"].as_array().unwrap().len(), 1);
    assert!(result["modSource"] == true && !root.join("pack.mcmeta").exists());
    assert!(studio.call(json!({"op":"remove","keys":[MOD]})).is_err());
    let id = result["id"].as_str().unwrap();
    assert!(studio.inspect_png(id, STONE, sample(8, 8)?).is_err());
    let edited = sample(8, 8)?;
    studio.inspect_png(id, MOD, edited.clone())?;
    studio.call(json!({"op":"writePng","key":MOD,"mode":"keep","overwrite":true}))?;
    assert_eq!(fs::read(root.join(MOD))?, edited);
    drop(studio);
    let mut studio = Studio::new(t.path().join("private"));
    assert_eq!(studio.open_mod(&root)?["id"], id);
    studio.call(json!({"op":"replaceOriginal","keys":[MOD]}))?;
    assert_eq!(fs::read(root.join(MOD))?, sample(16, 16)?);
    assert_eq!(fs::read(root.join(SIDE))?, b"{}");
    studio.call(json!({"op":"undo","keys":[MOD]}))?;
    assert_eq!(fs::read(root.join(MOD))?, edited);
    assert_eq!(fs::read(root.join(STONE))?, sample(16, 16)?);
    Ok(())
}
fn blank_tab(studio: &mut Studio, name: &str, res: u32) -> Result<PathBuf> {
    let r = studio.call(
        json!({"op":"create","name":name,"kind":"blank","version":0,"res":res,"custom":true}),
    )?;
    Ok(PathBuf::from(r["id"].as_str().unwrap()))
}
#[test]
fn mod_destinations_are_independent() -> Result<()> {
    let tmp = tempdir()?;
    let mut studio = Studio::new(tmp.path().join("Private"));
    studio.location = Some(tmp.path().join("live"));
    studio.versions = vec![client(tmp.path())?];
    let a = blank_tab(&mut studio, "A", 16)?;
    let b = blank_tab(&mut studio, "B", 32)?;
    let root = tmp.path().join("resources");
    atomic(&root.join(MOD), &sample(16, 16)?)?;
    atomic(&root.join(SIDE), b"{}")?;
    let r = studio.open_mod(&root)?;
    let id = r["id"].as_str().unwrap();
    let replacement = sample(8, 8)?;
    let b_file = studio.parked[&b].work(MOD);
    let info = studio.inspect_for(id, MOD, replacement.clone(), b.to_str().unwrap())?;
    assert!(info["overwrite"] == false && info["mismatch"] == true);
    studio.call(json!({"op":"cancelPng"}))?;
    assert!(!b_file.exists());
    let a_file = studio.mod_edit_path(MOD, &a)?;
    assert_eq!(fs::read(&a_file)?, sample(16, 16)?);
    atomic(&a_file, &replacement)?;
    assert_eq!(fs::read(studio.mod_edit_path(MOD, &a)?)?, replacement);
    studio.inspect_for(id, MOD, replacement.clone(), b.to_str().unwrap())?;
    studio.call(json!({"op":"writePng","key":MOD,"mode":"resize"}))?;
    assert_eq!(decode(&fs::read(b_file)?)?.width(), 32);
    assert_eq!(fs::read(studio.parked[&b].work(SIDE))?, b"{}");
    assert_eq!(
        fs::read(studio.mod_edit_path(MOD, Path::new(id))?)?,
        sample(16, 16)?
    );
    assert_eq!(fs::read(a_file)?, replacement);
    Ok(())
}
#[test]
fn window_exclusion_and_handoff() -> Result<()> {
    let t = tempdir()?;
    let root = t.path().join("Private");
    let mut a = Studio::new(root.clone());
    a.location = Some(t.path().join("live"));
    a.versions = vec![client(t.path())?];
    let id = blank_tab(&mut a, "First", 32)?;
    let b_id = blank_tab(&mut a, "Second", 16)?;
    let mut b = Studio::new(root);
    b.extra_window = true;
    assert!(b.call(json!({"op":"init"}))?["pack"].is_null());
    for path in [&id, &b_id] {
        assert!(
            b.open(path.clone())
                .unwrap_err()
                .to_string()
                .contains("another Packsmith")
        );
    }
    a.call(json!({"op":"closeTab","close":id}))?;
    b.detached = Some(id.clone());
    assert_eq!(b.call(json!({"op":"init"}))?["pack"]["id"], json!(id));
    assert!(a.open(id.clone()).is_err());
    drop(b);
    a.open(id)?;
    Ok(())
}
#[test]
fn drag_between_windows() -> Result<()> {
    let t = tempdir()?;
    let root = t.path().join("Private");
    let mut a = Studio::new(root.clone());
    let mut b = Studio::new(root);
    for app in [&mut a, &mut b] {
        app.location = Some(t.path().join("live"));
        app.versions = vec![client(t.path())?];
    }
    blank_tab(&mut a, "From", 16)?;
    let dest = blank_tab(&mut b, "Target", 32)?;
    let other = blank_tab(&mut b, "Other", 16)?;
    let p = a.pack.as_mut().unwrap();
    let png = sample(16, 32)?;
    let meta = br#"{"animation":{"height":16}}"#;
    for key in [STONE, MOD] {
        let check = p.transfer_check(key)?;
        p.receive(key, &png, Some(meta), &check)?;
    }
    let token = "abcd1234abcd1234abcd1234abcd1234";
    assert!(b.plan_drop("../bad", &dest, "").is_err());
    assert!(b.plan_drop(token, &dest, "")?.is_null());
    a.begin_drag(token, &json!([STONE, MOD]))?;
    assert!(b.plan_drop(token, &dest, STONE).is_err());
    let files = b.plan_drop(token, &dest, "")?;
    assert_eq!(files.as_array().unwrap().len(), 2);
    assert_eq!(files[0]["target"], 32);
    assert!(b.finish_drop(token, "", false).is_err());
    b.plan_drop(token, &dest, "")?;
    b.finish_drop(token, "resize", false)?;
    let target = &b.parked[&dest];
    assert_eq!(
        decode(&fs::read(target.work(STONE))?)?.dimensions(),
        (32, 64)
    );
    let scaled: V = serde_json::from_slice(&fs::read(target.work(SIDE))?)?;
    assert_eq!(scaled["animation"]["height"], 32);
    b.plan_drop(token, &other, "")?;
    b.finish_drop(token, "keep", false)?;
    let path = b.pack.as_ref().unwrap().work(STONE);
    assert_eq!(fs::read(&path)?, png);
    let one = "aaaa1234abcd1234abcd1234abcd1234";
    a.begin_drag(one, &json!([MOD]))?;
    b.plan_drop(one, &other, STONE)?;
    assert!(b.finish_drop(one, "keep", false).is_err());
    b.plan_drop(one, &other, STONE)?;
    atomic(&path, &sample(8, 8)?)?;
    assert!(b.finish_drop(one, "keep", true).is_err());
    b.plan_drop(one, &other, STONE)?;
    b.finish_drop(one, "keep", true)?;
    assert_eq!(fs::read(path)?, png);
    assert_eq!(fs::read(a.pack.as_ref().unwrap().work(SIDE))?, meta);
    Ok(())
}
#[test]
#[ignore = "Requires the Java development kit jar command"]
fn mod_rebuild_picks_up_source_and_keeps_pack_independent() -> Result<()> {
    let t = tempdir()?;
    let mut app = Studio::new(t.path().join("Private"));
    app.location = Some(t.path().join("live"));
    app.versions = vec![client(t.path())?];
    let a = blank_tab(&mut app, "Custom", 16)?;
    let b = blank_tab(&mut app, "Second", 16)?;
    let module = t.path().join("TestMod");
    let root = module.join("src/main/resources");
    let before = sample(16, 16)?;
    let after = sample(32, 32)?;
    atomic(&root.join(MOD), &before)?;
    let r = app.open_mod(&module)?;
    let id = r["id"].as_str().unwrap();
    let override_a = app.mod_edit_path(MOD, &a)?;
    let override_b = app.mod_edit_path(MOD, &b)?;
    atomic(&override_b, &sample(8, 8)?)?;
    app.inspect_png(id, MOD, after.clone())?;
    app.call(json!({"op":"writePng","key":MOD,"mode":"keep","overwrite":true}))?;
    let jar = t.path().join("mod.jar");
    let built = std::process::Command::new("jar.exe")
        .arg("--create")
        .arg("--file")
        .arg(&jar)
        .arg("-C")
        .arg(&root)
        .arg(".")
        .output()?;
    ensure!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let mut archive = ZipArchive::new(fs::File::open(jar)?)?;
    let mut bytes = vec![];
    archive.by_name(MOD)?.read_to_end(&mut bytes)?;
    assert_eq!(bytes, after);
    assert_eq!(fs::read(override_a)?, before);
    assert_eq!(fs::read(override_b)?, sample(8, 8)?);
    Ok(())
}
#[test]
fn separate_process_copy_and_lock() -> Result<()> {
    const TOKEN: &str = "db394e8c4f5f412cad2216551046f4f7";
    if let Some(root) = std::env::var_os("PACKSMITH_DISPOSABLE_WINDOW_TEST") {
        let mut second = Studio::new(root.into());
        let source = PathBuf::from(std::env::var_os("PACKSMITH_TEST_SOURCE").unwrap());
        let target = PathBuf::from(std::env::var_os("PACKSMITH_TEST_TARGET").unwrap());
        second.extra_window = true;
        second.detached = Some(target.clone());
        let init = second.call(json!({"op":"init"}))?;
        assert_eq!(init["pack"]["id"], json!(target));
        assert!(
            second
                .open(source)
                .unwrap_err()
                .to_string()
                .contains("another Packsmith")
        );
        let plan = second.plan_drop(TOKEN, &target, "")?;
        assert_eq!(plan[0]["key"], STONE);
        second.finish_drop(TOKEN, "keep", false)?;
        return Ok(());
    }
    let t = tempdir()?;
    let root = t.path().join("Private");
    let mut first = Studio::new(root.clone());
    first.location = Some(t.path().join("live"));
    first.versions = vec![client(t.path())?];
    let target = blank_tab(&mut first, "To", 16)?;
    let output = first.pack.as_ref().unwrap().work(STONE);
    let source = blank_tab(&mut first, "From", 16)?;
    first.call(json!({"op":"closeTab","close":target}))?;
    first.call(json!({"op":"prepare","keys":[STONE],"mode":"pixel","res":16}))?;
    first.begin_drag(TOKEN, &json!([STONE]))?;
    let child = std::process::Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "tests::separate_process_copy_and_lock",
            "--nocapture",
        ])
        .env("PACKSMITH_DISPOSABLE_WINDOW_TEST", root)
        .env("PACKSMITH_TEST_SOURCE", source)
        .env("PACKSMITH_TEST_TARGET", &target)
        .output()?;
    ensure!(
        child.status.success(),
        "{} {}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    assert_eq!(fs::read(output)?, sample(16, 16)?);
    first.open(target)?;
    Ok(())
}
