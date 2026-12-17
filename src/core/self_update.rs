use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

fn releases_api_url() -> String {
    format!(
        "https://api.github.com/repos/{}/releases/latest",
        crate::config::SERVER.github_repo
    )
}

#[derive(Debug, Clone)]
pub enum UpdateOutcome {
    UpToDate(String),
    UpdatedAndRestarted,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LatestRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

pub fn current_binary_path() -> Result<PathBuf> {
    #[cfg(target_os = "linux")]
    if let Some(appimage) = std::env::var_os("APPIMAGE")
        && !appimage.is_empty()
    {
        return Ok(PathBuf::from(appimage));
    }
    std::env::current_exe().context("Could not determine launcher executable path")
}

pub fn old_backup_path(bin_path: &Path) -> PathBuf {
    let mut os = OsString::from(bin_path.as_os_str());
    os.push("_old");
    PathBuf::from(os)
}

/// Removes a leftover `<binary>_old` file after a self-update restart.
/// Retries briefly so Windows has time to release the exiting old process lock.
pub fn cleanup_old_binary() {
    let Ok(bin_path) = current_binary_path() else {
        return;
    };
    let old_path = old_backup_path(&bin_path);
    if !old_path.is_file() {
        return;
    }
    for _ in 0..10 {
        if std::fs::remove_file(&old_path).is_ok() || !old_path.is_file() {
            tracing::info!("Cleaned up old launcher binary: {}", old_path.display());
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

fn file_sha256(path: &Path) -> Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn pick_platform_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    let arch = std::env::consts::ARCH.to_ascii_lowercase();
    let target_ext = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ".appimage"
    };

    assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.ends_with(target_ext) && lower.contains(&arch)
        })
        .or_else(|| {
            assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(target_ext))
        })
}

async fn resolve_remote_sha256(
    client: &reqwest::Client,
    asset: &ReleaseAsset,
    assets: &[ReleaseAsset],
) -> Option<String> {
    if let Some(ref digest) = asset.digest
        && let Some(hex) = digest.strip_prefix("sha256:")
        && hex.len() == 64
    {
        return Some(hex.to_string());
    }
    let sha_name = format!("{}.sha256", asset.name);
    let sha_asset = assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(&sha_name))?;
    let text = client
        .get(&sha_asset.browser_download_url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    text.split_whitespace()
        .next()
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_string)
}

pub async fn check_and_apply_update<F>(mut on_progress: F) -> Result<UpdateOutcome>
where
    F: FnMut(f32) + Send,
{
    let bin_path = current_binary_path()?;
    let local_sha256 = tokio::task::spawn_blocking({
        let p = bin_path.clone();
        move || file_sha256(&p)
    })
    .await??;

    let client = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .timeout(Duration::from_secs(30))
        .build()?;

    let release: LatestRelease = client
        .get(releases_api_url())
        .send()
        .await
        .context("Failed to check GitHub releases")?
        .error_for_status()
        .context("GitHub release check returned an error")?
        .json()
        .await
        .context("Failed to parse GitHub release JSON")?;

    let asset = pick_platform_asset(&release.assets).with_context(|| {
        format!(
            "No matching release asset found for {} in {}",
            std::env::consts::ARCH,
            release.tag_name
        )
    })?;

    let remote_sha256 = resolve_remote_sha256(&client, asset, &release.assets).await;
    let remote_ver = release.tag_name.trim_start_matches('v');

    if let Some(ref expected) = remote_sha256 {
        if expected.eq_ignore_ascii_case(&local_sha256) {
            return Ok(UpdateOutcome::UpToDate(release.tag_name));
        }
    } else if remote_ver == CURRENT_VERSION {
        return Ok(UpdateOutcome::UpToDate(release.tag_name));
    }

    let mut new_os = OsString::from(bin_path.as_os_str());
    new_os.push(".new");
    let new_path = PathBuf::from(new_os);

    let resp = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .with_context(|| format!("Failed downloading {}", asset.name))?
        .error_for_status()
        .with_context(|| format!("HTTP error downloading {}", asset.name))?;

    let total_bytes = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut out = tokio::fs::File::create(&new_path)
        .await
        .with_context(|| format!("Failed creating {}", new_path.display()))?;

    let mut stream = resp.bytes_stream();
    let mut last_tick = Instant::now();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        out.write_all(&bytes).await?;
        downloaded += bytes.len() as u64;
        if total_bytes > 0 && last_tick.elapsed() >= Duration::from_millis(100) {
            last_tick = Instant::now();
            on_progress((downloaded as f32 / total_bytes as f32).clamp(0.0, 1.0));
        }
    }
    out.flush().await?;
    drop(out);
    on_progress(1.0);

    if let Some(ref expected) = remote_sha256 {
        let verify_path = new_path.clone();
        let actual = tokio::task::spawn_blocking(move || file_sha256(&verify_path)).await??;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&new_path).await;
            bail!(
                "Update SHA-256 mismatch for {} (expected {expected}, got {actual})",
                asset.name
            );
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new_path, std::fs::Permissions::from_mode(0o755))?;
    }

    let old_path = old_backup_path(&bin_path);
    if old_path.is_file() {
        let _ = std::fs::remove_file(&old_path);
    }

    std::fs::rename(&bin_path, &old_path)
        .with_context(|| format!("Failed moving current binary to {}", old_path.display()))?;
    if let Err(err) = std::fs::rename(&new_path, &bin_path) {
        let _ = std::fs::rename(&old_path, &bin_path);
        return Err(err).with_context(|| {
            format!("Failed installing updated binary at {}", bin_path.display())
        });
    }

    let mut cmd = std::process::Command::new(&bin_path);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn().with_context(|| {
        format!(
            "Updated binary installed, but failed to restart {}",
            bin_path.display()
        )
    })?;

    Ok(UpdateOutcome::UpdatedAndRestarted)
}
