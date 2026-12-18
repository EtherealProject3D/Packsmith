//! Only GitHub selects the asset, its size and its digest. The UI can confirm
//! a previously offered version, but cannot supply a download URL or path.
use anyhow::{Context, Result, bail, ensure};
use semver::Version;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
use tempfile::{Builder, TempPath};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const RELEASES: &str = "https://api.github.com/repos/EtherealProject3D/Packsmith/releases";
const MAX_SIZE: u64 = 128 * 1024 * 1024;

#[derive(Debug)]
pub struct Offer {
    version: Version,
    id: u64,
    size: u64,
    digest: String,
}

// Ask Git for Windows for the same repository-specific sign-in used by Git.
// No terminal prompts, token files, command-line secrets or WebView access.
fn authorization() -> Option<String> {
    let git = env::var_os("ProgramFiles")
        .map(std::path::PathBuf::from)?
        .join("Git/cmd/git.exe");
    let mut child = Command::new(&git)
        .current_dir(git.parent()?)
        .args(["-c", "credential.interactive=false", "credential", "fill"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child
        .stdin
        .take()?
        .write_all(b"url=https://github.com/EtherealProject3D/Packsmith.git\n\n")
        .ok()?;
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    std::str::from_utf8(&output.stdout)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("password="))
        .filter(|v| !v.is_empty())
        .map(|v| format!("Bearer {v}"))
}

fn fetch(asset: Option<&Offer>) -> Result<Vec<u8>> {
    let (url, kind, limit) = match asset {
        None => (
            format!("{RELEASES}?per_page=100"),
            "application/vnd.github+json",
            8 * 1024 * 1024,
        ),
        Some(a) => (
            format!("{RELEASES}/assets/{}", a.id),
            "application/octet-stream",
            a.size,
        ),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .http_status_as_error(false)
        .max_redirects(if asset.is_some() { 3 } else { 0 })
        .redirect_auth_headers(ureq::config::RedirectAuthHeaders::Never)
        .timeout_global(Some(Duration::from_secs(if asset.is_some() {
            120
        } else {
            20
        })))
        .user_agent(concat!("Packsmith/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let mut request = agent.get(&url).header("Accept", kind);
    if let Some(auth) = authorization() {
        request = request.header("Authorization", auth);
    }
    let mut response = request.call().map_err(|_| {
        anyhow::anyhow!("Could not reach GitHub. Check your connection and try again.")
    })?;
    match response.status().as_u16() {
        200 => (),
        401 | 404 => bail!(
            "GitHub could not access this release. Sign in to Git for Windows with an account that can read EtherealProject3D/Packsmith, then try again."
        ),
        403 | 429 => {
            bail!("GitHub refused this request. Check repository access or try again later.")
        }
        code => bail!("GitHub returned HTTP {code}. Please try again later."),
    }
    response
        .body_mut()
        .with_config()
        // Allow the reader one more byte to observe EOF at the exact asset
        // length. stage() still requires the declared size and SHA-256.
        .limit(limit + 1)
        .read_to_vec()
        .context("The GitHub download was incomplete or larger than expected.")
}

fn latest(
    releases: &Value,
    current: &Version,
    development: bool,
) -> Result<(Value, Option<Offer>)> {
    let Some((version, release)) = releases
        .as_array()
        .context("Invalid release list.")?
        .iter()
        .filter(|r| r["draft"] == false)
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?;
            let v = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
            if !development && (!v.pre.is_empty() || r["prerelease"] == true) {
                return None;
            }
            Some((v, r))
        })
        .max_by(|(a, _), (b, _)| a.cmp_precedence(b))
    else {
        // The repository can contain only development builds before the first milestone.
        return Ok((
            json!({"current":current.to_string(),"latest":null,"available":false}),
            None,
        ));
    };
    let available = version.cmp_precedence(current).is_gt();
    let mut info = json!({"current":current.to_string(),"latest":version.to_string(),
        "development":release["prerelease"]==true || !version.pre.is_empty(), "available":available, "notes":release["body"].as_str().unwrap_or("")});
    if !available {
        return Ok((info, None));
    }
    let a = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|a| a["name"] == "Packsmith.exe" && a["state"] == "uploaded")
        })
        .context("The newest release has no Windows executable yet. Try again later.")?;
    let id = a["id"]
        .as_u64()
        .filter(|id| *id > 0)
        .context("Invalid GitHub asset ID.")?;
    let size = a["size"]
        .as_u64()
        .filter(|n| (1..=MAX_SIZE).contains(n))
        .context("Invalid update size.")?;
    let digest = a["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("GitHub did not provide a valid SHA-256 for this release. Installation blocked.")?
        .to_ascii_lowercase();
    info["size"] = json!(size);
    Ok((
        info,
        Some(Offer {
            version,
            id,
            size,
            digest,
        }),
    ))
}

pub fn check(development: bool) -> Result<(Value, Option<Offer>)> {
    latest(
        &serde_json::from_slice(&fetch(None)?)?,
        &Version::parse(CURRENT)?,
        development,
    )
}

impl Offer {
    pub fn download(self, confirmed: &str) -> Result<TempPath> {
        ensure!(
            self.version.to_string() == confirmed,
            "Check for updates again before installing."
        );
        let exe = env::current_exe()?;
        self.stage(
            &fetch(Some(&self))?,
            exe.parent().context("No application folder.")?,
        )
    }

    fn stage(&self, bytes: &[u8], folder: &Path) -> Result<TempPath> {
        ensure!(
            bytes.len() as u64 == self.size
                && bytes.starts_with(b"MZ")
                && format!("{:x}", Sha256::digest(bytes)) == self.digest,
            "The download failed verification. Your installed copy is unchanged."
        );
        let mut tmp = Builder::new()
            .prefix(".packsmith-update-")
            .tempfile_in(folder)
            .context("Packsmith needs a writable application folder to update.")?;
        tmp.write_all(bytes)?;
        tmp.as_file().sync_all()?;
        Ok(tmp.into_temp_path())
    }
}

// Windows permits renaming a running image but locks its contents. Keep the
// original as a backup beside the app and restore it if the launch fails.
fn replace(
    path: &Path,
    staged: TempPath,
    launch: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<()> {
    let backup = Builder::new()
        .prefix(&format!("Packsmith-{CURRENT}-"))
        .suffix(".bak")
        .tempfile_in(path.parent().context("No application folder.")?)?
        .into_temp_path()
        .keep()?;
    if let Err(err) = fs::rename(path, &backup) {
        let _ = fs::remove_file(&backup);
        return Err(err)
            .context("Windows could not move Packsmith. Close any other copies and retry.");
    }
    let result = staged
        .persist_noclobber(path)
        .map_err(|e| e.error)
        .and_then(|_| launch(path));
    if let Err(err) = result {
        fs::rename(&backup, path).with_context(|| {
            format!(
                "Could not restore Packsmith. Your previous copy is at {}",
                backup.display()
            )
        })?;
        bail!("Could not start the update. The previous version was restored. {err}");
    }
    Ok(())
}

pub fn restart(staged: TempPath) -> Result<()> {
    replace(&env::current_exe()?, staged, |exe| {
        Command::new(exe).spawn().map(|_| ())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn release(tag: &str) -> Value {
        json!({"tag_name":tag,"draft":false,"prerelease":tag.contains('-'),
            "assets":[{"id":42,"state":"uploaded","name":"Packsmith.exe","size":6,
                "digest":format!("sha256:{:x}",Sha256::digest(b"MZtest"))}]})
    }

    #[test]
    fn versions_and_channels() -> Result<()> {
        let mut dev = release("v0.3.2");
        dev["prerelease"] = json!(true);
        let (info, offer) = latest(&json!([dev]), &Version::parse("0.3.1")?, false)?;
        assert!(offer.is_none() && info["latest"].is_null() && info["available"] == false);
        let dev_only = json!([dev]);
        let (info, offer) = latest(&dev_only, &Version::parse("0.3.1")?, true)?;
        assert_eq!(info["development"], true);
        assert!(offer.is_some());
        assert!(
            latest(&dev_only, &Version::parse("0.3.2")?, true)?
                .1
                .is_none()
        );
        assert!(
            latest(&dev_only, &Version::parse("0.4.0")?, true)?
                .1
                .is_none()
        );
        for opt_in in [false, true] {
            let (info, _) = latest(
                &json!([dev, release("v0.4.0")]),
                &Version::parse("0.3.1")?,
                opt_in,
            )?;
            assert_eq!(info["latest"], "0.4.0");
        }
        let list = json!([release("v0.9.0"),release("v0.10.0-alpha.10"),release("v0.10.0-alpha.2"),
            {"tag_name":"v1.0.0","draft":true},release("experimental")]);
        let (info, offer) = latest(&list, &Version::parse("0.9.0-alpha")?, true)?;
        assert_eq!(info["latest"], "0.10.0-alpha.10");
        assert!(offer.unwrap().download("0.10.0-alpha.2").is_err());
        let (info, offer) = latest(&list, &Version::parse("0.9.0")?, false)?;
        assert_eq!(info["latest"], "0.9.0");
        assert!(offer.is_none());
        assert!(
            latest(&list, &Version::parse("1.0.0-alpha")?, true)?
                .1
                .is_none()
        );
        assert!(
            latest(
                &json!([release("v1.0.0")]),
                &Version::parse("1.0.0-alpha")?,
                true
            )?
            .1
            .is_some()
        );
        Ok(())
    }

    #[test]
    fn invalid_updates_leave_the_application_alone() -> Result<()> {
        let tmp = tempdir()?;
        let version = Version::parse("0.1.0-alpha")?;
        let mut releases = json!([release("v0.2.0-alpha")]);
        let offer = latest(&releases, &version, true)?.1.unwrap();
        assert!(offer.stage(b"MZtes", tmp.path()).is_err());
        assert!(offer.stage(b"MZtEst", tmp.path()).is_err());
        assert_eq!(fs::read_dir(tmp.path())?.count(), 0);
        for (key, bad) in [
            ("digest", Value::Null),
            ("size", json!(MAX_SIZE + 1)),
            ("name", json!("Other.exe")),
            ("state", json!("new")),
        ] {
            let old = releases[0]["assets"][0][key].take();
            releases[0]["assets"][0][key] = bad;
            assert!(latest(&releases, &version, true).is_err());
            releases[0]["assets"][0][key] = old;
        }
        let path = tmp.path().join("Packsmith.exe");
        fs::write(&path, b"old")?;
        let staged = offer.stage(b"MZtest", tmp.path())?;
        assert!(replace(&path, staged, |_| Err(io::Error::other("launch failure"))).is_err());
        assert_eq!(fs::read(&path)?, b"old");
        Ok(())
    }

    #[test]
    fn running_windows_image_can_be_replaced() -> Result<()> {
        // Exercise the real Windows executable lock on a disposable test process.
        let exe = env::current_exe()?;
        let child = "PACKSMITH_TEST_UPDATE_CHILD";
        if env::var_os(child).is_some_and(|v| Path::new(&v) == exe) {
            let mut file = Builder::new().tempfile_in(exe.parent().unwrap())?;
            io::copy(&mut fs::File::open(&exe)?, &mut file)?;
            return replace(&exe, file.into_temp_path(), |new| {
                let status = Command::new(new)
                    .args(["--exact", "updates::tests::versions_and_channels"])
                    .env_remove(child)
                    .status()?;
                if !status.success() {
                    return Err(io::Error::other("restart failed"));
                }
                Ok(())
            });
        }
        let tmp = tempdir()?;
        let path = tmp.path().join("Packsmith.exe");
        fs::copy(&exe, &path)?;
        let output = Command::new(&path)
            .args([
                "--exact",
                "updates::tests::running_windows_image_can_be_replaced",
                "--nocapture",
            ])
            .env(child, &path)
            .output()?;
        ensure!(
            output.status.success(),
            "{} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(path.is_file());
        assert!(
            fs::read_dir(tmp.path())?.flatten().any(|e| e
                .path()
                .extension()
                .is_some_and(|ext| ext == "bak")
                && e.metadata().unwrap().len() == fs::metadata(&exe).unwrap().len())
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires GitHub access and PACKSMITH_TEST_GITHUB=1"]
    fn github_release_download() -> Result<()> {
        if env::var("PACKSMITH_TEST_GITHUB").as_deref() != Ok("1") {
            return Ok(());
        }
        let releases = serde_json::from_slice(&fetch(None)?)?;
        let current = env::var("PACKSMITH_TEST_FROM").unwrap_or_else(|_| "0.0.0-alpha".into());
        let current = Version::parse(&current)?;
        let (info, offer) = latest(&releases, &current, true)?;
        if let Ok(expected) = env::var("PACKSMITH_TEST_EXPECT") {
            assert_eq!(info["latest"], expected);
            assert!(info["development"] == true);
            assert!(latest(&releases, &current, false)?.1.is_none());
        }
        let offer = offer.context("No published release")?;
        let tmp = tempdir()?;
        let staged = offer.stage(&fetch(Some(&offer))?, tmp.path())?;
        assert_eq!(fs::metadata(staged)?.len(), offer.size);
        println!(
            "Verified GitHub release {} ({} bytes), SHA-256 {}",
            info["latest"], offer.size, offer.digest
        );
        Ok(())
    }
}
