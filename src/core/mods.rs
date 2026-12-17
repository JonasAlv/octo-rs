use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy)]
pub enum CompanionSource {
    Git {
        git_url: &'static str,
        branch: Option<&'static str>,
    },
    Zip {
        zip_url: &'static str,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct CompanionAddon {
    pub name: &'static str,
    pub source: CompanionSource,
}

#[derive(Debug, Clone)]
pub struct ModDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub description: &'static str,
    pub recommended: bool,
    pub repo_url: &'static str,
    pub dll_name: Option<&'static str>,
    pub download_url: &'static str,
    pub archive_kind: ArchiveKind,
    pub extract_files: &'static [(&'static str, &'static str)],
    pub sha256: Option<&'static str>,
    pub companion_addon: Option<CompanionAddon>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    DirectDll,
    Zip,
    TarGz,
}

pub const BUILTIN_MODS: &[ModDefinition] = &[
    ModDefinition {
        id: "octoLoader",
        name: "OctoLoader",
        version: "latest",
        description: "Lightweight dlls.txt loader (recommended default; smooth on Linux).",
        recommended: true,
        repo_url: "https://github.com/JonasAlv/octoloader",
        dll_name: None,
        download_url: "https://github.com/JonasAlv/octoloader/releases/latest/download/octoloader.exe",
        archive_kind: ArchiveKind::DirectDll,
        extract_files: &[("", "octoloader.exe")],
        sha256: None,
        companion_addon: None,
    },
    ModDefinition {
        id: "dxvk",
        name: "dxvk",
        version: "v2.7.1",
        description: "Enables Vulkan based rendering mode for better performance.",
        recommended: false,
        repo_url: "https://github.com/doitsujin/dxvk",
        dll_name: None,
        download_url: "https://github.com/doitsujin/dxvk/releases/download/v2.7.1/dxvk-2.7.1.tar.gz",
        archive_kind: ArchiveKind::TarGz,
        extract_files: &[("dxvk-2.7.1/x32/d3d9.dll", "d3d9.dll")],
        sha256: None,
        companion_addon: None,
    },
    ModDefinition {
        id: "nampower",
        name: "nampower",
        version: "v4.6.2",
        description: "A client modification that minimizes your input lag if you have higher latency (includes NampowerSettings addon).",
        recommended: true,
        repo_url: "https://github.com/Emyrk/nampower",
        dll_name: Some("nampower.dll"),
        download_url: "https://github.com/Emyrk/nampower/releases/download/v4.6.2/nampower.dll",
        archive_kind: ArchiveKind::DirectDll,
        extract_files: &[("", "nampower.dll")],
        sha256: None,
        companion_addon: Some(CompanionAddon {
            name: "NampowerSettings",
            source: CompanionSource::Git {
                git_url: "https://git.octowow.st/git/shaga/NampowerSettings.git",
                branch: Some("master"),
            },
        }),
    },
    ModDefinition {
        id: "multiMonitorFix",
        name: "no1600x1200",
        version: "0.2",
        description: "Fix for larger resolutions or multi monitor setups.",
        recommended: false,
        repo_url: "https://github.com/Mates1500/VanillaMultiMonitorFix",
        dll_name: Some("VanillaMultiMonitorFix.dll"),
        download_url: "https://github.com/Mates1500/VanillaMultiMonitorFix/releases/download/0.2/release.zip",
        archive_kind: ArchiveKind::Zip,
        extract_files: &[("VanillaMultiMonitorFix.dll", "VanillaMultiMonitorFix.dll")],
        sha256: None,
        companion_addon: None,
    },
    ModDefinition {
        id: "classicApi",
        name: "ClassicAPI",
        version: "v1.15.16",
        description: "Backports 550+ modern WoW API functions, 50+ events, and Lua 5.1 into the 1.12 client, so modern addons run with little or no change.",
        recommended: true,
        repo_url: "https://github.com/brues-code/ClassicAPI",
        dll_name: Some("ClassicAPI.dll"),
        download_url: "https://github.com/brues-code/ClassicAPI/releases/download/v1.15.16/ClassicAPI.dll",
        archive_kind: ArchiveKind::DirectDll,
        extract_files: &[("", "ClassicAPI.dll")],
        sha256: Some("e34886fb9725b9059375a5c37bff81ce220633c4e2c39719ef3223a6b8fc703d"),
        companion_addon: None,
    },
    ModDefinition {
        id: "unitXp",
        name: "unitXp",
        version: "v89",
        description: "An attempt to make Vanilla 1.12 modern (includes UnitXP_SP3_Addon).",
        recommended: false,
        repo_url: "https://codeberg.org/konaka/UnitXP_SP3",
        dll_name: Some("UnitXP_SP3.dll"),
        download_url: "https://codeberg.org/konaka/UnitXP_SP3/releases/download/v89/UnitXP_SP3%20v89.zip",
        archive_kind: ArchiveKind::Zip,
        extract_files: &[("UnitXP_SP3.dll", "UnitXP_SP3.dll")],
        sha256: None,
        companion_addon: Some(CompanionAddon {
            name: "UnitXP_SP3_Addon",
            source: CompanionSource::Git {
                git_url: "https://git.octowow.st/git/shaga/UnitXP_SP3_Addon.git",
                branch: Some("main"),
            },
        }),
    },
    ModDefinition {
        id: "vanillaFixes",
        name: "vanillaFixes",
        version: "v1.5.3",
        description: "A client modification that eliminates stutter and animation lag.",
        recommended: false,
        repo_url: "https://github.com/hannesmann/vanillafixes",
        dll_name: None,
        download_url: "https://github.com/hannesmann/vanillafixes/releases/download/v1.5.3/vanillafixes-1.5.3.zip",
        archive_kind: ArchiveKind::Zip,
        extract_files: &[
            ("VfPatcher.dll", "VfPatcher.dll"),
            ("VanillaFixes.exe", "VanillaFixes.exe"),
        ],
        sha256: None,
        companion_addon: None,
    },
    ModDefinition {
        id: "vanillaHelpers",
        name: "vanillaHelpers",
        version: "v1.1.2",
        description: "Utility library that might be required by other patches and addons.",
        recommended: false,
        repo_url: "https://github.com/isfir/VanillaHelpers",
        dll_name: Some("VanillaHelpers.dll"),
        download_url: "https://github.com/isfir/VanillaHelpers/releases/download/v1.1.2/VanillaHelpers.dll",
        archive_kind: ArchiveKind::DirectDll,
        extract_files: &[("", "VanillaHelpers.dll")],
        sha256: None,
        companion_addon: None,
    },
    ModDefinition {
        id: "weaponDraw",
        name: "WeaponDraw",
        version: "v1.0",
        description: "Restores sheathe animations and sounds for remote players and attack starts (includes WeaponDraw addon).",
        recommended: false,
        repo_url: "https://github.com/celguar/weapon-draw-mod",
        dll_name: Some("weapondraw.dll"),
        download_url: "https://github.com/celguar/weapon-draw-mod/releases/download/v1.0/weapondraw.dll",
        archive_kind: ArchiveKind::DirectDll,
        extract_files: &[("", "weapondraw.dll")],
        sha256: None,
        companion_addon: Some(CompanionAddon {
            name: "WeaponDraw",
            source: CompanionSource::Zip {
                zip_url: "https://github.com/celguar/weapon-draw-mod/releases/download/v1.0/WeaponDraw.zip",
            },
        }),
    },
];

use crate::config::resolve_path_ci;

pub fn list_dlls_txt(client_dir: &Path) -> Vec<String> {
    let path = resolve_path_ci(client_dir, &["dlls.txt"]);
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(ToString::to_string)
        .collect()
}

pub fn set_dll_enabled(client_dir: &Path, dll_name: &str, enabled: bool) -> Result<()> {
    let path = resolve_path_ci(client_dir, &["dlls.txt"]);
    let mut lines = list_dlls_txt(client_dir);
    let exists = lines.iter().any(|l| l.eq_ignore_ascii_case(dll_name));

    if enabled && !exists {
        lines.push(dll_name.to_string());
    } else if !enabled && exists {
        lines.retain(|l| !l.eq_ignore_ascii_case(dll_name));
    }

    let body = if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    };
    std::fs::write(path, body)?;
    Ok(())
}

pub async fn install_mod(client_dir: &Path, def: &ModDefinition) -> Result<()> {
    install_mod_with_url(client_dir, def, None).await
}

pub async fn install_mod_with_url(
    client_dir: &Path,
    def: &ModDefinition,
    override_url: Option<&str>,
) -> Result<()> {
    if def.id == "dxvk" {
        let parked = client_dir.join("d3d9.dll.disabled");
        let active = client_dir.join("d3d9.dll");
        let parked_conf = client_dir.join("dxvk.conf.disabled");
        let active_conf = client_dir.join("dxvk.conf");
        if parked_conf.is_file() && !active_conf.is_file() {
            tokio::fs::rename(&parked_conf, &active_conf).await?;
        }
        if parked.is_file() && !active.is_file() {
            tokio::fs::rename(&parked, &active).await?;
            crate::core::patcher::ensure_dxvk_conf(client_dir)?;
            return Ok(());
        }
    }

    let url = override_url.unwrap_or(def.download_url);
    let bytes = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .build()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    if url == def.download_url
        && let Some(expected) = def.sha256
    {
        let digest = hex::encode(Sha256::digest(&bytes));
        if !digest.eq_ignore_ascii_case(expected) {
            anyhow::bail!(
                "SHA-256 mismatch for {}: expected {expected}, got {digest}",
                def.name
            );
        }
    }

    match def.archive_kind {
        ArchiveKind::DirectDll => {
            if let Some((_, dest_name)) = def.extract_files.first() {
                tokio::fs::write(client_dir.join(dest_name), &bytes).await?;
            }
        }
        ArchiveKind::TarGz => {
            let gz = GzDecoder::new(Cursor::new(&bytes));
            let mut archive = tar::Archive::new(gz);
            for entry in archive.entries()? {
                let mut entry = entry?;
                let path = entry.path()?.to_string_lossy().to_string();
                if let Some((_, dest_name)) =
                    def.extract_files.iter().find(|(inner, _)| *inner == path)
                {
                    let mut out = std::fs::File::create(client_dir.join(dest_name))?;
                    std::io::copy(&mut entry, &mut out)?;
                }
            }
        }
        ArchiveKind::Zip => {
            let mut archive =
                zip::ZipArchive::new(Cursor::new(&bytes)).context("Failed to open zip archive")?;
            for (inner_path, dest_name) in def.extract_files {
                let mut file = archive.by_name(inner_path)?;
                let mut out = std::fs::File::create(client_dir.join(dest_name))?;
                std::io::copy(&mut file, &mut out)?;
            }
        }
    }

    if def.id == "dxvk" {
        crate::core::patcher::ensure_dxvk_conf(client_dir)?;
    }

    if let Some(dll) = def.dll_name {
        set_dll_enabled(client_dir, dll, true)?;
    }
    if let Some(addon) = def.companion_addon {
        match addon.source {
            CompanionSource::Git { git_url, branch } => {
                crate::core::addons::clone_addon(client_dir, addon.name, git_url, branch).await?;
            }
            CompanionSource::Zip { zip_url } => {
                install_zip_addon(client_dir, addon.name, zip_url).await?;
            }
        }
    }
    Ok(())
}

async fn install_zip_addon(client_dir: &Path, addon_name: &str, zip_url: &str) -> Result<()> {
    let bytes = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .build()?
        .get(zip_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    let addons_root = crate::core::addons::addons_dir(client_dir);
    let addon_name_owned = addon_name.to_string();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let mut archive =
            zip::ZipArchive::new(Cursor::new(&bytes)).context("Failed to open addon zip")?;
        std::fs::create_dir_all(&addons_root)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let rel = entry.name().replace('\\', "/");
            if rel.starts_with('/') || rel.contains("..") {
                continue;
            }
            let out_path = if rel.starts_with(&format!("{addon_name_owned}/")) {
                addons_root.join(&rel)
            } else {
                addons_root.join(&addon_name_owned).join(&rel)
            };
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out = std::fs::File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out)?;
        }
        Ok(())
    })
    .await??;
    Ok(())
}

pub fn remove_mod(client_dir: &Path, def: &ModDefinition) -> Result<()> {
    if def.id == "dxvk" {
        let active = resolve_path_ci(client_dir, &["d3d9.dll"]);
        let parked = client_dir.join("d3d9.dll.disabled");
        if active.is_file() {
            std::fs::rename(&active, &parked)?;
        }
        let active_conf = resolve_path_ci(client_dir, &["dxvk.conf"]);
        let parked_conf = client_dir.join("dxvk.conf.disabled");
        if active_conf.is_file() {
            std::fs::rename(&active_conf, &parked_conf)?;
        }
        return Ok(());
    }

    if let Some(dll) = def.dll_name {
        set_dll_enabled(client_dir, dll, false)?;
    }
    for (_, dest_name) in def.extract_files {
        let target = resolve_path_ci(client_dir, &[dest_name]);
        if target.is_file() {
            std::fs::remove_file(target)?;
        }
    }
    if let Some(addon) = def.companion_addon {
        crate::core::addons::remove_addon(client_dir, addon.name)?;
    }
    Ok(())
}

const MODS_CACHE_TTL_SECS: u64 = 6 * 3600;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedModRelease {
    version: String,
    download_url: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ModReleaseCache {
    #[serde(default)]
    fetched_at_unix: u64,
    #[serde(default)]
    releases: HashMap<String, CachedModRelease>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct LatestReleaseResp {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn mods_cache_path() -> Result<PathBuf> {
    Ok(crate::config::app_config_dir()?.join("mods_cache.toml"))
}

fn load_mods_cache_file() -> ModReleaseCache {
    let Ok(path) = mods_cache_path() else {
        return ModReleaseCache::default();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return ModReleaseCache::default();
    };
    toml::from_str(&raw).unwrap_or_default()
}

fn save_mods_cache_file(cache: &ModReleaseCache) {
    let Ok(path) = mods_cache_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(raw) = toml::to_string_pretty(cache) {
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, raw).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

pub fn load_cached_mod_releases() -> HashMap<String, (String, String)> {
    load_mods_cache_file()
        .releases
        .into_iter()
        .map(|(k, v)| (k, (v.version, v.download_url)))
        .collect()
}

fn release_api_url(repo_url: &str) -> Option<String> {
    if let Some(slug) = repo_url.strip_prefix("https://github.com/") {
        return Some(format!(
            "https://api.github.com/repos/{}/releases/latest",
            slug.trim_end_matches('/')
        ));
    }
    if let Some(slug) = repo_url.strip_prefix("https://codeberg.org/") {
        return Some(format!(
            "https://codeberg.org/api/v1/repos/{}/releases/latest",
            slug.trim_end_matches('/')
        ));
    }
    None
}

fn pick_matching_asset(def: &ModDefinition, assets: &[ReleaseAsset]) -> Option<String> {
    let wanted_ext = match def.archive_kind {
        ArchiveKind::DirectDll => {
            if def.id == "octoLoader" {
                ".exe"
            } else {
                ".dll"
            }
        }
        ArchiveKind::TarGz => ".tar.gz",
        ArchiveKind::Zip => ".zip",
    };
    // Prefer exact filename match first (e.g. `nampower.dll`, `octoloader.exe`), then extension match.
    let exact_name = def
        .extract_files
        .first()
        .map(|(_, dest)| *dest)
        .unwrap_or_default();
    assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(exact_name))
        .or_else(|| {
            assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(wanted_ext))
        })
        .map(|a| a.browser_download_url.clone())
}

pub async fn fetch_latest_mod_releases() -> HashMap<String, (String, String)> {
    let cached = load_mods_cache_file();
    let now = now_unix_secs();
    if !cached.releases.is_empty()
        && now.saturating_sub(cached.fetched_at_unix) < MODS_CACHE_TTL_SECS
    {
        return cached
            .releases
            .into_iter()
            .map(|(k, v)| (k, (v.version, v.download_url)))
            .collect();
    }

    let Ok(client) = reqwest::Client::builder()
        .user_agent("octo-rs/0.1")
        .timeout(std::time::Duration::from_secs(10))
        .build()
    else {
        return load_cached_mod_releases();
    };

    let futs = BUILTIN_MODS.iter().map(|def| {
        let client = client.clone();
        async move {
            let api_url = release_api_url(def.repo_url)?;
            let resp = client.get(&api_url).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let rel: LatestReleaseResp = resp.json().await.ok()?;
            let dl = pick_matching_asset(def, &rel.assets)
                .unwrap_or_else(|| def.download_url.to_string());
            Some((
                def.id.to_string(),
                CachedModRelease {
                    version: rel.tag_name,
                    download_url: dl,
                },
            ))
        }
    });

    let results = futures::future::join_all(futs).await;
    let mut next_releases = cached.releases;
    for item in results.into_iter().flatten() {
        next_releases.insert(item.0, item.1);
    }

    if !next_releases.is_empty() {
        let new_cache = ModReleaseCache {
            fetched_at_unix: now,
            releases: next_releases.clone(),
        };
        save_mods_cache_file(&new_cache);
    }

    next_releases
        .into_iter()
        .map(|(k, v)| (k, (v.version, v.download_url)))
        .collect()
}
